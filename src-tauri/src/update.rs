use crate::{download, game, package::Work};
use anyhow::{Context, Result, ensure};
use serde_json::{Value, json};
use std::{fs, path::Path, time::Duration};
use tauri_plugin_updater::{Update, UpdaterExt};
use tempfile::TempDir;
const KEY: Option<&str> = option_env!("TREADDOCK_PUBLIC_KEY");
const FEED: Option<&str> = option_env!("TREADDOCK_FEED");
#[derive(Default)]
pub struct Channel {
    release: Option<Update>,
    ready: Option<TempDir>,
}
impl Channel {
    pub fn check(&mut self, app: &tauri::AppHandle) -> Result<Value> {
        let (Some(key), Some(url)) = (KEY, FEED) else {
            return Ok(json!({"disabled":true}));
        };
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
            .configure_client(|c| c.redirect(reqwest::redirect::Policy::none()))
            .build()?;
        let update = tauri::async_runtime::block_on(updater.check())?;
        if let Some(u) = update {
            let artifact = &u.download_url;
            ensure!(
                artifact.origin() == endpoint.origin()
                    && artifact
                        .path()
                        .ends_with(&format!("/TreadDock_{}_x64-setup.exe", u.version))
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
    pub fn download(&mut self, dir: &Path, work: &Work) -> Result<()> {
        let u = self.release.as_ref().context("Check first")?;
        let tmp = TempDir::new_in(dir)?;
        let path = tmp.path().join("update.exe");
        download::stream(u.download_url.clone(), &path, 32 * 1024 * 1024, work)?;
        u.verify(&fs::read(path)?)?;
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
