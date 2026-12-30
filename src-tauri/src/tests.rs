use super::{game, inventory, package};
use std::{
    fs,
    io::{Cursor, Write},
    sync::atomic::AtomicBool,
};
use tempfile::tempdir;
fn archive(name: &str, bytes: &[u8]) -> Vec<u8> {
    let mut z = zip::ZipWriter::new(Cursor::new(vec![]));
    z.start_file(
        name,
        zip::write::SimpleFileOptions::default().compression_method(zip::CompressionMethod::Stored),
    )
    .unwrap();
    z.write_all(bytes).unwrap();
    z.finish().unwrap().into_inner()
}
fn client(root: &std::path::Path, v: &str) -> game::Game {
    fs::write(root.join("WorldOfTanks.exe"), b"fixture").unwrap();
    fs::write(
        root.join("version.xml"),
        format!("<version> v.{v} #1018 </version><realm> EU </realm>"),
    )
    .unwrap();
    game::read(root).unwrap()
}
fn work() -> package::Work<'static> {
    static CANCEL: AtomicBool = AtomicBool::new(false);
    package::Work {
        cancel: &CANCEL,
        progress: &|_| {},
    }
}
#[test]
fn lifecycle() {
    let d = tempdir().unwrap();
    let root = d.path();
    let mut inv = inventory::Inventory::default();
    let g = client(root, "2.4.2.2");
    let file = root.join("pack.zip");
    let path = "mods/2.4.2.2/example.wotmod";
    let dest = root.join(path);
    let prepare = |data: &[u8]| {
        fs::write(&file, archive(path, &archive("res/a.dds", data))).unwrap();
        package::inspect(file.clone(), g.clone(), tempdir().unwrap(), &work()).unwrap()
    };
    let first = prepare(b"one");
    let c = inv.plan(&first, 12, "Test".into());
    fs::create_dir_all(dest.parent().unwrap()).unwrap();
    fs::write(&dest, b"manual").unwrap();
    assert!(inv.commit(root, c.clone(), Some(&first), &work()).is_err());
    assert_eq!(fs::read(&dest).unwrap(), b"manual");
    fs::remove_file(&dest).unwrap();
    inv.commit(root, c, Some(&first), &work()).unwrap();
    let original = fs::read(&dest).unwrap();
    let next = prepare(b"two");
    let c = inv.plan(&next, 12, "Test".into());
    inv.commit(root, c, Some(&next), &work()).unwrap();
    assert_ne!(original, fs::read(&dest).unwrap());
    inv = inventory::read(root).unwrap();
    inv.commit(root, inv.undo.clone().unwrap(), None, &work())
        .unwrap();
    assert_eq!(original, fs::read(&dest).unwrap());
    let del = inventory::Change {
        old: Some(inv.installed[0].clone()),
        new: None,
    };
    fs::write(&dest, b"config edit").unwrap();
    assert!(inv.commit(root, del.clone(), None, &work()).is_err());
    fs::write(&dest, &original).unwrap();
    inv.pending = Some(del.clone());
    fs::remove_file(&dest).unwrap();
    inv.recover(root).unwrap();
    assert_eq!(original, fs::read(&dest).unwrap());
    inv.commit(root, del, None, &work()).unwrap();
    assert!(!dest.exists());
    client(root, "2.4.2.3");
    assert!(
        inv.commit(root, inv.undo.clone().unwrap(), None, &work())
            .is_err()
    );
}
#[test]
fn malicious_and_cancel() {
    let d = tempdir().unwrap();
    let g = client(d.path(), "2.4.2.2");
    let p = d.path().join("bad.zip");
    for name in [
        "../escape",
        "res_mods/2.4.2.2/a.dll",
        "mods/2.4.2.1/a.wotmod",
        "res_mods/2.4.2.2/a.dds",
    ] {
        fs::write(&p, archive(name, b"MZpayload")).unwrap();
        assert!(package::inspect(p.clone(), g.clone(), tempdir().unwrap(), &work()).is_err())
    }
    assert!(
        package::Work {
            cancel: &AtomicBool::new(true),
            progress: &|_| {}
        }
        .copy(&b"data"[..], std::io::sink(), 10)
        .is_err()
    );
    assert!(work().copy(&b"data"[..], std::io::sink(), 3).is_err())
}
#[test]
fn synthetic_installers_never_execute() {
    let d = tempdir().unwrap();
    let g = client(d.path(), "2.4.2.2");
    for (name, data) in [
        ("fixture.exe", b"MZfixture".as_slice()),
        ("fixture.msi", &[208, 207, 17, 224, 161, 177, 26, 225]),
    ] {
        let p = d.path().join(name);
        fs::write(&p, data).unwrap();
        let pre = package::inspect(p, g.clone(), tempdir().unwrap(), &work()).unwrap();
        assert!(package::external(&pre, false).is_err())
    }
}
#[test]
fn system_seven_zip() {
    let tool = r"C:\Program Files\7-Zip\7z.exe";
    if !std::path::Path::new(tool).exists() {
        return;
    }
    let d = tempdir().unwrap();
    let g = client(d.path(), "2.4.2.2");
    fs::write(
        d.path().join("example.wotmod"),
        archive("res/a.dds", b"data"),
    )
    .unwrap();
    assert!(
        std::process::Command::new(tool)
            .current_dir(d.path())
            .args(["a", "pack.7z", "example.wotmod"])
            .output()
            .unwrap()
            .status
            .success()
    );
    assert_eq!(
        package::inspect(d.path().join("pack.7z"), g, tempdir().unwrap(), &work())
            .unwrap()
            .files
            .len(),
        1
    )
}
#[test]
fn stored_rar_and_standalone() {
    let d = tempdir().unwrap();
    let game = client(d.path(), "2.4.2.2");
    let data = archive("res/a.dds", b"data");
    let file = d.path().join("sample.wotmod");
    fs::write(&file, &data).unwrap();
    let p = package::inspect(file, game.clone(), tempdir().unwrap(), &work()).unwrap();
    if !std::path::Path::new(r"C:\Program Files\7-Zip\7z.exe").exists() {
        return;
    }
    // Construct a single stored RAR4 record without downloading a fixture.
    fn block(out: &mut Vec<u8>, kind: u8, flags: u16, payload: &[u8]) {
        let mut h = vec![kind];
        h.extend(flags.to_le_bytes());
        h.extend(((7 + payload.len()) as u16).to_le_bytes());
        h.extend(payload);
        out.extend((crc32fast::hash(&h) as u16).to_le_bytes());
        out.extend(h)
    }
    let mut out = b"Rar!\x1a\x07\0".to_vec();
    block(&mut out, 0x73, 0, &[0; 6]);
    let mut payload = vec![];
    for _ in 0..2 {
        payload.extend((data.len() as u32).to_le_bytes())
    }
    payload.push(2);
    payload.extend(crc32fast::hash(&data).to_le_bytes());
    payload.extend([0, 0, 0, 0, 20, 0x30]);
    let name = b"sample.wotmod";
    payload.extend((name.len() as u16).to_le_bytes());
    payload.extend(32_u32.to_le_bytes());
    payload.extend(name);
    block(&mut out, 0x74, 0x8000, &payload);
    out.extend(data);
    block(&mut out, 0x7b, 0, &[]);
    let file = d.path().join("fixture.rar");
    fs::write(&file, out).unwrap();
    let rar = package::inspect(file, game, tempdir().unwrap(), &work()).unwrap();
    assert_eq!(p.files, rar.files)
}

#[test]
fn signed_version_and_corruption() {
    use serde_json::json;
    use tauri::test::{mock_builder, mock_context, noop_assets};
    use tauri_plugin_updater::UpdaterExt;
    let mut ctx = mock_context(noop_assets());
    ctx.config_mut().plugins.0.insert(
        "updater".into(),
        json!({"pubkey":include_str!("../fixtures/test.pub").trim(),"requireSignedVersion":true}),
    );
    let app = mock_builder()
        .plugin(tauri_plugin_updater::Builder::new().build())
        .build(ctx)
        .unwrap();
    let updater = app
        .updater_builder()
        .pubkey(include_str!("../fixtures/test.pub").trim())
        .endpoints(vec!["https://updates.invalid/latest.json".parse().unwrap()])
        .unwrap()
        .build()
        .unwrap();
    let manifest = |version: &str, platform: &str, sig: &str| json!({"version":version,"platforms":{(platform):{"url":"https://updates.invalid/fixture.exe","signature":sig}}});
    let win = "windows-x86_64";
    let sig = include_str!("../fixtures/message.txt.sig").trim();
    let bytes = include_bytes!("../fixtures/message.txt");
    let update = updater
        .restore_update(manifest("0.2.0", win, sig))
        .unwrap()
        .unwrap();
    update.verify(bytes).unwrap();
    assert!(update.verify(&bytes[..10]).is_err());
    assert!(
        updater
            .restore_update(manifest("0.2.0", win, "invalid"))
            .unwrap()
            .unwrap()
            .verify(bytes)
            .is_err()
    );
    assert!(
        updater
            .restore_update(manifest("0.3.0", win, sig))
            .unwrap()
            .unwrap()
            .verify(bytes)
            .is_err()
    );
    assert!(
        updater
            .restore_update(manifest("0.0.1", win, sig))
            .unwrap()
            .is_none()
    );
    assert!(
        updater
            .restore_update(manifest("0.2.0", "linux-x86_64", sig))
            .is_err()
    );
}

// Opt in after publication. Verifies the public GitHub redirect chain and
// version-bound signature, then discards the installer without executing it.
#[test]
#[ignore = "requires a published release and network"]
fn published_release() {
    #[allow(deprecated)]
    let _ = rustls::crypto::ring::default_provider().install_default();
    use tauri::test::{mock_builder, mock_context, noop_assets};
    use tauri_plugin_updater::UpdaterExt;
    let mut ctx = mock_context(noop_assets());
    ctx.package_info_mut().version = "0.1.0".parse().unwrap();
    ctx.config_mut().plugins.0.insert(
        "updater".into(),
        serde_json::json!({
            "pubkey":include_str!("../stable.pub").trim(),"requireSignedVersion":true
        }),
    );
    let app = mock_builder()
        .plugin(tauri_plugin_updater::Builder::new().build())
        .build(ctx)
        .unwrap();
    let updater = app
        .updater_builder()
        .endpoints(vec![
            "https://github.com/Ximeeek/treaddock/releases/latest/download/latest.json"
                .parse()
                .unwrap(),
        ])
        .unwrap()
        .configure_client(|c| c.redirect(super::update::redirects()))
        .build()
        .unwrap();
    let update = tauri::async_runtime::block_on(updater.check())
        .unwrap()
        .unwrap();
    assert_eq!(update.version, env!("CARGO_PKG_VERSION"));
    assert_eq!(
        update.download_url.as_str(),
        format!(
            "https://github.com/Ximeeek/treaddock/releases/download/v{0}/TreadDock_{0}_x64-setup.exe",
            update.version
        )
    );
    let dir = tempdir().unwrap();
    let path = dir.path().join("release.exe");
    super::download::stream(
        update.download_url.clone(),
        &path,
        32 * 1024 * 1024,
        &work(),
    )
    .unwrap();
    let mut bytes = fs::read(path).unwrap();
    update.verify(&bytes).unwrap();
    use sha2::{Digest, Sha256};
    println!(
        "Verified {} SHA256 {:x}",
        update.version,
        Sha256::digest(&bytes)
    );
    bytes[0] ^= 1;
    assert!(update.verify(&bytes).is_err());
}

#[test]
fn busy_session_excludes_restart() {
    let state = super::State::default();
    let operation = state.session.lock().unwrap();
    assert!(state.session.try_lock().is_err());
    drop(operation);
    assert!(state.session.try_lock().is_ok());
}

#[test]
fn failed_transport_leaves_no_artifact() {
    #[allow(deprecated)]
    let _ = rustls::crypto::ring::default_provider().install_default();
    let dir = tempdir().unwrap();
    let path = dir.path().join("broken.zip");
    let err = super::download::stream(
        "https://127.0.0.1/broken.zip".parse().unwrap(),
        &path,
        32,
        &work(),
    )
    .unwrap_err();
    assert!(err.downcast_ref::<reqwest::Error>().is_some());
    assert!(!path.exists());
}

#[test]
#[ignore = "requests two publisher releases, staging only in temporary directories"]
fn publisher_preview_and_rollback() {
    #[allow(deprecated)]
    let _ = rustls::crypto::ring::default_provider().install_default();
    let data: serde_json::Value =
        serde_json::from_str(include_str!("../../src/releases.json")).unwrap();
    for (key, count) in [(913034998_u64, 1), (875808658, 2)] {
        let item = data["items"]
            .as_array()
            .unwrap()
            .iter()
            .find(|row| row["asset"] == key)
            .unwrap();
        let selection: super::Request = serde_json::from_value(item.clone()).unwrap();
        let game_dir = tempdir().unwrap();
        let game = client(game_dir.path(), &selection.version);
        let stage = tempdir().unwrap();
        let path = super::publisher::fetch(&selection, stage.path(), &work()).unwrap();
        let preview = package::inspect(path, game, stage, &work()).unwrap();
        assert_eq!(preview.hash, selection.expected);
        assert!(preview.signature.is_empty());
        assert_eq!(preview.files.len(), count);
        let mut inventory = inventory::Inventory::default();
        let change = inventory.plan(&preview, selection.id, selection.title);
        inventory
            .commit(game_dir.path(), change, Some(&preview), &work())
            .unwrap();
        for file in &preview.files {
            assert_eq!(
                package::digest(&game_dir.path().join(&file.path)).unwrap(),
                file.hash
            );
        }
        inventory
            .commit(
                game_dir.path(),
                inventory.undo.clone().unwrap(),
                None,
                &work(),
            )
            .unwrap();
        for file in &preview.files {
            assert!(!game_dir.path().join(&file.path).exists());
        }
    }
}
