use rusqlite::{Connection, Result as SqlResult};
use serde::{Deserialize, Serialize};
use std::path::PathBuf;

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct LocalBook {
    pub id: i64,
    pub title: String,
    pub authors: Vec<String>,
    pub cover_data_url: Option<String>,
    pub format: String,
    pub file_path: String,
    pub file_hash: String,
    pub chapter_count: i32,
    pub last_opened_at: Option<String>,
    pub added_at: String,
    pub progress_percent: f64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ReadingProgress {
    pub book_id: i64,
    pub chapter_index: i32,
    pub chapter_title: String,
    pub cfi: String,
    pub percentage: f64,
    pub updated_at: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Bookmark {
    pub id: i64,
    pub book_id: i64,
    pub chapter_index: i32,
    pub cfi: String,
    pub label: String,
    pub created_at: String,
}

pub struct Database {
    pub conn: Connection,
}

impl Database {
    pub fn new() -> SqlResult<Self> {
        let db_path = Self::db_path();
        if let Some(parent) = db_path.parent() {
            std::fs::create_dir_all(parent).ok();
        }
        let conn = Connection::open(&db_path)?;
        let db = Database { conn };
        db.migrate()?;
        Ok(db)
    }

    fn db_path() -> PathBuf {
        let mut path = dirs_next().unwrap_or_else(|| PathBuf::from("."));
        path.push("light-novel-reader");
        path.push("data.db");
        path
    }

    fn migrate(&self) -> SqlResult<()> {
        self.conn.execute_batch(
            "CREATE TABLE IF NOT EXISTS local_books (
                id INTEGER PRIMARY KEY AUTOINCREMENT,
                title TEXT NOT NULL,
                authors TEXT NOT NULL DEFAULT '[]',
                cover_data_url TEXT,
                format TEXT NOT NULL,
                file_path TEXT NOT NULL UNIQUE,
                file_hash TEXT NOT NULL,
                chapter_count INTEGER NOT NULL DEFAULT 0,
                last_opened_at TEXT,
                added_at TEXT NOT NULL,
                progress_percent REAL NOT NULL DEFAULT 0
            );

            CREATE TABLE IF NOT EXISTS reading_progress (
                id INTEGER PRIMARY KEY AUTOINCREMENT,
                book_id INTEGER NOT NULL UNIQUE,
                chapter_index INTEGER NOT NULL DEFAULT 0,
                chapter_title TEXT NOT NULL DEFAULT '',
                cfi TEXT NOT NULL DEFAULT '',
                percentage REAL NOT NULL DEFAULT 0,
                updated_at TEXT NOT NULL,
                FOREIGN KEY (book_id) REFERENCES local_books(id) ON DELETE CASCADE
            );

            CREATE TABLE IF NOT EXISTS bookmarks (
                id INTEGER PRIMARY KEY AUTOINCREMENT,
                book_id INTEGER NOT NULL,
                chapter_index INTEGER NOT NULL,
                cfi TEXT NOT NULL DEFAULT '',
                label TEXT NOT NULL,
                created_at TEXT NOT NULL,
                FOREIGN KEY (book_id) REFERENCES local_books(id) ON DELETE CASCADE
            );

            CREATE TABLE IF NOT EXISTS settings (
                key TEXT PRIMARY KEY,
                value TEXT NOT NULL
            );

            CREATE TABLE IF NOT EXISTS sync_queue (
                id INTEGER PRIMARY KEY AUTOINCREMENT,
                entity_type TEXT NOT NULL,
                entity_id INTEGER NOT NULL,
                operation TEXT NOT NULL,
                payload TEXT NOT NULL,
                created_at TEXT NOT NULL
            );",
        )?;
        Ok(())
    }

    // --- Book CRUD ---
    pub fn insert_book(&self, book: &LocalBook) -> SqlResult<i64> {
        let authors_json = serde_json::to_string(&book.authors).unwrap_or_default();
        self.conn.execute(
            "INSERT INTO local_books (title, authors, cover_data_url, format, file_path, file_hash, chapter_count, last_opened_at, added_at, progress_percent)
             VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?10)",
            rusqlite::params![
                book.title,
                authors_json,
                book.cover_data_url,
                book.format,
                book.file_path,
                book.file_hash,
                book.chapter_count,
                book.last_opened_at,
                book.added_at,
                book.progress_percent,
            ],
        )?;
        Ok(self.conn.last_insert_rowid())
    }

    pub fn get_book_by_path(&self, file_path: &str) -> SqlResult<Option<LocalBook>> {
        let mut stmt = self.conn.prepare(
            "SELECT id, title, authors, cover_data_url, format, file_path, file_hash, chapter_count, last_opened_at, added_at, progress_percent
             FROM local_books WHERE file_path = ?1",
        )?;
        let mut rows = stmt.query_map(rusqlite::params![file_path], Self::row_to_book)?;
        match rows.next() {
            Some(row) => Ok(Some(row?)),
            None => Ok(None),
        }
    }

    pub fn get_all_books(&self) -> SqlResult<Vec<LocalBook>> {
        let mut stmt = self.conn.prepare(
            "SELECT id, title, authors, cover_data_url, format, file_path, file_hash, chapter_count, last_opened_at, added_at, progress_percent
             FROM local_books ORDER BY last_opened_at DESC",
        )?;
        let rows = stmt.query_map([], Self::row_to_book)?;
        let mut books = Vec::new();
        for row in rows {
            books.push(row?);
        }
        Ok(books)
    }

    pub fn delete_book(&self, id: i64) -> SqlResult<()> {
        self.conn
            .execute("DELETE FROM local_books WHERE id = ?1", rusqlite::params![id])?;
        self.conn
            .execute("DELETE FROM reading_progress WHERE book_id = ?1", rusqlite::params![id])?;
        self.conn
            .execute("DELETE FROM bookmarks WHERE book_id = ?1", rusqlite::params![id])?;
        Ok(())
    }

    pub fn update_book_title(&self, id: i64, title: &str) -> SqlResult<()> {
        self.conn.execute(
            "UPDATE local_books SET title = ?1 WHERE id = ?2",
            rusqlite::params![title, id],
        )?;
        Ok(())
    }

    pub fn update_book_progress(&self, id: i64, percent: f64) -> SqlResult<()> {
        self.conn.execute(
            "UPDATE local_books SET progress_percent = ?1, last_opened_at = datetime('now') WHERE id = ?2",
            rusqlite::params![percent, id],
        )?;
        Ok(())
    }

    // --- Reading Progress ---
    pub fn save_progress(&self, progress: &ReadingProgress) -> SqlResult<()> {
        self.conn.execute(
            "INSERT INTO reading_progress (book_id, chapter_index, chapter_title, cfi, percentage, updated_at)
             VALUES (?1, ?2, ?3, ?4, ?5, ?6)
             ON CONFLICT(book_id) DO UPDATE SET
             chapter_index=excluded.chapter_index, chapter_title=excluded.chapter_title,
             cfi=excluded.cfi, percentage=excluded.percentage, updated_at=excluded.updated_at",
            rusqlite::params![
                progress.book_id,
                progress.chapter_index,
                progress.chapter_title,
                progress.cfi,
                progress.percentage,
                progress.updated_at,
            ],
        )?;
        Ok(())
    }

    pub fn get_progress(&self, book_id: i64) -> SqlResult<Option<ReadingProgress>> {
        let mut stmt = self.conn.prepare(
            "SELECT book_id, chapter_index, chapter_title, cfi, percentage, updated_at
             FROM reading_progress WHERE book_id = ?1",
        )?;
        let mut rows = stmt.query_map(rusqlite::params![book_id], |row| {
            Ok(ReadingProgress {
                book_id: row.get(0)?,
                chapter_index: row.get(1)?,
                chapter_title: row.get(2)?,
                cfi: row.get(3)?,
                percentage: row.get(4)?,
                updated_at: row.get(5)?,
            })
        })?;
        match rows.next() {
            Some(row) => Ok(Some(row?)),
            None => Ok(None),
        }
    }

    // --- Bookmarks ---
    pub fn add_bookmark(&self, bookmark: &Bookmark) -> SqlResult<i64> {
        self.conn.execute(
            "INSERT INTO bookmarks (book_id, chapter_index, cfi, label, created_at)
             VALUES (?1, ?2, ?3, ?4, ?5)",
            rusqlite::params![
                bookmark.book_id,
                bookmark.chapter_index,
                bookmark.cfi,
                bookmark.label,
                bookmark.created_at,
            ],
        )?;
        Ok(self.conn.last_insert_rowid())
    }

    pub fn remove_bookmark(&self, id: i64) -> SqlResult<()> {
        self.conn
            .execute("DELETE FROM bookmarks WHERE id = ?1", rusqlite::params![id])?;
        Ok(())
    }

    pub fn get_bookmarks(&self, book_id: i64) -> SqlResult<Vec<Bookmark>> {
        let mut stmt = self.conn.prepare(
            "SELECT id, book_id, chapter_index, cfi, label, created_at
             FROM bookmarks WHERE book_id = ?1 ORDER BY created_at DESC",
        )?;
        let rows = stmt.query_map(rusqlite::params![book_id], |row| {
            Ok(Bookmark {
                id: row.get(0)?,
                book_id: row.get(1)?,
                chapter_index: row.get(2)?,
                cfi: row.get(3)?,
                label: row.get(4)?,
                created_at: row.get(5)?,
            })
        })?;
        let mut bookmarks = Vec::new();
        for row in rows {
            bookmarks.push(row?);
        }
        Ok(bookmarks)
    }

    fn row_to_book(row: &rusqlite::Row) -> SqlResult<LocalBook> {
        let authors_str: String = row.get(2)?;
        let authors: Vec<String> =
            serde_json::from_str(&authors_str).unwrap_or_else(|_| vec!["Unknown".to_string()]);
        Ok(LocalBook {
            id: row.get(0)?,
            title: row.get(1)?,
            authors,
            cover_data_url: row.get(3)?,
            format: row.get(4)?,
            file_path: row.get(5)?,
            file_hash: row.get(6)?,
            chapter_count: row.get(7)?,
            last_opened_at: row.get(8)?,
            added_at: row.get(9)?,
            progress_percent: row.get(10)?,
        })
    }
}

fn dirs_next() -> Option<PathBuf> {
    #[cfg(target_os = "windows")]
    {
        std::env::var("APPDATA")
            .ok()
            .map(PathBuf::from)
    }
    #[cfg(target_os = "macos")]
    {
        std::env::var("HOME")
            .ok()
            .map(|h| PathBuf::from(h).join("Library").join("Application Support"))
    }
    #[cfg(target_os = "linux")]
    {
        std::env::var("XDG_DATA_HOME")
            .ok()
            .map(PathBuf::from)
            .or_else(|| {
                std::env::var("HOME")
                    .ok()
                    .map(|h| PathBuf::from(h).join(".local").join("share"))
            })
    }
}
