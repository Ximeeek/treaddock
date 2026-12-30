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
