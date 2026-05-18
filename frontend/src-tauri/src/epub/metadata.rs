use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct BookMetadata {
    pub title: String,
    pub authors: Vec<String>,
    pub cover_url: Option<String>,
    pub description: Option<String>,
    pub language: String,
    pub publisher: Option<String>,
    pub chapter_count: u32,
    pub chapters: Vec<ChapterInfo>,
    pub format: String,
    pub file_path: String,
    pub file_hash: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ChapterInfo {
    pub index: u32,
    pub title: String,
    pub href: Option<String>,
    /// "toc" = from NCX/NAV table of contents, "spine" = fallback spine entry
    pub source: String,
    /// Spine index of the next TOC chapter; illustration pages between
    /// `index` and `next_toc_index` are merged inline into this chapter.
    pub next_toc_index: Option<u32>,
}
