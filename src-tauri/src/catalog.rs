use anyhow::{Result, ensure};
use rusqlite::{Connection, params};
use serde::{Deserialize, Serialize};
use std::path::Path;

#[derive(Clone, Debug, Serialize, Deserialize, Default)]
pub struct Entry {
    pub id: u32,
    pub title: String,
    pub author: String,
    pub category: String,
    pub version: String,
    pub favorite: bool,
    pub notes: String,
}
#[derive(Deserialize, Default)]
pub struct Filter {
    pub query: String,
    pub category: String,
    pub version: String,
    pub favorite: bool,
    pub alpha: bool,
    pub page: u32,
}
pub fn open(dir: &Path) -> Result<Connection> {
    let c = Connection::open(dir.join("library.db"))?;
    c.execute_batch("CREATE TABLE IF NOT EXISTS mods (id INTEGER PRIMARY KEY,title TEXT,author TEXT,category TEXT,version TEXT,favorite INTEGER,notes TEXT,search TEXT,updated INTEGER);
 CREATE INDEX IF NOT EXISTS recent ON mods(updated DESC,id);
 CREATE INDEX IF NOT EXISTS alphabetical ON mods(title COLLATE NOCASE,id);
 CREATE INDEX IF NOT EXISTS category ON mods(category,version);")?;
    Ok(c)
}
pub fn save(c: &Connection, e: &Entry) -> Result<()> {
    ensure!(
        e.id > 0
            && !e.title.trim().is_empty()
            && e.title.len() <= 256
            && e.author.len() <= 256
            && e.notes.len() <= 8192
            && e.category.len() <= 100
            && e.version.len() <= 64,
        "Invalid bookmark"
    );
    c.execute(
        "INSERT OR REPLACE INTO mods VALUES(?,?,?,?,?,?,?,?,unixepoch())",
        params![
            e.id,
            e.title,
            e.author,
            e.category,
            e.version,
            e.favorite,
            e.notes,
            format!("{} {}", e.title, e.author).to_lowercase()
        ],
    )?;
    Ok(())
}
pub fn page(c: &Connection, f: Filter) -> Result<Vec<Entry>> {
    let order = if f.alpha {
        "title COLLATE NOCASE"
    } else {
        "updated DESC"
    };
    let mut sql = format!(
        "SELECT * FROM mods WHERE (?1='' OR instr(search,?1)>0) AND (?2='' OR category=?2) AND (?3='' OR version=?3) AND (?4=0 OR favorite=1) ORDER BY {order},id LIMIT 25 OFFSET ?5"
    );
    if !f.category.is_empty() {
        sql = sql.replace("(?2='' OR category=?2)", "category=?2")
    }
    let mut stmt = c.prepare(&sql)?;
    Ok(stmt
        .query_map(
            params![
                f.query.to_lowercase(),
                f.category,
                f.version,
                f.favorite,
                u64::from(f.page) * 24
            ],
            |r| {
                Ok(Entry {
                    id: r.get(0)?,
                    title: r.get(1)?,
                    author: r.get(2)?,
                    category: r.get(3)?,
                    version: r.get(4)?,
                    favorite: r.get(5)?,
                    notes: r.get(6)?,
                })
            },
        )?
        .collect::<rusqlite::Result<_>>()?)
}
#[test]
fn persisted_pages_and_invalid_metadata() {
    let d = tempfile::tempdir().unwrap();
    let mut c = open(d.path()).unwrap();
    assert!(save(&c, &Entry::default()).is_err());
    let tx = c.transaction().unwrap();
    for id in 1..=50000 {
        save(
            &tx,
            &Entry {
                id,
                title: format!("Żuraw {id:05}"),
                favorite: id == 9,
                ..Default::default()
            },
        )
        .unwrap()
    }
    tx.commit().unwrap();
    drop(c);
    let c = open(d.path()).unwrap();
    let t = std::time::Instant::now();
    assert_eq!(
        page(
            &c,
            Filter {
                alpha: true,
                page: 1,
                ..Default::default()
            }
        )
        .unwrap()[0]
            .id,
        25
    );
    assert_eq!(
        page(
            &c,
            Filter {
                query: "ŻURAW 49999".into(),
                ..Default::default()
            }
        )
        .unwrap()
        .len(),
        1
    );
    assert_eq!(
        page(
            &c,
            Filter {
                favorite: true,
                ..Default::default()
            }
        )
        .unwrap()[0]
            .id,
        9
    );
    println!("50k three queries {:?}", t.elapsed());
}
