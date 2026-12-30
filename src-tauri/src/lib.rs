mod benchmark;
mod catalog;
mod download;
mod game;
mod inventory;
mod package;
mod publisher;
#[cfg(test)]
mod tests;
mod update;

use anyhow::{Context, Result, bail, ensure};
use package::Work;
use serde::Deserialize;
use serde_json::{Value, json};
use std::{
    fs,
    path::PathBuf,
    sync::{
        Mutex,
        atomic::{AtomicBool, AtomicU64, Ordering},
    },
    time::Instant,
};
use tauri::{AppHandle, Emitter, Manager};
use tauri_plugin_dialog::DialogExt;
use tauri_plugin_opener::OpenerExt;

#[derive(Default)]
struct Session {
    games: Vec<game::Game>,
    manual: Vec<PathBuf>,
    preview: Option<(u32, String, package::Preview)>,
}
#[derive(Default)]
struct State {
    session: Mutex<Session>,
    catalog: Mutex<publisher::Catalog>,
    channel: Mutex<update::Channel>,
    cancel: AtomicBool,
}
#[derive(Deserialize, Default)]
#[serde(default, rename_all = "camelCase")]
struct Request {
    op: String,
    query: Option<publisher::Query>,
    index: usize,
    id: u32,
    title: String,
    version: String,
    link: String,
    expected: String,
    confirmed: bool,
    consent: bool,
    days: u32,
    entry: Option<catalog::Entry>,
    filter: Option<catalog::Filter>,
}
fn dispatch(app: &AppHandle, r: Request) -> Result<Value> {
    if r.op == "interactive" {
        if std::env::args().any(|a| a == "--benchmark") {
            let file = std::env::temp_dir().join(format!("treaddock-{}.tti", std::process::id()));
            fs::write(file, b"ready")?;
            if std::env::args().any(|a| a == "--minimized") {
                app.get_window("main").context("Window")?.minimize()?;
            }
            if std::env::args().any(|a| a == "--fixture") {
                std::thread::sleep(std::time::Duration::from_secs(3));
                benchmark::fixture()?;
            }
        }
        return Ok(Value::Null);
    }
    let mut root = app.path().app_local_data_dir()?;
    if std::env::args().any(|a| a == "--benchmark") {
        root = root.join("benchmark");
    }
    let dir = root.join("manager");
    fs::create_dir_all(&dir)?;
    game::plain(&dir)?;
    let open = |s: String| -> Result<Value> {
        app.opener().open_url(s, None::<String>)?;
        Ok(Value::Null)
    };
    match r.op.as_str() {
        "browse" | "artwork" | "import" => {
            let state = app.state::<State>();
            let file = if r.op == "import" {
                let Some(file) = app
                    .dialog()
                    .file()
                    .add_filter("TreadDock JSON", &["json"])
                    .blocking_pick_file()
                else {
                    return Ok(Value::Null);
                };
                Some(file.into_path()?)
            } else {
                None
            };
            let mut catalog = state
                .catalog
                .lock()
                .map_err(|_| anyhow::anyhow!("Catalog unavailable"))?;
            if let Some(path) = file {
                catalog.import(&dir, &path)?;
                return Ok(json!(true));
            }
            if r.op == "artwork" {
                return catalog.artwork(&dir, &r.link);
            }
            return catalog.browse(&dir, &r.query.context("Missing search")?);
        }
        "hub" => {
            return open(if r.id > 0 {
                format!("https://wgmods.net/{}/", r.id)
            } else {
                "https://wgmods.net/".into()
            });
        }
        "policy" => {
            return open(
                "https://worldoftanks.eu/en/content/guide/fair-play/prohibited-mods/".into(),
            );
        }
        "page" => {
            return Ok(json!(catalog::page(
                &catalog::open(&dir)?,
                r.filter.context("Filter required")?
            )?));
        }
        "bookmark" => {
            let mut c = catalog::open(&dir)?;
            let tx = c.transaction()?;
            let entry = r.entry.context("Entry required")?;
            let exists: bool = tx.query_row(
                "SELECT EXISTS(SELECT 1 FROM mods WHERE id=?)",
                [entry.id],
                |r| r.get(0),
            )?;
            if !exists {
                catalog::save(&tx, &entry)?;
            }
            tx.commit()?;
            return Ok(Value::Null);
        }
        "save" => {
            catalog::save(&catalog::open(&dir)?, &r.entry.context("Entry required")?)?;
            return Ok(Value::Null);
        }
        _ => {}
    }
    let state = app.state::<State>();
    let channel = || {
        state
            .channel
            .try_lock()
            .map_err(|_| anyhow::anyhow!("Update check in progress"))
    };
    // Feed I/O must not hold the game/transaction lock.
    if r.op == "check" {
        return channel()?.check(app);
    }
    let mut s = state
        .session
        .try_lock()
        .map_err(|_| anyhow::anyhow!("Busy"))?;
    let lock = fs::OpenOptions::new()
        .create(true)
        .truncate(false)
        .write(true)
        .open(dir.join("operation.lock"))?;
    fs2::FileExt::try_lock_exclusive(&lock).context("Another operation is active")?;
    state.cancel.store(false, Ordering::Relaxed);
    let start = Instant::now();
    let bytes = AtomicU64::new(0);
    let last = AtomicU64::new(0);
    let progress = |n| {
        let total = bytes.fetch_add(n, Ordering::Relaxed) + n;
        let now = start.elapsed().as_millis() as u64;
        if now - last.load(Ordering::Relaxed) >= 150 {
            last.store(now, Ordering::Relaxed);
            let _ = app.emit("bytes", total);
        }
    };
    let work = Work {
        cancel: &state.cancel,
        progress: &progress,
    };
    let mut inv = inventory::read(&dir)?;
    let paths = dir.join("clients.json");
    match r.op.as_str() {
        "status" | "add" => {
            if paths.try_exists()? {
                s.manual = serde_json::from_slice(&fs::read(paths)?)?
            }
            if r.op == "add" {
                let Some(folder) = app.dialog().file().blocking_pick_folder() else {
                    return Ok(Value::Null);
                };
                let path = folder.into_path()?;
                game::read(&path)?;
                if !s.manual.contains(&path) {
                    s.manual.push(path);
                    inventory::atomic(&dir, "clients.json", &s.manual)?
                }
            }
            s.games = game::detect(s.manual.clone());
            return Ok(
                json!({"games":s.games,"running":game::running(),"inventory":inv,"size":inv.cache(&dir,None)?,"version":app.package_info().version.to_string()}),
            );
        }
        "play" => {
            ensure!(inv.pending.is_none(), "Recover first");
            let g = s.games.get(r.index).context("Select a game")?;
            if g.steam {
                return open("steam://run/1407200".into());
            }
            ensure!(g.available, "Game Center unavailable");
            app.opener().open_path(game::CENTER, None::<String>)?;
        }
        "preview" => {
            s.preview = None;
            let g = s.games.get(r.index).context("Select a game")?.clone();
            ensure!(
                r.version.is_empty() || r.version == g.version,
                "Incompatible game version"
            );
            ensure!(!game::running(), "Close World of Tanks first");
            if let Some(q) = &r.query {
                state
                    .catalog
                    .lock()
                    .map_err(|_| anyhow::anyhow!("Catalog unavailable"))?
                    .validate(&dir, &r, q)?;
            }
            ensure!(
                r.id < 1_000_000_000,
                "Legacy author packages can only be removed or rolled back"
            );
            let dir = tempfile::TempDir::new_in(&dir)?;
            let path = if r.link.is_empty() {
                let Some(file) = app
                    .dialog()
                    .file()
                    .add_filter("Mod", &["wotmod", "zip", "7z", "rar", "exe", "msi"])
                    .blocking_pick_file()
                else {
                    return Ok(Value::Null);
                };
                file.into_path()?
            } else {
                download::fetch(&r.link, dir.path(), &work)?
            };
            app.emit("validating", ())?;
            let mut pre = package::inspect(path, g, dir, &work)?;
            if !r.link.is_empty() {
                pre.source = r.link
            }
            ensure!(
                r.expected.is_empty() || pre.hash.eq_ignore_ascii_case(&r.expected),
                "SHA-256 mismatch"
            );
            if pre.signature.is_empty() {
                pre.conflicts = inv.plan(&pre, r.id, r.title.clone()).conflicts()?;
            }
            let result = json!(pre);
            s.preview = Some((r.id, r.title, pre));
            return Ok(result);
        }
        "discard" => s.preview = None,
        "install" => {
            let (id, title, pre) = s.preview.take().context("Preview first")?;
            ensure!(
                id > 0
                    && id == r.id
                    && title == r.title
                    && r.confirmed
                    && !r.title.trim().is_empty()
                    && r.title.len() <= 256
                    && inv.pending.is_none(),
                "Confirm current Mod Hub listing, requirements and Fair Play compliance"
            );
            ensure!(
                game::read(&pre.game.root)? == pre.game && !game::running(),
                "Game running or build changed"
            );
            if !pre.signature.is_empty() {
                package::external(&pre, r.consent)?;
                return Ok(json!("external"));
            }
            let change = inv.plan(&pre, id, r.title);
            inv.commit(&dir, change, Some(&pre), &work)?;
        }
        "remove" => {
            let g = s.games.get(r.index).context("Select game")?;
            let old = inv
                .installed
                .iter()
                .find(|f| f.id == r.id && f.root == g.root && f.version == r.version)
                .context("Unknown mod")?
                .clone();
            inv.commit(
                &dir,
                inventory::Change {
                    old: Some(old),
                    new: None,
                },
                None,
                &work,
            )?
        }
        "undo" => {
            let change = inv.undo.clone().context("No rollback")?;
            ensure!(
                change.new.is_none() || r.confirmed,
                "Recheck Fair Play before restoring"
            );
            inv.commit(&dir, change, None, &work)?
        }
        "recover" => inv.recover(&dir)?,
        "clean" => {
            inv.cache(&dir, Some(r.days))?;
        }

        "download" => channel()?.download(&dir, &work, |n| {
            let _ = app.emit("update-size", n);
        })?,
        "restart" => {
            ensure!(
                inv.pending.is_none() && s.preview.is_none(),
                "Finish pending changes"
            );
            channel()?.install(r.consent)?
        }
        _ => bail!("Unknown action"),
    }
    Ok(Value::Null)
}
#[tauri::command]
async fn action(webview: tauri::Webview, app: AppHandle, r: Request) -> Result<Value, String> {
    if webview.label() != "main" {
        return Err("Local UI only".into());
    }
    tauri::async_runtime::spawn_blocking(move || dispatch(&app, r).map_err(|e| format!("{e:#}")))
        .await
        .map_err(|e| e.to_string())?
}
#[tauri::command]
fn cancel(webview: tauri::Webview, state: tauri::State<State>) {
    if webview.label() != "main" {
        return;
    }
    state.cancel.store(true, Ordering::Relaxed)
}
pub fn run() {
    #[allow(deprecated)] // Match the Tauri updater TLS provider.
    let _ = rustls::crypto::ring::default_provider().install_default();
    tauri::Builder::default()
        .manage(State::default())
        .plugin(tauri_plugin_dialog::init())
        .plugin(tauri_plugin_opener::init())
        .plugin(tauri_plugin_updater::Builder::new().build())
        .on_window_event(|w, e| {
            if matches!(
                e,
                tauri::WindowEvent::Focused(_) | tauri::WindowEvent::Resized(_)
            ) {
                let active = w.is_focused().unwrap_or(true) && !w.is_minimized().unwrap_or(false);
                if let Some(view) = w.get_webview("main") {
                    let _ = view.with_webview(move |platform| {
                        use webview2_com::Microsoft::Web::WebView2::Win32::*;
                        use windows_core::Interface;
                        // SAFETY: Tauri runs this callback on the window thread while the controller is alive.
                        unsafe {
                            if let Ok(web) = platform
                                .controller()
                                .CoreWebView2()
                                .and_then(|web| web.cast::<ICoreWebView2_19>())
                            {
                                let _ = web.SetMemoryUsageTargetLevel(if active {
                                    COREWEBVIEW2_MEMORY_USAGE_TARGET_LEVEL_NORMAL
                                } else {
                                    COREWEBVIEW2_MEMORY_USAGE_TARGET_LEVEL_LOW
                                });
                            }
                        }
                    });
                }
            }
            if let tauri::WindowEvent::CloseRequested { api, .. } = e
                && w.state::<State>().session.try_lock().is_err()
            {
                api.prevent_close()
            }
        })
        .invoke_handler(tauri::generate_handler![action, cancel])
        .run(tauri::generate_context!())
        .expect("TreadDock startup failed");
}
