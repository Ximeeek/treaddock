//! TreadDock interchange format. No WG Mods API or URL is assumed.
//! Only set a feed after publisher approval and contract verification.
use crate::{Request, download, game, inventory};
use anyhow::{Result, bail, ensure};
use base64::{Engine, engine::general_purpose::STANDARD};
use reqwest::{Url, blocking::Client};
use rusqlite::{Connection, OptionalExtension, params};
use serde::{Deserialize, Serialize};
use serde_json::{Value, json};
use std::{
    fs,
    io::Read,
    path::Path,
    time::{Duration, Instant},
};

const FEED: Option<&str> = None;
const LOCAL: &str = "catalog-v1.json";
const MAX: u64 = 4 * 1024 * 1024;
#[derive(Deserialize, Serialize, Clone, Debug, Default)]
#[serde(default)]
pub struct Query {
    pub text: String,
    pub category: String,
    pub version: String,
    pub order: String,
    pub page: u32,
}
#[derive(Deserialize, Serialize, Clone, Debug)]
pub struct Variant {
    pub version: String,
    pub release: String,
    pub link: String,
    #[serde(default)]
    pub expected: String,
}
#[derive(Deserialize, Serialize, Clone, Debug)]
pub struct Listing {
    pub id: u32,
    pub title: String,
    pub author: String,
    pub categories: Vec<String>,
    pub variants: Vec<Variant>,
    pub rating: Option<f32>,
    #[serde(default)]
    pub thumbnail: String,
    #[serde(default)]
    pub screenshots: Vec<String>,
    #[serde(default)]
    pub description: String,
    #[serde(default)]
    pub changelog: String,
    #[serde(default)]
    pub published: u64,
    #[serde(default)]
    pub updated: u64,
}
#[derive(Deserialize, Serialize)]
struct Page {
    items: Vec<Listing>,
    versions: Vec<String>,
    #[serde(default)]
    more: bool,
}
fn image_url(s: &str) -> Result<Url> {
    let u = Url::parse(s)?;
    ensure!(
        u.scheme() == "https"
            && matches!(u.host_str(), Some("wgmods.net" | "modp.wgcdn.co"))
            && u.path().starts_with("/media/")
            && u.username().is_empty()
            && u.password().is_none()
            && u.port().is_none()
            && u.fragment().is_none()
            && !u.path().contains('%')
            && [".png", ".jpg", ".jpeg", ".webp"]
                .iter()
                .any(|e| u.path().to_lowercase().ends_with(e)),
        "Unsupported artwork URL"
    );
    Ok(u)
}
fn parse(bytes: &[u8]) -> Result<Page> {
    ensure!(bytes.len() as u64 <= MAX, "Catalog too large");
    let p: Page = serde_json::from_slice(bytes)?;
    let mut ids = std::collections::HashSet::new();
    ensure!(
        p.items.len() <= 2000 && p.versions.len() <= 100,
        "Catalog limit"
    );
    for m in &p.items {
        ensure!(
            m.id > 0
                && m.id < 1_000_000_000
                && ids.insert(m.id)
                && !m.title.trim().is_empty()
                && m.title.len() <= 256
                && m.author.len() <= 256
                && m.rating.is_none_or(|x| (0.0..=5.0).contains(&x))
                && m.screenshots.len() <= 12
                && m.variants.len() <= 100
                && m.categories.len() <= 16,
            "Invalid listing"
        );
        for url in m
            .screenshots
            .iter()
            .chain([&m.thumbnail])
            .filter(|s| !s.is_empty())
        {
            image_url(url)?;
        }
        for v in &m.variants {
            download::media(&v.link)?;
            ensure!(
                v.version.split('.').count() == 4
                    && v.version.split('.').all(|n| n.parse::<u32>().is_ok())
                    && !v.release.is_empty()
                    && (v.expected.is_empty()
                        || (v.expected.len() == 64
                            && v.expected.bytes().all(|n| n.is_ascii_hexdigit()))),
                "Invalid variant"
            );
        }
    }
    Ok(p)
}
fn local(mut p: Page, q: &Query) -> Page {
    let term = q.text.trim().to_lowercase();
    p.items.retain(|m| {
        (q.category.is_empty() || m.categories.contains(&q.category))
            && (q.version.is_empty() || m.variants.iter().any(|v| v.version == q.version))
            && format!("{} {}", m.title, m.author)
                .to_lowercase()
                .contains(&term)
    });
    match q.order.as_str() {
        "New" => p.items.sort_by_key(|m| std::cmp::Reverse(m.published)),
        "Updated" => p.items.sort_by_key(|m| std::cmp::Reverse(m.updated)),
        "A–Z" => p.items.sort_by_cached_key(|m| m.title.to_lowercase()),
        _ => {} // export in publisher popularity order
    }
    let offset = q.page as usize * 24;
    p.more = p.items.len() > offset + 24;
    p.items = p.items.into_iter().skip(offset).take(24).collect();
    p
}
#[derive(Default)]
pub struct Catalog {
    next: Option<Instant>,
    failures: u32,
    client: Option<Client>,
}
fn cache(dir: &Path) -> Result<Connection> {
    let c = Connection::open(dir.join("media-cache.db"))?;
    c.execute_batch(
        "CREATE TABLE IF NOT EXISTS cache(url TEXT PRIMARY KEY,stamp INTEGER,data BLOB);",
    )?;
    Ok(c)
}
fn put(c: &Connection, key: &str, data: &[u8]) -> Result<()> {
    c.execute(
        "INSERT OR REPLACE INTO cache VALUES(?,unixepoch(),?)",
        params![key, data],
    )?;
    c.execute_batch("DELETE FROM cache WHERE url IN (SELECT url FROM (SELECT url, sum(length(data)) OVER (ORDER BY stamp DESC,rowid DESC) AS bytes, row_number() OVER (ORDER BY stamp DESC,rowid DESC) AS n FROM cache) WHERE bytes>33554432 OR n>384);")?;
    Ok(())
}
fn picture(bytes: &[u8]) -> Result<&'static str> {
    if bytes.starts_with(b"\x89PNG\r\n\x1a\n") {
        Ok("png")
    } else if bytes.starts_with(&[255, 216, 255]) {
        Ok("jpeg")
    } else if bytes.starts_with(b"RIFF") && bytes.get(8..12) == Some(b"WEBP") {
        Ok("webp")
    } else {
        bail!("Invalid artwork")
    }
}
impl Catalog {
    // One request at a time. Recheck disk inside the lock to coalesce duplicate loads.
    fn load(&mut self, dir: &Path, url: Url, image: bool) -> Result<(Vec<u8>, bool)> {
        let c = cache(dir)?;
        let ttl = if image { 86400 } else { 600 };
        let prior: Option<(Vec<u8>, i64)> = c
            .query_row(
                "SELECT data,unixepoch()-stamp FROM cache WHERE url=?",
                [url.as_str()],
                |r| Ok((r.get(0)?, r.get(1)?)),
            )
            .optional()?;
        if let Some((bytes, age)) = &prior
            && (0..ttl).contains(age)
        {
            return Ok((bytes.clone(), false));
        }
        if self
            .next
            .is_some_and(|t| t.saturating_duration_since(Instant::now()) > Duration::from_secs(1))
        {
            return prior
                .map(|(b, _)| (b, true))
                .ok_or_else(|| anyhow::anyhow!("Please retry later"));
        }
        let mut fetch = || -> Result<Vec<u8>> {
            if let Some(t) = self.next {
                let wait = t.saturating_duration_since(Instant::now());
                ensure!(wait <= Duration::from_secs(1), "Please retry later");
                std::thread::sleep(wait)
            }
            if self.client.is_none() {
                self.client = Some(
                    Client::builder()
                        .https_only(true)
                        .redirect(reqwest::redirect::Policy::none())
                        .timeout(Duration::from_secs(10))
                        .user_agent("TreadDock/0.4")
                        .build()?,
                )
            }
            let response = self.client.as_ref().unwrap().get(url.clone()).send()?;
            let delay = response
                .headers()
                .get("retry-after")
                .and_then(|v| v.to_str().ok())
                .map(|s| s.parse::<u32>().unwrap_or(86400));
            if let Some(sec) = delay {
                self.next = Some(Instant::now() + Duration::from_secs(sec as u64))
            }
            ensure!(
                response.status() == 200,
                "Catalog HTTP {}",
                response.status()
            );
            let mut bytes = Vec::new();
            response.take(MAX + 1).read_to_end(&mut bytes)?;
            ensure!(bytes.len() as u64 <= MAX, "Response too large");
            if image {
                picture(&bytes)?;
            } else {
                parse(&bytes)?;
            }
            put(&c, url.as_str(), &bytes)?;
            Ok(bytes)
        };

        let result = fetch();
        self.failures = if result.is_err() {
            (self.failures + 1).min(9)
        } else {
            0
        };
        let delay = if self.failures == 0 {
            Duration::from_millis(250)
        } else {
            Duration::from_secs(2 << self.failures)
        };
        self.next = self.next.max(Some(Instant::now() + delay));
        match (result, prior) {
            (Ok(b), _) => Ok((b, false)),
            (Err(_), Some((b, _))) => Ok((b, true)),
            (Err(e), _) => Err(e),
        }
    }
    pub fn artwork(&mut self, dir: &Path, s: &str) -> Result<Value> {
        let (bytes, _) = self.load(dir, image_url(s)?, true)?;
        Ok(json!(format!(
            "data:image/{};base64,{}",
            picture(&bytes)?,
            STANDARD.encode(bytes)
        )))
    }
    pub fn import(&self, dir: &Path, file: &Path) -> Result<()> {
        game::plain(file)?;
        ensure!(
            file.is_file() && file.metadata()?.len() <= MAX,
            "Expected a catalog file up to 4 MiB"
        );
        let p = parse(&fs::read(file)?)?;
        ensure!(!p.more && !p.items.is_empty(), "Expected a complete export");
        inventory::atomic(dir, LOCAL, &p)
    }
    pub fn browse(&mut self, dir: &Path, q: &Query) -> Result<Value> {
        ensure!(
            q.text.len() <= 512
                && q.page < 10000
                && q.category.len() <= 100
                && q.version.len() <= 64,
            "Invalid filter"
        );
        let (page, stale, source) = if let Some(feed) = FEED {
            let mut url = Url::parse(feed)?;
            ensure!(
                url.scheme() == "https"
                    && url.host_str() == Some("wgmods.net")
                    && !url.path().starts_with("/api/"),
                "Invalid feed"
            );
            url.query_pairs_mut()
                .append_pair("search", &q.text)
                .append_pair("category", &q.category)
                .append_pair("version", &q.version)
                .append_pair("order", &q.order)
                .append_pair("page", &q.page.to_string());
            let (bytes, stale) = self.load(dir, url, false)?;
            (parse(&bytes)?, stale, "WG Mods")
        } else {
            let path = dir.join(LOCAL);
            if !path.try_exists()? {
                return Ok(json!({"unavailable":true}));
            }
            game::plain(&path)?;
            ensure!(path.metadata()?.len() <= MAX, "Catalog too large");
            (local(parse(&fs::read(path)?)?, q), false, "Local export")
        };
        Ok(
            json!({"items":page.items,"versions":page.versions,"more":page.more,"stale":stale,"source":source}),
        )
    }
    pub fn validate(&mut self, dir: &Path, r: &Request, q: &Query) -> Result<()> {
        let data = self.browse(dir, q)?;
        ensure!(
            data["stale"] == false,
            "Refresh the catalog before installing"
        );
        let p: Page = serde_json::from_value(data)?;
        ensure!(
            p.items.iter().any(|m| m.id == r.id
                && m.title == r.title
                && m.variants.iter().any(|v| v.link == r.link
                    && v.version == r.version
                    && v.expected == r.expected)),
            "Package changed. Refresh the catalog."
        );
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn export_search_and_package_binding() {
        let d = tempfile::tempdir().unwrap();
        let dir = d.path();
        let mut cat = Catalog::default();
        let mut q = Query::default();
        assert_eq!(cat.browse(dir, &q).unwrap()["unavailable"], true);
        let items:Vec<_>=(1..=26).map(|id|json!({"id":id,"title":format!("Fixture {id}"),"author":"Tester","categories":["Tools"],"updated":id,"variants":[{"link":"https://wgmods.net/media/a.zip","version":"2.4.2.2","release":"1"}]})).collect();
        let mut bytes = json!({"items":items,"versions":["2.4.2.2"]});
        let file = dir.join("input.json");
        fs::write(&file, bytes.to_string()).unwrap();
        cat.import(dir, &file).unwrap();
        let p = cat.browse(dir, &q).unwrap();
        assert_eq!(p["more"], true);
        assert_eq!(p["items"].as_array().unwrap().len(), 24);
        q.page = 1;
        assert_eq!(cat.browse(dir, &q).unwrap()["items"][0]["id"], 25);
        q.page = 0;
        q.text = "TESTER".into();
        q.category = "Tools".into();
        q.order = "Updated".into();
        assert_eq!(cat.browse(dir, &q).unwrap()["items"][0]["id"], 26);
        let mut r = Request {
            id: 26,
            title: "Fixture 26".into(),
            version: "2.4.2.2".into(),
            link: "https://wgmods.net/media/a.zip".into(),
            ..Default::default()
        };
        assert!(cat.validate(dir, &r, &q).is_ok());
        r.link = "https://wgmods.net/media/b.zip".into();
        assert!(cat.validate(dir, &r, &q).is_err());
        q.version = "2.4.2.1".into();
        assert_eq!(cat.browse(dir, &q).unwrap()["items"], json!([]));
        bytes["items"][0]["variants"][0]["link"] = json!("https://example.com/x.zip");
        assert!(parse(bytes.to_string().as_bytes()).is_err());
        assert!(!dir.join("library.db").exists());
    }
    #[test]
    fn bounded_cache_and_stale_fallback() {
        let d = tempfile::tempdir().unwrap();
        let db = cache(d.path()).unwrap();
        for i in 0..390 {
            put(&db, &i.to_string(), b"x").unwrap();
        }
        assert_eq!(
            db.query_row("SELECT count(*) FROM cache", [], |row| row
                .get::<_, usize>(0))
                .unwrap(),
            384
        );
        let mut c = Catalog {
            next: Some(Instant::now() + Duration::from_secs(30)),
            ..Default::default()
        };
        let u = image_url("https://wgmods.net/media/test.png").unwrap();
        put(&db, u.as_str(), b"fixture").unwrap();
        assert!(!c.load(d.path(), u.clone(), true).unwrap().1);
        db.execute("UPDATE cache SET stamp=0", []).unwrap();
        assert!(c.load(d.path(), u, true).unwrap().1);
        assert!(image_url("https://wgmods.net/api/foo.png").is_err());
        assert!(image_url("https://wgmods.net/media/track.svg").is_err());
        assert!(picture(b"<svg>").is_err());
    }
}
