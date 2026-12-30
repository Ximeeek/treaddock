use crate::{
    game::{self},
    package::{self, Item, LIMIT, Preview, Work},
};
use anyhow::{Context, Result, ensure};
use serde::{Deserialize, Serialize};
use std::{
    fs,
    io::Write,
    path::{Path, PathBuf},
    time::{SystemTime, UNIX_EPOCH},
};
use tempfile::NamedTempFile;

#[derive(Clone, Serialize, Deserialize, PartialEq, Debug)]
pub struct Record {
    pub id: u32,
    pub title: String,
    pub root: PathBuf,
    pub version: String,
    pub hash: String,
    pub files: Vec<Item>,
}
#[derive(Clone, Serialize, Deserialize)]
pub struct Change {
    pub old: Option<Record>,
    pub new: Option<Record>,
}
#[derive(Default, Serialize, Deserialize)]
pub struct Inventory {
    pub installed: Vec<Record>,
    pub undo: Option<Change>,
    pub pending: Option<Change>,
}
pub fn read(dir: &Path) -> Result<Inventory> {
    let f = dir.join("inventory.json");
    if !f.try_exists()? {
        return Ok(Inventory::default());
    }
    Ok(serde_json::from_slice(&fs::read(f)?)?)
}
pub fn atomic(dir: &Path, name: &str, data: &impl Serialize) -> Result<()> {
    let mut temp = NamedTempFile::new_in(dir)?;
    temp.write_all(&serde_json::to_vec(data)?)?;
    temp.as_file().sync_all()?;
    temp.persist(dir.join(name))?;
    Ok(())
}
impl Change {
    fn invert(&self) -> Self {
        Self {
            old: self.new.clone(),
            new: self.old.clone(),
        }
    }
    fn files(r: &Option<Record>) -> &[Item] {
        r.as_ref().map_or(&[], |r| r.files.as_slice())
    }
    fn root(&self) -> Result<&Path> {
        Ok(&self
            .old
            .as_ref()
            .or(self.new.as_ref())
            .context("Empty change")?
            .root)
    }
    fn check(&self) -> Result<()> {
        let root = self.root()?;
        if let Some(new) = &self.new {
            ensure!(
                new.root == root && game::read(root)?.version == new.version,
                "Game version changed"
            )
        }
        for r in [&self.old, &self.new].into_iter().flatten() {
            for f in &r.files {
                ensure!(
                    package::target(&f.path, &r.version)? == f.path
                        && f.hash.len() == 64
                        && f.hash.bytes().all(|c| c.is_ascii_hexdigit()),
                    "Invalid inventory"
                );
                game::plain(&root.join(&f.path))?
            }
        }
        Ok(())
    }
    pub fn conflicts(&self) -> Result<Vec<String>> {
        self.check()?;
        let root = self.root()?;
        let mut result = vec![];
        for item in Self::files(&self.old) {
            let p = root.join(&item.path);
            if !p.is_file() || package::digest(&p)? != item.hash {
                result.push(item.path.clone())
            }
        }
        for item in Self::files(&self.new) {
            let p = root.join(&item.path);
            if p.try_exists()? && !Self::files(&self.old).iter().any(|o| o.path == item.path) {
                result.push(item.path.clone())
            }
        }
        Ok(result)
    }
    // Idempotent replay also handles a crash between individual file writes.
    fn replay(&self, dir: &Path, work: &Work) -> Result<()> {
        self.check()?;
        let root = self.root()?;
        ensure!(!game::running(), "Close World of Tanks first");
        for item in Self::files(&self.old) {
            work.check()?;
            let p = root.join(&item.path);
            game::plain(&p)?;
            if !p.try_exists()? {
                continue;
            }
            let hash = package::digest(&p)?;
            if Self::files(&self.new)
                .iter()
                .any(|n| n.path == item.path && n.hash == hash)
            {
                continue;
            }
            ensure!(hash == item.hash, "File changed: {}", item.path);
            fs::remove_file(p)?;
        }
        for item in Self::files(&self.new) {
            work.check()?;
            let p = root.join(&item.path);
            game::plain(&p)?;
            if p.try_exists()? {
                ensure!(package::digest(&p)? == item.hash, "Occupied destination");
                continue;
            }
            let parent = p.parent().unwrap();
            fs::create_dir_all(parent)?;
            game::plain(parent)?;
            let mut tmp = NamedTempFile::new_in(parent)?;
            let blob = dir.join("objects").join(&item.hash);
            ensure!(
                work.copy(package::locked(&blob)?, &mut tmp, LIMIT)?.0 == item.hash,
                "Damaged rollback data"
            );
            tmp.as_file().sync_all()?;
            game::plain(&p)?;
            tmp.persist_noclobber(&p)?;
            ensure!(package::digest(&p)? == item.hash, "Verification failed");
        }
        Ok(())
    }
}
impl Inventory {
    pub fn plan(&self, pre: &Preview, id: u32, title: String) -> Change {
        let g = &pre.game;
        Change {
            old: self
                .installed
                .iter()
                .find(|r| r.id == id && r.root == g.root && r.version == g.version)
                .cloned(),
            new: Some(Record {
                id,
                title,
                root: g.root.clone(),
                version: g.version.clone(),
                hash: pre.hash.clone(),
                files: pre.files.clone(),
            }),
        }
    }
    pub fn commit(
        &mut self,
        dir: &Path,
        change: Change,
        pre: Option<&Preview>,
        work: &Work,
    ) -> Result<()> {
        ensure!(
            self.pending.is_none(),
            "Recover interrupted operation first"
        );
        ensure!(
            change.conflicts()?.is_empty(),
            "Conflict: files exist, changed or missing"
        );
        let root = change.root()?;
        ensure!(
            fs2::available_space(root)?
                > Change::files(&change.new)
                    .iter()
                    .map(|f| f.size)
                    .sum::<u64>()
                    + 16 * 1024 * 1024,
            "Insufficient game disk space"
        );
        let objects = dir.join("objects");
        game::plain(&objects)?;
        fs::create_dir_all(&objects)?;
        if let Some(p) = pre {
            ensure!(game::read(root)? == p.game, "Game build changed");
            for f in &p.files {
                work.check()?;
                let dest = objects.join(&f.hash);
                game::plain(&dest)?;
                if !dest.try_exists()? {
                    fs::rename(p.dir.path().join(&f.hash), &dest)?
                }
            }
        }
        for file in Change::files(&change.old)
            .iter()
            .chain(Change::files(&change.new))
        {
            work.check()?;
            let p = objects.join(&file.hash);
            game::plain(&p)?;
            ensure!(package::digest(&p)? == file.hash, "Cache damaged")
        }
        ensure!(!game::running(), "Close World of Tanks first");
        self.pending = Some(change.clone());
        atomic(dir, "inventory.json", self)?;
        if let Err(e) = change.replay(dir, work) {
            self.recover(dir)
                .context("Recovery required; close the game and retry")?;
            return Err(e);
        }
        self.installed.retain(|r| Some(r) != change.old.as_ref());
        if let Some(n) = &change.new {
            self.installed.push(n.clone())
        }
        self.pending = None;
        self.undo = Some(change.invert());
        atomic(dir, "inventory.json", self)
    }
    pub fn recover(&mut self, dir: &Path) -> Result<()> {
        if let Some(p) = &self.pending {
            p.invert().replay(
                dir,
                &Work {
                    cancel: &std::sync::atomic::AtomicBool::new(false),
                    progress: &|_| {},
                },
            )?;
            self.pending = None;
            atomic(dir, "inventory.json", self)?;
        }
        Ok(())
    }
    pub fn cache(&self, dir: &Path, days: Option<u32>) -> Result<u64> {
        let folder = dir.join("objects");
        game::plain(&folder)?;
        if !folder.exists() {
            return Ok(0);
        }
        let keep: std::collections::HashSet<_> = self
            .installed
            .iter()
            .chain(
                self.undo
                    .iter()
                    .chain(self.pending.iter())
                    .flat_map(|x| x.old.iter().chain(x.new.iter())),
            )
            .flat_map(|r| r.files.iter().map(|f| f.hash.as_str()))
            .collect();
        let mut size = 0;
        for entry in fs::read_dir(folder)? {
            let e = entry?;
            let n = e.file_name().to_string_lossy().to_string();
            let m = e.metadata()?;
            if !m.is_file() || n.len() != 64 || !n.bytes().all(|c| c.is_ascii_hexdigit()) {
                continue;
            }
            if days.is_some_and(|d| {
                SystemTime::now()
                    .duration_since(m.modified().unwrap_or(UNIX_EPOCH))
                    .unwrap_or_default()
                    .as_secs()
                    >= u64::from(d) * 86400
            }) && !keep.contains(n.as_str())
            {
                game::plain(&e.path())?;
                fs::remove_file(e.path())?
            } else {
                size += m.len()
            }
        }
        Ok(size)
    }
}
