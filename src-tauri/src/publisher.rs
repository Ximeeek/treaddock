use crate::{
    Request, download,
    package::{LIMIT, Work},
};
use anyhow::{Context, Result, ensure};
use serde::Deserialize;
use serde_json::{Value, json};
use std::{
    io::Read,
    path::{Path, PathBuf},
    time::Duration,
};

pub const BASE: u32 = 4_000_000_000;
#[derive(Deserialize)]
struct Snapshot {
    items: Vec<Asset>,
}
#[derive(Deserialize)]
pub struct Asset {
    id: u32,
    asset: u64,
    pub source: String,
    pub link: String,
    pub expected: String,
    pub title: String,
    version: String,
}
pub fn asset(id: u32, key: u64) -> Result<Asset> {
    let snapshot: Snapshot = serde_json::from_str(include_str!("../../src/releases.json"))?;
    snapshot
        .items
        .into_iter()
        .find(|a| a.id == id && a.asset == key)
        .context("Unknown publisher variant")
}
pub fn recheck(id: u32, key: u64) -> Result<Value> {
    let a = asset(id, key)?;
    let repo = a
        .link
        .strip_prefix("https://github.com/")
        .and_then(|s| s.split_once("/releases/download/"))
        .context("Release URL")?
        .0;
    let response = reqwest::blocking::Client::builder()
        .redirect(reqwest::redirect::Policy::none())
        .timeout(Duration::from_secs(10))
        .user_agent("TreadDock")
        .build()?
        .get(format!(
            "https://api.github.com/repos/{repo}/releases/assets/{key}"
        ))
        .send()?
        .error_for_status()?;
    let v: Value = serde_json::from_reader(response.take(65536))?;
    ensure!(
        v["browser_download_url"] == a.link
            && v["digest"] == format!("sha256:{}", a.expected)
            && v["state"] == "uploaded",
        "Release changed or withdrawn"
    );
    Ok(json!({"downloads":v["download_count"]}))
}
fn validate(r: &Request) -> Result<Asset> {
    let a = asset(r.id, r.asset)?;
    ensure!(
        a.title == r.title
            && a.version == r.version
            && a.expected == r.expected
            && a.link == r.link,
        "Publisher selection mismatch"
    );
    Ok(a)
}
pub(super) fn fetch(r: &Request, dir: &Path, work: &Work) -> Result<PathBuf> {
    let a = validate(r)?;
    let url = reqwest::Url::parse(&a.link)?;
    let name = url
        .path_segments()
        .and_then(|mut s| s.next_back())
        .context("Package name")?;
    crate::package::safe(name)?;
    ensure!(
        url.host_str() == Some("github.com")
            && (name.ends_with(".wotmod") || name.ends_with(".zip")),
        "Unsupported publisher package"
    );
    let path = dir.join(name);
    download::stream(url, &path, LIMIT, work)?;
    ensure!(
        crate::package::digest(&path)? == a.expected,
        "Publisher SHA-256 mismatch"
    );
    Ok(path)
}
#[test]
fn bound_variants() {
    let snapshot: Snapshot = serde_json::from_str(include_str!("../../src/releases.json")).unwrap();
    for a in snapshot.items {
        let mut r = Request {
            id: a.id,
            asset: a.asset,
            title: a.title,
            version: a.version,
            expected: a.expected,
            link: a.link,
            ..Default::default()
        };
        assert!(validate(&r).is_ok());
        r.link.push_str("?override");
        assert!(validate(&r).is_err());
        r.asset = 0;
        assert!(asset(r.id, r.asset).is_err());
    }
}
