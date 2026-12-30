use crate::package::{LIMIT, Work};
use anyhow::{Context, Result, ensure};
use reqwest::{Url, blocking::Client, redirect::Policy};
use std::{
    fs::File,
    path::{Path, PathBuf},
    time::Duration,
};

pub fn stream(url: Url, dest: &Path, max: u64, work: &Work) -> Result<()> {
    ensure!(
        url.scheme() == "https"
            && url.username().is_empty()
            && url.password().is_none()
            && url.port().is_none(),
        "Expected HTTPS"
    );
    let client = Client::builder()
        .https_only(true)
        .redirect(Policy::none())
        .connect_timeout(Duration::from_secs(8))
        .timeout(Duration::from_secs(300))
        .build()?;
    let response = client.get(url).send()?;
    ensure!(
        response.status() == 200,
        "HTTP {}. Use your browser instead.",
        response.status()
    );
    let expected = response.content_length();
    ensure!(
        expected.unwrap_or(0) <= max && fs2::available_space(dest.parent().unwrap())? > max,
        "Size or free space limit"
    );
    let mut file = File::create_new(dest)?;
    let (_, size) = work.copy(response, &mut file, max)?;
    ensure!(
        size > 0 && expected.is_none_or(|n| n == size),
        "Incomplete download"
    );
    file.sync_all()?;
    Ok(())
}
fn media(s: &str) -> Result<(Url, String)> {
    let u = Url::parse(s)?;
    ensure!(
        u.host_str() == Some("wgmods.net")
            && u.scheme() == "https"
            && u.path().starts_with("/media/"),
        "Only direct https://wgmods.net/media/ archives. Use a browser for other links."
    );
    let name = u
        .path_segments()
        .and_then(|mut s| s.next_back())
        .context("Missing file")?
        .to_owned();
    crate::package::safe(&name)?;
    ensure!(
        [".zip", ".7z", ".rar", ".wotmod"]
            .iter()
            .any(|e| name.to_lowercase().ends_with(e)),
        "Use your browser for installers"
    );
    Ok((u, name))
}
pub fn fetch(link: &str, dir: &Path, work: &Work) -> Result<PathBuf> {
    let (u, name) = media(link)?;
    let path = dir.join(name);
    stream(u, &path, LIMIT, work)?;
    Ok(path)
}
#[test]
fn permitted_urls() {
    for s in [
        "https://wgmods.net/api/foo.zip",
        "https://wgmods.net.example.org/media/a.zip",
        "http://wgmods.net/media/a.zip",
        "https://wgmods.net/media/a.exe",
    ] {
        assert!(media(s).is_err())
    }
    assert!(media("https://wgmods.net/media/a.zip").is_ok())
}
