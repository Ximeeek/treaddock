use crate::{download, game, package::Work};
use anyhow::{Context, Result, ensure};
use serde_json::{Value, json};
use std::{fs, path::Path, time::Duration};
use tauri_plugin_updater::{Update, UpdaterExt};
use tempfile::TempDir;
const FEED: &str = "https://github.com/Ximeeek/treaddock/releases/latest/download/latest.json";
pub fn redirects() -> reqwest::redirect::Policy {
    reqwest::redirect::Policy::custom(|a| {
        let u = a.url();
        if a.previous().len() <= 2
            && u.scheme() == "https"
            && u.port().is_none()
            && u.username().is_empty()
            && u.password().is_none()
            && ((u.host_str() == Some("github.com")
                && u.path()
                    .starts_with("/Ximeeek/treaddock/releases/download/")
                && u.path().ends_with("/latest.json"))
                || (u.host_str() == Some("release-assets.githubusercontent.com")
                    && u.path().starts_with("/github-production-release-asset/")))
        {
            a.follow()
        } else {
            a.stop()
        }
    })
}
#[derive(Default)]
pub struct Channel {
    release: Option<Update>,
    ready: Option<TempDir>,
}
impl Channel {
    pub fn check(&mut self, app: &tauri::AppHandle) -> Result<Value> {
        // A manual recheck or a dismissed banner must never throw away verified bytes.
        if let (Some(u), Some(_)) = (&self.release, &self.ready) {
            return Ok(json!({"version":u.version,"notes":u.body,"ready":true}));
        }
        let key = include_str!("../stable.pub").trim();
        let url = FEED;
        let endpoint = reqwest::Url::parse(url)?;
        ensure!(
            endpoint.scheme() == "https" && !key.trim().is_empty(),
            "Invalid feed"
        );
        let updater = app
            .updater_builder()
            .pubkey(key)
            .endpoints(vec![endpoint.clone()])?
            .timeout(Duration::from_secs(15))
            .configure_client(|c| c.redirect(redirects()))
            .build()?;
        let update = tauri::async_runtime::block_on(updater.check())?;
        if let Some(u) = update {
            let artifact = &u.download_url;
            ensure!(
                artifact.as_str()
                    == format!(
                        "https://github.com/Ximeeek/treaddock/releases/download/v{0}/TreadDock_{0}_x64-setup.exe",
                        u.version
                    )
                    && u.version.split('.').count() == 3
                    && u.version.split('.').all(|n| n.parse::<u32>().is_ok())
                    && u.raw_json
                        .pointer("/platforms/windows-x86_64/url")
                        .and_then(Value::as_str)
                        == Some(artifact.as_str()),
                "Wrong update channel, host, platform or version"
            );
            let info = json!({"version":u.version,"notes":u.body});
            self.release = Some(u);
            self.ready = None;
            return Ok(info);
        }
        self.release = None;
        self.ready = None;
        Ok(json!({}))
    }
    pub fn download(&mut self, dir: &Path, work: &Work, length: impl FnOnce(u64)) -> Result<()> {
        let u = self.release.as_ref().context("Check first")?;
        let tmp = TempDir::new_in(dir)?;
        let path = tmp.path().join("update.exe");
        download::stream_with_length(
            u.download_url.clone(),
            &path,
            32 * 1024 * 1024,
            work,
            length,
        )?;
        work.check()?;
        u.verify(&fs::read(path)?)?;
        work.check()?;
        self.ready = Some(tmp);
        Ok(())
    }
    pub fn install(&self, consent: bool) -> Result<()> {
        ensure!(
            consent && !game::running(),
            "Confirm restart and close the game"
        );
        let u = self.release.as_ref().context("Check first")?;
        let path = self
            .ready
            .as_ref()
            .context("Download first")?
            .path()
            .join("update.exe");
        ensure!(path.metadata()?.len() <= 32 * 1024 * 1024, "Size changed");
        let bytes = fs::read(path)?;
        u.verify(&bytes)?;
        u.install(bytes)?;
        Ok(())
    }
}
