use anyhow::{Context, Result};

use tauri::{
    Emitter, LogicalPosition, LogicalSize, Manager, Url, WebviewBuilder, WebviewUrl,
    webview::{DownloadEvent, NewWindowResponse},
};

fn allowed(u: &Url) -> bool {
    u.scheme() == "https"
        && u.host_str() == Some("wgmods.net")
        && u.port().is_none()
        && u.username().is_empty()
        && u.password().is_none()
        && !u.path().starts_with("/api/")
        && !u.path().starts_with("/modder-section/")
}
fn listing(u: &Url) -> Option<u32> {
    let id = u.path().trim_matches('/').parse::<u32>().ok()?;
    (allowed(u) && id > 0 && u.path() == format!("/{id}/")).then_some(id)
}
fn parse_selection(fragment: &str) -> Option<serde_json::Value> {
    if fragment.len() > 8192 {
        return None;
    }
    let decoded = percent_encoding::percent_decode_str(fragment)
        .decode_utf8()
        .ok()?;
    let v: serde_json::Value = serde_json::from_str(&decoded).ok()?;
    let id = listing(&Url::parse(v["page"].as_str()?).ok()?)?;
    let title = v["title"].as_str()?.trim();
    let version = v["version"].as_str()?;
    let link = v["link"].as_str()?;
    if title.is_empty()
        || title.len() > 256
        || version.len() > 40
        || !version.chars().all(|c| c.is_ascii_digit() || c == '.')
    {
        return None;
    }
    crate::download::media(link).ok()?;
    Some(serde_json::json!({"id":id,"title":title,"version":version,"link":link}))
}
pub fn display(app: &tauri::AppHandle, op: &str, query: &str, top: u32, height: u32) -> Result<()> {
    let window = app.get_window("main").context("Window")?;
    let existing = app.get_webview("catalog");
    if op == "hide" {
        if let Some(view) = existing {
            view.hide()?
        }
        return Ok(());
    }
    let width = window.inner_size()?.width as f64 / window.scale_factor()?;
    let pos = LogicalPosition::new(0., top as f64);
    let size = LogicalSize::new(width, height as f64);
    let view = if let Some(view) = existing {
        view
    } else {
        let target = app.clone();
        let builder = WebviewBuilder::new(
            "catalog",
            WebviewUrl::External("https://wgmods.net/".parse()?),
        )
        .initialization_script(include_str!("selection.js"))
        .on_navigation(move |url| {
            if url.host_str() == Some("selection.invalid") {
                let selection = url.fragment().and_then(parse_selection);
                let _ = target.emit_to("main", "selection", selection);
                return false;
            }
            allowed(url)
        })
        .on_new_window(|_, _| NewWindowResponse::Deny)
        .on_download(|view, event| {
            if matches!(event, DownloadEvent::Requested { .. }) {
                let _ = view.emit_to("main", "selection", serde_json::Value::Null);
            }
            false
        });
        window.add_child(builder, pos, size)?
    };
    view.set_position(pos)?;
    view.set_size(size)?;
    view.set_zoom((width / 1190.).clamp(0.65, 1.0))?;
    match op {
        "search" => view.navigate(search_url(query)?)?,
        "back" => view.eval("history.back()")?,
        "reload" => view.reload()?,
        "home" => view.navigate("https://wgmods.net/".parse()?)?,
        _ => (),
    }
    view.show()?;
    Ok(())
}
#[test]
fn canonical_pages() {
    assert_eq!(
        listing(&"https://wgmods.net/46/".parse().unwrap()),
        Some(46)
    );
    for s in [
        "https://wgmods.net.evil.com/46/",
        "https://wgmods.net/api/46/",
        "https://wgmods.net/0/",
        "http://wgmods.net/46/",
    ] {
        assert_eq!(listing(&s.parse().unwrap()), None);
    }
}

#[test]
fn explicit_selection_only() {
    let fixture = r#"{"page":"https://wgmods.net/123/","title":"Synthetic fixture","version":"2.1.0","link":"https://wgmods.net/media/a.exe"}"#;
    assert_eq!(parse_selection(fixture).unwrap()["id"], 123);
    for changed in [
        fixture.replace("/media/", "/api/"),
        fixture.replace(".exe", ".bat"),
        fixture.replace("wgmods.net", "wgmods.net.invalid"),
        fixture.replace("2.1.0", "unknown"),
    ] {
        assert!(parse_selection(&changed).is_none());
    }
}

fn search_url(query: &str) -> Result<Url> {
    anyhow::ensure!(
        !query.trim().is_empty() && query.len() <= 512,
        "Invalid query"
    );
    let mut url = Url::parse("https://wgmods.net/search/")?;
    url.query_pairs_mut().append_pair("title", query.trim());
    Ok(url)
}
#[test]
fn public_search() {
    assert_eq!(
        search_url(" A&B ").unwrap().as_str(),
        "https://wgmods.net/search/?title=A%26B"
    );
    assert!(search_url(" ").is_err());
}
