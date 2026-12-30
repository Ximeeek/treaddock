use crate::game::{self, Game};
use anyhow::{Context, Result, bail, ensure};
use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};
use std::{
    fs::File,
    io::{Read, Seek, Write},
    os::windows::{fs::OpenOptionsExt, process::CommandExt},
    path::{Path, PathBuf},
    process::{Command, Stdio},
    sync::atomic::{AtomicBool, Ordering},
};
use tempfile::{NamedTempFile, TempDir};

pub const LIMIT: u64 = 512 * 1024 * 1024;
const MAX_FILES: usize = 2048;
#[derive(Clone, Serialize, Deserialize, Debug, PartialEq)]
pub struct Item {
    pub path: String,
    pub hash: String,
    pub size: u64,
}
#[derive(Serialize)]
pub struct Preview {
    pub source: String,
    pub hash: String,
    pub kind: String,
    pub files: Vec<Item>,
    pub signature: String,
    pub game: Game,
    pub conflicts: Vec<String>,
    #[serde(skip)]
    pub dir: TempDir,
    #[serde(skip)]
    pub input: PathBuf,
}
pub struct Work<'a> {
    pub cancel: &'a AtomicBool,
    pub progress: &'a dyn Fn(u64),
}
impl Work<'_> {
    pub fn check(&self) -> Result<()> {
        ensure!(!self.cancel.load(Ordering::Relaxed), "Cancelled");
        Ok(())
    }
    pub fn copy(
        &self,
        mut input: impl Read,
        mut out: impl Write,
        limit: u64,
    ) -> Result<(String, u64)> {
        let mut hash = Sha256::new();
        let mut size = 0;
        let mut buf = [0; 65536];
        loop {
            self.check()?;
            let n = input.read(&mut buf)?;
            if n == 0 {
                break;
            }
            size += n as u64;
            ensure!(size <= limit, "Package size limit exceeded");
            out.write_all(&buf[..n])?;
            hash.update(&buf[..n]);
            (self.progress)(n as u64)
        }
        Ok((format!("{:x}", hash.finalize()), size))
    }
}
pub fn digest(p: &Path) -> Result<String> {
    Ok(Work {
        cancel: &AtomicBool::new(false),
        progress: &|_| {},
    }
    .copy(File::open(p)?, std::io::sink(), LIMIT)?
    .0)
}
pub fn safe(name: &str) -> Result<()> {
    ensure!(name.len() <= 220 && !name.is_empty(), "Invalid path length");
    for part in name.split('/') {
        let base = part.split('.').next().unwrap().trim().to_uppercase();
        ensure!(
            !part.is_empty()
                && !part.ends_with(['.', ' '])
                && !part.starts_with([' ', '@'])
                && !part.contains(['\\', ':', '*', '?', '<', '>', '"', '|', '~'])
                && !part
                    .chars()
                    .any(|c| c.is_control() || ('\u{202a}'..='\u{202e}').contains(&c))
                && !matches!(
                    base.as_str(),
                    "CON" | "AUX" | "PRN" | "NUL" | "CONIN$" | "CONOUT$"
                )
                && !(base.chars().count() == 4
                    && (base.starts_with("COM") || base.starts_with("LPT"))),
            "Unsafe path: {name}"
        );
    }
    Ok(())
}
pub fn target(name: &str, version: &str) -> Result<String> {
    safe(name)?;
    let lower = name.to_lowercase();
    if !name.contains('/') && lower.ends_with(".wotmod") {
        return Ok(format!("mods/{version}/{name}"));
    }
    let mut parts = name.split('/');
    let dir = parts.next().unwrap();
    ensure!(
        matches!(dir, "mods" | "res_mods") && parts.next() == Some(version),
        "Expected mods/{version} or res_mods/{version}: {name}"
    );
    ensure!(
        if dir == "mods" {
            lower.ends_with(".wotmod")
        } else {
            [
                ".dds",
                ".png",
                ".jpg",
                ".xml",
                ".json",
                ".mo",
                ".bnk",
                ".wem",
                ".atlas",
                ".model",
                ".visual",
                ".primitives",
                ".font",
                ".tga",
                ".txt",
                ".ogg",
            ]
            .iter()
            .any(|ext| lower.ends_with(ext))
        },
        "Unsupported payload: {name}"
    );
    Ok(name.into())
}
fn identify(head: &[u8], ext: &str) -> Result<&'static str> {
    Ok(match (head, ext) {
        ([80, 75, 3, 4, ..], "wotmod") => "WOTMOD",
        ([80, 75, 3, 4, ..], "zip") => "ZIP",
        ([55, 122, 188, 175, 39, 28, ..], "7z") => "7Z",
        ([82, 97, 114, 33, 26, 7, 0 | 1, ..], "rar") => "RAR",
        ([77, 90, ..], "exe") => "EXE",
        ([208, 207, 17, 224, 161, 177, 26, 225, ..], "msi") => "MSI",
        _ => bail!("Unsupported or mismatched file signature"),
    })
}
fn zip_walk(
    path: &Path,
    inner: bool,
    budget: &mut u64,
    work: &Work,
    mut handle: impl FnMut(&str, &mut dyn Read, &mut u64) -> Result<()>,
) -> Result<()> {
    // Bound entry count before the parser allocates its index.
    let mut input = File::open(path)?;
    let tail = input.metadata()?.len().min(65557);
    input.seek(std::io::SeekFrom::End(-(tail as i64)))?;
    let mut end = Vec::new();
    input.read_to_end(&mut end)?;
    let i = end
        .windows(4)
        .rposition(|w| w == b"PK\x05\x06")
        .context("Missing ZIP directory")?;
    let e = end.get(i..i + 22).context("Truncated ZIP")?;
    ensure!(
        u16::from_le_bytes([e[10], e[11]]) as usize <= MAX_FILES
            && u32::from_le_bytes(e[12..16].try_into()?) <= 4 * 1024 * 1024,
        "ZIP directory too large"
    );
    input.rewind()?;
    let mut z = zip::ZipArchive::new(input)?;
    ensure!(z.len() <= MAX_FILES, "Too many entries");
    let mut res = false;
    for i in 0..z.len() {
        work.check()?;
        let mut f = z.by_index(i)?;
        let n = f.name().replace('\\', "/");
        safe(n.strip_suffix('/').unwrap_or(&n))?;
        ensure!(
            !f.is_symlink() && !f.encrypted(),
            "Links and encrypted files are unsupported"
        );
        if f.is_dir() {
            continue;
        }
        ensure!(
            f.size() <= *budget && f.size() <= f.compressed_size().saturating_mul(200) + 1048576,
            "Unreasonable expansion"
        );
        if inner {
            ensure!(
                ![
                    ".exe", ".dll", ".msi", ".bat", ".cmd", ".ps1", ".lnk", ".scr"
                ]
                .iter()
                .any(|x| n.to_lowercase().ends_with(x)),
                "Executable in WOTMOD"
            );
            res |= n.starts_with("res/");
            *budget -= work.copy(&mut f, std::io::sink(), *budget)?.1
        } else {
            handle(&n, &mut f, budget)?
        }
    }
    ensure!(!inner || res, "WOTMOD lacks res/ content");
    Ok(())
}
fn seven(path: &Path, op: &str) -> Command {
    let mut c = Command::new(r"C:\Program Files\7-Zip\7z.exe");
    c.creation_flags(0x08000000)
        .stdin(Stdio::null())
        .args([op, "-sccUTF-8", "-spd", "-mmt=1", "-p-"])
        .arg(path);
    c
}
fn seven_walk(
    p: &Path,
    budget: &mut u64,
    work: &Work,
    mut handle: impl FnMut(&str, &mut dyn Read, &mut u64) -> Result<()>,
) -> Result<()> {
    let mut child = seven(p, "l")
        .args(["-slt", "-ba"])
        .stdout(Stdio::piped())
        .spawn()
        .context("Install 64-bit 7-Zip in Program Files")?;
    let mut list = String::new();
    let read = child
        .stdout
        .take()
        .unwrap()
        .take(1024 * 1024)
        .read_to_string(&mut list);
    ensure!(
        child.wait()?.success() && read? < 1024 * 1024,
        "Invalid or oversized 7-Zip listing"
    );
    for (i, row) in list
        .replace('\r', "")
        .split("\n\n")
        .filter(|s| !s.trim().is_empty())
        .enumerate()
    {
        work.check()?;
        ensure!(i < 128, "7-Zip entry limit");
        let field = |k: &str| row.lines().find_map(|l| l.strip_prefix(k));
        let raw = field("Path = ").context("Bad archive entry")?;
        let name = raw.replace('\\', "/");
        safe(&name)?;
        ensure!(
            !row.contains("Link = ")
                && field("Encrypted = ") != Some("+")
                && !field("Attributes = ").unwrap_or("").contains(" lr"),
            "Unsafe entry"
        );
        if field("Folder = ") == Some("+") || field("Attributes = ").unwrap_or("").starts_with('D')
        {
            continue;
        }
        let size = field("Size = ").context("Missing size")?.parse::<u64>()?;
        ensure!(size <= *budget, "Archive too large");
        // Only use stdout. The tool never selects a filesystem destination.
        let mut ch = seven(p, "x")
            .args(["-so", "--", raw])
            .stdout(Stdio::piped())
            .spawn()?;
        let mut pipe = ch.stdout.take().unwrap().take(size + 1);
        let result = handle(&name, &mut pipe, budget).and_then(|_| {
            if !name.contains('/') && name.to_lowercase().ends_with(".txt") {
                *budget -= work.copy(&mut pipe, std::io::sink(), size)?.1;
            }
            ensure!(pipe.limit() == 1, "Entry size mismatch");
            Ok(())
        });
        drop(pipe);
        if result.is_err() {
            let _ = ch.kill();
        }
        let status = ch.wait()?;
        result?;
        ensure!(status.success(), "7-Zip extraction failed")
    }
    Ok(())
}
fn powershell(file: &Path, script: &str) -> Command {
    let mut c = Command::new(r"C:\Windows\System32\WindowsPowerShell\v1.0\powershell.exe");
    c.creation_flags(0x08000000).env("TD_FILE", file).args([
        "-NoProfile",
        "-NonInteractive",
        "-Command",
        script,
    ]);
    c
}
pub fn locked(p: &Path) -> Result<File> {
    game::plain(p)?;
    Ok(File::options().read(true).share_mode(1).open(p)?)
}
pub fn external(pre: &Preview, consent: bool) -> Result<()> {
    ensure!(
        consent
            && matches!(pre.signature.lines().next(), Some("Valid" | "NotSigned"))
            && matches!(pre.kind.as_str(), "EXE" | "MSI"),
        "Installer consent required"
    );
    let _guard = locked(&pre.input)?;
    ensure!(
        digest(&pre.input)? == pre.hash && !game::running(),
        "Installer changed or game active"
    );
    let status=powershell(&pre.input,"$ErrorActionPreference='Stop'; $p=Start-Process -FilePath $env:TD_FILE -WorkingDirectory $env:SystemRoot -Wait -PassThru; exit $p.ExitCode").status()?;
    ensure!(status.success(), "External installer returned {status}");
    Ok(())
}
pub fn inspect(input: PathBuf, game: Game, dir: TempDir, work: &Work) -> Result<Preview> {
    safe(
        input
            .file_name()
            .and_then(|n| n.to_str())
            .context("Invalid file name")?,
    )?;
    let mut source = locked(&input)?;
    let mut head = [0; 8];
    source.read_exact(&mut head)?;
    source.rewind()?;
    let ext = input
        .extension()
        .unwrap_or_default()
        .to_string_lossy()
        .to_lowercase();
    let kind = identify(&head, &ext)?;
    ensure!(
        source.metadata()?.len() <= LIMIT
            && fs2::available_space(dir.path())? > LIMIT + source.metadata()?.len(),
        "Package too large or insufficient space"
    );
    let hash = work.copy(&source, std::io::sink(), LIMIT)?.0;
    source.rewind()?;
    let mut files = vec![];
    let mut budget = LIMIT;
    let mut seen = std::collections::HashSet::new();
    let mut stage = |n: &str, r: &mut dyn Read, budget: &mut u64| -> Result<()> {
        if !n.contains('/') && n.to_lowercase().ends_with(".txt") {
            safe(n)?;
            return Ok(());
        }
        let path = target(n, &game.version)?;
        ensure!(seen.insert(path.to_lowercase()), "Duplicate destination");
        let mut temp = NamedTempFile::new_in(&dir)?;
        let (hash, size) = work.copy(r, &mut temp, *budget)?;
        *budget -= size;
        ensure!(size > 0, "Empty payload");
        if path.to_lowercase().ends_with(".wotmod") {
            zip_walk(temp.path(), true, budget, work, |_, _, _| Ok(()))?
        } else {
            let mut h = [0; 2];
            temp.rewind()?;
            ensure!(
                temp.read(&mut h)? != 2 || h != *b"MZ",
                "Executable substitution"
            )
        }
        if !dir.path().join(&hash).exists() {
            temp.persist_noclobber(dir.path().join(&hash))?;
        }
        files.push(Item { path, hash, size });
        Ok(())
    };
    let mut signature = String::new();
    match kind {
        "WOTMOD" => stage(
            input
                .file_name()
                .unwrap()
                .to_str()
                .context("Invalid filename")?,
            &mut source,
            &mut budget,
        )?,
        "ZIP" => zip_walk(&input, false, &mut budget, work, stage)?,
        "RAR" | "7Z" => seven_walk(&input, &mut budget, work, stage)?,
        _ => {
            signature=String::from_utf8_lossy(&powershell(&input,"$s=Get-AuthenticodeSignature -LiteralPath $env:TD_FILE; if ($s) { $s.Status; $s.SignerCertificate.Subject } else { Write-Output UnknownError }").output()?.stdout).trim().to_string();
            ensure!(!signature.is_empty(), "Cannot inspect Authenticode");
        }
    }
    ensure!(
        !files.is_empty() || !signature.is_empty(),
        "No installable files"
    );
    Ok(Preview {
        source: input.display().to_string(),
        input,
        hash,
        kind: kind.into(),
        files,
        signature,
        game,
        dir,
        conflicts: vec![],
    })
}
#[test]
fn signatures_and_paths() {
    for (b, ext) in [
        (b"MZ".as_slice(), "exe"),
        (&[208, 207, 17, 224, 161, 177, 26, 225], "msi"),
        (b"Rar!\x1a\x07\x01", "rar"),
        (b"7z\xbc\xaf\x27\x1c", "7z"),
    ] {
        assert!(identify(b, ext).is_ok());
        assert!(identify(b, "zip").is_err())
    }
    for n in [
        "../bad",
        "C:/a",
        "/root",
        "mods/1/../../a",
        "a:b",
        "CON.txt",
        "abc. ",
        "a\\b",
        "aux",
        "x//a",
    ] {
        assert!(safe(n).is_err(), "{n}")
    }
    assert!(target("mods/1/a.wotmod", "2").is_err())
}
