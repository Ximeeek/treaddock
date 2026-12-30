//! Opt-in offline profile. No game paths, user content or network.
use crate::{catalog, game, package};
use anyhow::Result;
use serde_json::json;
use std::{fs, io::Write, sync::atomic::AtomicBool, time::Instant};
pub fn fixture() -> Result<()> {
    let d = tempfile::tempdir()?;
    let root = d.path();
    let mut db = catalog::open(root)?;
    let txn = db.transaction()?;
    for id in 1..=50000 {
        catalog::save(
            &txn,
            &catalog::Entry {
                id,
                title: format!("Track {id:05}"),
                ..Default::default()
            },
        )?
    }
    txn.commit()?;
    let mut times = vec![];
    for i in 0..30 {
        let now = Instant::now();
        let _ = catalog::page(
            &db,
            catalog::Filter {
                query: format!("track 49{i:02}"),
                ..Default::default()
            },
        )?;
        times.push(now.elapsed().as_micros() as u64);
    }
    times.sort();
    let path = root.join("sample.zip");
    let mut z = zip::ZipWriter::new(fs::File::create_new(&path)?);
    z.start_file(
        "res_mods/1.2.3.4/sample.dds",
        zip::write::SimpleFileOptions::default().compression_method(zip::CompressionMethod::Stored),
    )?;
    for _ in 0..2048 {
        z.write_all(&[1; 65536])?
    }
    drop(z.finish()?);
    let game = game::Game {
        root: root.into(),
        version: "1.2.3.4".into(),
        build: "1".into(),
        realm: "test".into(),
        steam: false,
        available: false,
    };
    let work = package::Work {
        cancel: &AtomicBool::new(false),
        progress: &|_| {},
    };
    let now = Instant::now();
    for _ in 0..6 {
        package::inspect(
            path.clone(),
            game.clone(),
            tempfile::tempdir_in(root)?,
            &work,
        )?;
    }
    let mib = 768.0 / now.elapsed().as_secs_f64();
    fs::write(
        std::env::temp_dir().join(format!("treaddock-{}.fixture", std::process::id())),
        json!({"queryP95us":times[28],"inspectMiBs":mib}).to_string(),
    )?;
    Ok(())
}
