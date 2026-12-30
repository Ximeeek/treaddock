use crate::package::{LIMIT, Work};
use anyhow::{Context, Result, ensure};
use reqwest::{Url, blocking::Client, redirect::Policy};
use std::{
    fs::File,
    path::{Path, PathBuf},
    time::Duration,
};

pub fn stream(url: Url, dest: &Path, max: u64, work: &Work) -> Result<()> {
    stream_with_length(url, dest, max, work, |_| {})
}
pub fn stream_with_length(
    url: Url,
    dest: &Path,
    max: u64,
    work: &Work,
    length: impl FnOnce(u64),
) -> Result<()> {
    ensure!(
        url.scheme() == "https"
            && url.username().is_empty()
            && url.password().is_none()
            && url.port().is_none(),
        "Expected HTTPS"
    );
    let client = Client::builder()
        .https_only(true)
        .redirect(if url.host_str() == Some("github.com") {
            crate::update::redirects()
        } else {
            Policy::none()
        })
        .connect_timeout(Duration::from_secs(8))
        .timeout(Duration::from_secs(300))
        .build()?;
    let response = client.get(url).send()?;
    ensure!(
        response.status() == 200,
        "HTTP {}. Check availability and retry.",
        response.status()
    );
    let expected = response.content_length();
    ensure!(
        expected.unwrap_or(0) <= max && fs2::available_space(dest.parent().unwrap())? > max,
        "Size or free space limit"
    );
    length(expected.unwrap_or_default());
    let mut file = File::create_new(dest)?;
    let (_, size) = work.copy(response, &mut file, max)?;
    ensure!(
        size > 0 && expected.is_none_or(|n| n == size),
        "Incomplete download"
    );
    work.check()?;
    file.sync_all()?;
    Ok(())
}
pub fn media(s: &str) -> Result<(Url, String)> {
    let u = Url::parse(s)?;
    ensure!(
        (u.host_str() == Some("wgmods.net")
            || (u.host_str() == Some("modp.wgcdn.co")
                && u.path().starts_with("/media/mod_files/")))
            && u.scheme() == "https"
            && u.username().is_empty()
            && u.password().is_none()
            && u.port().is_none()
            && u.fragment().is_none()
            && u.path().starts_with("/media/"),
        "Expected a direct Mod Hub media package."
    );
    let name = u
        .path_segments()
        .and_then(|mut s| s.next_back())
        .context("Missing file")?
        .to_owned();
    crate::package::safe(&name)?;
    ensure!(
        [".zip", ".7z", ".rar", ".wotmod", ".exe", ".msi"]
            .iter()
            .any(|e| name.to_lowercase().ends_with(e)),
        "Unsupported package type"
    );
    Ok((u, name))
}
pub fn fetch(link: &str, dir: &Path, work: &Work) -> Result<PathBuf> {
    let (u, name) = media(link)?;
    let path = dir.join(&name);
    stream(u, &path, LIMIT, work)?;
    if name.to_lowercase().ends_with(".exe") || name.to_lowercase().ends_with(".msi") {
        std::fs::write(
            dir.join(format!("{name}:Zone.Identifier")),
            b"[ZoneTransfer]\r\nZoneId=3\r\n",
        )?;
    }
    Ok(path)
}
#[test]
fn permitted_urls() {
    for s in [
        "https://wgmods.net/api/foo.zip",
        "https://wgmods.net.example.org/media/a.zip",
        "http://wgmods.net/media/a.zip",
        "https://wgmods.net:8080/media/a.exe",
    ] {
        assert!(media(s).is_err())
    }
    assert!(media("https://modp.wgcdn.co/media/mod_files/fixture.exe").is_ok());
    assert!(media("https://modp.wgcdn.co/media/fixture.exe").is_err());
    assert!(media("https://modp.wgcdn.co.evil.org/media/mod_files/a.zip").is_err());
    assert!(media("https://wgmods.net/media/a.zip").is_ok())
}
