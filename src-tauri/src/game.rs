use anyhow::{Context, Result, ensure};
use serde::Serialize;
use std::{
    fs,
    os::windows::fs::MetadataExt,
    path::{Path, PathBuf},
};
use sysinfo::{ProcessRefreshKind, ProcessesToUpdate, System};

#[derive(Serialize, Clone, Debug, PartialEq)]
pub struct Game {
    pub root: PathBuf,
    pub version: String,
    pub build: String,
    pub realm: String,
    pub steam: bool,
    pub available: bool,
}
pub const CENTER: &str = r"C:\ProgramData\Wargaming.net\GameCenter\wgc.exe";

pub fn running() -> bool {
    let mut s = System::new();
    s.refresh_processes_specifics(ProcessesToUpdate::All, true, ProcessRefreshKind::nothing());
    s.processes().is_empty()
        || s.processes().values().any(|p| {
            p.name()
                .to_string_lossy()
                .to_ascii_lowercase()
                .starts_with("worldoftanks")
        })
}
pub fn plain(p: &Path) -> Result<()> {
    ensure!(
        p.is_absolute() && p.to_string_lossy().as_bytes().get(1) == Some(&b':'),
        "Local drive required"
    );
    for part in p.ancestors() {
        match fs::symlink_metadata(part) {
            Ok(m) => ensure!(
                m.file_attributes() & 0x400 == 0,
                "Reparse point: {}",
                part.display()
            ),
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => (),
            Err(e) => return Err(e.into()),
        }
    }
    Ok(())
}
fn tag<'a>(s: &'a str, k: &str) -> Option<&'a str> {
    Some(
        s.split_once(&format!("<{k}>"))?
            .1
            .split_once(&format!("</{k}>"))?
            .0
            .trim(),
    )
}
pub fn read(root: &Path) -> Result<Game> {
    plain(root)?;
    ensure!(
        root.join("WorldOfTanks.exe").is_file() || root.join("win64/WorldOfTanks.exe").is_file(),
        "Select the World of Tanks PC root folder"
    );
    let xml = root.join("version.xml");
    plain(&xml)?;
    ensure!(xml.metadata()?.len() < 65536, "Invalid version.xml");
    let s = fs::read_to_string(xml)?;
    let (v, b) = tag(&s, "version")
        .context("Missing version")?
        .split_once('#')
        .context("Missing build")?;
    let v = v.trim().trim_start_matches("v.");
    let b = b.trim();
    ensure!(
        v.split('.').count() == 4
            && v.split('.')
                .all(|x| x.parse::<u32>().is_ok() && x.bytes().all(|c| c.is_ascii_digit()))
            && b.parse::<u64>().is_ok(),
        "Invalid game version"
    );
    let steam = root
        .parent()
        .and_then(Path::parent)
        .is_some_and(|p| p.join("appmanifest_1407200.acf").is_file());
    Ok(Game {
        root: root.into(),
        version: v.into(),
        build: b.into(),
        realm: tag(&s, "realm").unwrap_or("?").to_owned(),
        steam,
        available: steam || Path::new(CENTER).is_file(),
    })
}
pub fn detect(mut paths: Vec<PathBuf>) -> Vec<Game> {
    let apps = Path::new(CENTER).parent().unwrap().join("apps");
    for app in fs::read_dir(apps)
        .into_iter()
        .flatten()
        .flatten()
        .filter(|a| a.file_name().to_string_lossy().starts_with("wot."))
    {
        for file in fs::read_dir(app.path()).into_iter().flatten().flatten() {
            if file.metadata().is_ok_and(|m| m.len() < 4096)
                && let Ok(s) = fs::read_to_string(file.path())
            {
                paths.push(s.trim().into())
            }
        }
    }
    for base in [
        r"C:\Program Files (x86)\Steam",
        r"C:\SteamLibrary",
        r"D:\SteamLibrary",
        r"D:\Steam",
    ] {
        paths.push(Path::new(base).join("steamapps/common/World of Tanks"));
    }
    if let Ok(vdf) =
        fs::read_to_string(r"C:\Program Files (x86)\Steam\steamapps\libraryfolders.vdf")
    {
        for l in vdf.lines().filter(|l| l.trim().starts_with("\"path\"")) {
            if let Some(p) = l.split('"').nth(3) {
                paths.push(
                    Path::new(&p.replace("\\\\", "\\")).join("steamapps/common/World of Tanks"),
                )
            }
        }
    }
    let mut seen = std::collections::HashSet::new();
    paths
        .into_iter()
        .filter(|p| seen.insert(p.to_string_lossy().to_lowercase()))
        .filter_map(|p| read(&p).ok())
        .collect()
}
