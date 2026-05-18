use super::metadata::{BookMetadata, ChapterInfo};
use base64::Engine;
use rbook::ebook::manifest::Manifest;
use rbook::ebook::metadata::Metadata;
use rbook::ebook::resource::ResourceKey;
use rbook::ebook::spine::Spine;
use rbook::ebook::toc::{Toc, TocChildren, TocEntry};
use rbook::prelude::{ManifestEntry, MetaEntry, SpineEntry};
use rbook::Ebook;
use regex::Regex;
use sha2::{Digest, Sha256};
use std::fs;
use std::io::Read;
use std::path::Path;

pub fn parse_book(file_path: &str) -> Result<BookMetadata, String> {
    let path = Path::new(file_path);
    let ext = path
        .extension()
        .and_then(|e| e.to_str())
        .unwrap_or("")
        .to_lowercase();

    match ext.as_str() {
        "epub" => parse_epub(file_path),
        "txt" => parse_txt(file_path),
        _ => Err(format!("Unsupported format: {}", ext)),
    }
}

fn compute_file_hash(file_path: &str) -> Result<String, String> {
    let mut file = fs::File::open(file_path).map_err(|e| format!("Cannot open file: {}", e))?;
    let mut hasher = Sha256::new();
    let mut buffer = [0u8; 8192];
    loop {
        let n = file
            .read(&mut buffer)
            .map_err(|e| format!("Read error: {}", e))?;
        if n == 0 {
            break;
        }
        hasher.update(&buffer[..n]);
    }
    Ok(format!("{:x}", hasher.finalize()))
}

fn parse_epub(file_path: &str) -> Result<BookMetadata, String> {
    let file_hash = compute_file_hash(file_path)?;

    let epub = rbook::Epub::open(file_path).map_err(|e| format!("EPUB open error: {}", e))?;

    let meta = epub.metadata();
    let title = meta
        .title()
        .map(|t| t.value().to_string())
        .unwrap_or_else(|| "Unknown Title".to_string());

    let authors: Vec<String> = meta.creators().map(|c| c.value().to_string()).collect();

    let description = meta
        .description()
        .map(|d| d.value().to_string());

    let language = meta
        .language()
        .map(|l| l.value().to_string())
        .unwrap_or_else(|| "ja".to_string());

    let publisher = meta
        .publishers()
        .next()
        .map(|p| p.value().to_string());

    // Extract cover image as base64
    let cover_url = epub.manifest().cover_image().and_then(|entry| {
        let resource = entry.resource();
        let subtype = entry.resource_kind().subtype().to_string();
        let mime = match subtype.as_str() {
            "png" => "image/png",
            "gif" => "image/gif",
            "webp" => "image/webp",
            "svg" | "svg+xml" => "image/svg+xml",
            _ => "image/jpeg",
        };
        epub.read_resource_bytes(resource)
            .ok()
            .map(|data| {
                let b64 = base64::engine::general_purpose::STANDARD.encode(&data);
                format!("data:{};base64,{}", mime, b64)
            })
    });

    // Build chapters from the EPUB's NCX/NAV table of contents
    let spine = epub.spine();

    // Build a map: resource key → spine index for matching TOC entries to spine
    // Store both full path and filename as keys for flexible matching
    let mut key_to_index: std::collections::HashMap<String, u32> = std::collections::HashMap::new();
    for (i, entry) in spine.entries().enumerate() {
        if let Some(resource) = entry.resource() {
            match resource.key() {
                ResourceKey::Value(s) => {
                    let key_str = s.to_string();
                    let file = filename_from_path(&key_str).to_string();
                    key_to_index.insert(key_str, i as u32);
                    key_to_index.insert(file, i as u32);
                }
                _ => {}
            }
        }
    }

    // Try to use the EPUB's built-in TOC (NCX/NAV)
    let toc = epub.toc();
    let mut chapters: Vec<ChapterInfo> = Vec::new();

    if let Some(root) = toc.contents() {
        // Collect TOC entries (depth-first, using flatten for all descendants)
        let mut toc_entries: Vec<(usize, String, Option<u32>)> = Vec::new();
        for child in root.children().flatten() {
            let label = child.label().to_string();
            let order = child.order();
            let spine_idx = child.resource().and_then(|r| match r.key() {
                ResourceKey::Value(s) => {
                    let s_str = s.to_string();
                    let s_file = filename_from_path(&s_str);
                    key_to_index
                        .get(&s_str)
                        .or_else(|| key_to_index.get(s_file))
                        .copied()
                }
                _ => None,
            });
            toc_entries.push((order, label, spine_idx));
        }
        toc_entries.sort_by_key(|(order, _, _)| *order);

        // Build chapters sorted by spine index so we can compute next_toc_index
        let mut spine_sorted: Vec<(u32, String)> = toc_entries
            .iter()
            .enumerate()
            .map(|(i, (_, title, spine_idx))| {
                (spine_idx.unwrap_or(i as u32), title.clone())
            })
            .collect();
        spine_sorted.sort_by_key(|(idx, _)| *idx);

        for (i, (idx, title)) in spine_sorted.iter().enumerate() {
            let next_toc = spine_sorted.get(i + 1).map(|(next_idx, _)| *next_idx);
            chapters.push(ChapterInfo {
                index: *idx,
                title: title.clone(),
                href: None,
                source: "toc".to_string(),
                next_toc_index: next_toc,
            });
        }
    }

    // Dump all image resources for debugging
    let _ = dump_epub_images_internal(&epub, file_path);

    let chapter_count = chapters.len() as u32;

    Ok(BookMetadata {
        title,
        authors,
        cover_url,
        description,
        language,
        publisher,
        chapter_count,
        chapters,
        format: "EPUB".to_string(),
        file_path: file_path.to_string(),
        file_hash,
    })
}

/// Internal version that takes an already-opened Epub reference (avoids double-open)
fn dump_epub_images_internal(epub: &rbook::Epub, file_path: &str) -> Result<String, String> {
    let manifest = epub.manifest();

    let mut lines: Vec<String> = Vec::new();
    let mut image_count = 0;
    let mut total_bytes: u64 = 0;

    lines.push(format!("=== EPUB Image Manifest Dump ==="));
    lines.push(format!("File: {}", file_path));
    lines.push(format!("Total manifest entries: {}", manifest.len()));
    lines.push(String::new());

    for entry in manifest.entries() {
        let kind = entry.resource_kind();
        let subtype = kind.subtype().to_string();
        let is_image = matches!(
            subtype.as_str(),
            "png" | "jpg" | "jpeg" | "gif" | "webp" | "svg" | "svg+xml" | "bmp"
        );
        if !is_image {
            continue;
        }
        image_count += 1;

        let id = entry.key().map(|k| k.to_string()).unwrap_or_default();
        let href = entry.href().as_str().to_string();
        let resource = entry.resource();
        let res_key = match resource.key() {
            ResourceKey::Value(s) => s.to_string(),
            ResourceKey::Position(p) => format!("Position({})", p),
        };
        let mime = subtype_to_mime(&subtype);
        let size = epub.read_resource_bytes(resource).map(|b| b.len()).unwrap_or(0);
        total_bytes += size as u64;

        let info = format!(
            "  [#{}] id=\"{}\"  href=\"{}\"  resource_key=\"{}\"  mime=\"{}\"  size={} bytes",
            image_count, id, href, res_key, mime, size
        );
        lines.push(info);
    }

    lines.push(String::new());
    lines.push(format!(
        "Total image resources: {} ({:.1} KB)",
        image_count,
        total_bytes as f64 / 1024.0
    ));

    let output = lines.join("\n");
    eprintln!("{}", output);

    Ok(output)
}

fn extract_title(html: &str) -> Option<String> {
    // Try <title> first
    let title_re = Regex::new(r"<title[^>]*>([^<]*)</title>").unwrap();
    if let Some(caps) = title_re.captures(html) {
        let t = caps.get(1).unwrap().as_str().trim().to_string();
        if !t.is_empty() {
            return Some(t);
        }
    }
    // Try <h1>
    let h1_re = Regex::new(r"<h1[^>]*>([^<]*)</h1>").unwrap();
    if let Some(caps) = h1_re.captures(html) {
        let t = caps.get(1).unwrap().as_str().trim().to_string();
        if !t.is_empty() {
            return Some(t);
        }
    }
    None
}

fn parse_txt(file_path: &str) -> Result<BookMetadata, String> {
    let file_hash = compute_file_hash(file_path)?;
    let content = fs::read_to_string(file_path).map_err(|e| format!("Read error: {}", e))?;

    let path = Path::new(file_path);
    let filename = path
        .file_stem()
        .and_then(|s| s.to_str())
        .unwrap_or("Unknown");

    let chapter_re = Regex::new(
        r"(?m)^\s*(第[0-9零一二三四五六七八九十百千万]+[章节話回]|第\s*[0-9]+\s*[章节話回]|Chapter\s+\d+|CH\.\s*\d+)",
    )
    .unwrap();

    let mut chapters: Vec<ChapterInfo> = Vec::new();
    let mut chapter_starts: Vec<(usize, String)> = Vec::new();

    for cap in chapter_re.captures_iter(&content) {
        if let Some(m) = cap.get(0) {
            chapter_starts.push((m.start(), m.as_str().to_string()));
        }
    }

    if chapter_starts.is_empty() {
        chapters.push(ChapterInfo {
            index: 0,
            title: "正文".to_string(),
            href: None,
            source: "toc".to_string(),
            next_toc_index: None,
        });
    } else {
        if chapter_starts[0].0 > 0 {
            let intro_text = content[..chapter_starts[0].0].trim();
            if !intro_text.is_empty() && intro_text.len() > 50 {
                chapters.push(ChapterInfo {
                    index: 0,
                    title: "序章".to_string(),
                    href: None,
                    source: "toc".to_string(),
                    next_toc_index: None,
                });
            }
        }

        let offset = chapters.len() as u32;
        for (i, (_pos, title)) in chapter_starts.iter().enumerate() {
            chapters.push(ChapterInfo {
                index: i as u32 + offset,
                title: title.clone(),
                href: None,
                source: "toc".to_string(),
                next_toc_index: None,
            });
        }
    }

    let chapter_count = chapters.len() as u32;

    Ok(BookMetadata {
        title: filename.to_string(),
        authors: vec!["Unknown".to_string()],
        cover_url: None,
        description: None,
        language: if content.contains("日") || content.contains("です") || content.contains("ます") {
            "ja".to_string()
        } else {
            "zh".to_string()
        },
        publisher: None,
        chapter_count,
        chapters,
        format: "TXT".to_string(),
        file_path: file_path.to_string(),
        file_hash,
    })
}

/// Extract a single chapter's XHTML content from an EPUB, with images/CSS inlined
pub fn extract_epub_chapter(
    file_path: &str,
    chapter_index: u32,
    end_spine_index: Option<u32>,
) -> Result<String, String> {
    let epub = rbook::Epub::open(file_path).map_err(|e| format!("EPUB open error: {}", e))?;
    let spine = epub.spine();
    let total = spine.len();

    let entry = spine
        .by_order(chapter_index as usize)
        .ok_or_else(|| format!("Chapter {} not found (total: {})", chapter_index, total))?;

    let resource = entry
        .manifest_entry()
        .map(|me| me.resource())
        .or_else(|| entry.resource())
        .ok_or("Chapter has no resource")?;

    // Base path for resolving relative URLs in this chapter
    let key_str = match resource.key() {
        ResourceKey::Value(s) => s.to_string(),
        _ => String::new(),
    };
    let base_path = match key_str.rfind('/') {
        Some(pos) => key_str[..=pos].to_string(),
        None => String::new(),
    };

    let content = epub
        .read_resource_str(resource)
        .map_err(|e| format!("Chapter read error: {}", e))?;

    debug_scan_image_refs(&content, chapter_index);

    let mut merged = clean_xhtml_with_resources(&content, &base_path, &epub);

    // Merge illustration pages between this chapter and the next TOC chapter
    if let Some(end_idx) = end_spine_index {
        let start = chapter_index + 1;
        let end = end_idx.min(total as u32);
        if start < end {
            let mut illu_count = 0;
            for i in start..end {
                if let Some(illu_entry) = spine.by_order(i as usize) {
                    let illu_resource = illu_entry
                        .manifest_entry()
                        .map(|me| me.resource())
                        .or_else(|| illu_entry.resource());
                    if let Some(illu_res) = illu_resource {
                        let illu_base = match illu_res.key() {
                            ResourceKey::Value(s) => {
                                let s = s.to_string();
                                match s.rfind('/') {
                                    Some(pos) => s[..=pos].to_string(),
                                    None => String::new(),
                                }
                            }
                            _ => String::new(),
                        };
                        if let Ok(illu_html) = epub.read_resource_str(illu_res) {
                            let cleaned = clean_xhtml_with_resources(&illu_html, &illu_base, &epub);
                            if !cleaned.trim().is_empty() {
                                merged.push_str(&cleaned);
                                illu_count += 1;
                            }
                        }
                    }
                }
            }
            if illu_count > 0 {
                eprintln!(
                    "[DEBUG] ch={} merged {} illustration page(s) (spine {}-{})",
                    chapter_index, illu_count, start, end - 1
                );
            }
        }
    }

    Ok(merged)
}

/// Scan raw XHTML for any attribute value that might be an image reference.
/// Prints every candidate so we can see which ones our processing misses.
fn debug_scan_image_refs(xhtml: &str, chapter_index: u32) {
    // Match any attribute value containing a known image extension
    let img_ext_re = match Regex::new(
        r#"(?i)(src|href|xlink:href|data|background|srcset)\s*=\s*["']?([^"'\s>]*\.(?:png|jpe?g|gif|webp|svg|bmp)(?:\?[^"'\s>]*)?)["']?"#
    ) {
        Ok(re) => re,
        Err(e) => {
            eprintln!("[SCAN] img_ext_re compile error: {}", e);
            return;
        }
    };

    // Also match url() references in CSS/styles
    let url_re = match Regex::new(
        r#"(?i)url\(\s*["']?([^"'\s]*\.(?:png|jpe?g|gif|webp|svg|bmp)(?:\?[^"'\s]*)?)["']?\s*\)"#
    ) {
        Ok(re) => re,
        Err(e) => {
            eprintln!("[SCAN] url_re compile error: {}", e);
            return;
        }
    };

    let mut count = 0;

    for cap in img_ext_re.captures_iter(xhtml) {
        let full = cap.get(0).unwrap().as_str();
        let attr = cap.get(1).unwrap().as_str();
        let val = cap.get(2).unwrap().as_str();
        count += 1;
        let pos = cap.get(0).unwrap().start();
        let start = pos.saturating_sub(50);
        let end = (pos + full.len() + 50).min(xhtml.len());
        let ctx = xhtml[start..end].replace('\n', " ").replace('\r', "");
        eprintln!(
            "[SCAN] ch={} #{} attr={} val=\"{}\"  ctx=\"...{}\"",
            chapter_index, count, attr, val, ctx
        );
    }

    for cap in url_re.captures_iter(xhtml) {
        let full = cap.get(0).unwrap().as_str();
        let val = cap.get(1).unwrap().as_str();
        count += 1;
        let pos = cap.get(0).unwrap().start();
        let start = pos.saturating_sub(50);
        let end = (pos + full.len() + 50).min(xhtml.len());
        let ctx = xhtml[start..end].replace('\n', " ").replace('\r', "");
        eprintln!(
            "[SCAN] ch={} #{} attr=url() val=\"{}\"  ctx=\"...{}\"",
            chapter_index, count, val, ctx
        );
    }

    if count == 0 {
        eprintln!("[SCAN] ch={} NO image references found in XHTML", chapter_index);
    } else {
        eprintln!("[SCAN] ch={} total {} image ref(s) found", chapter_index, count);
    }
}

/// Extract <link> CSS from head and return them as <style> blocks + body content
fn clean_xhtml_with_resources(xhtml: &str, base_path: &str, epub: &rbook::Epub) -> String {
    // Collect CSS from <link> stylesheets AND <style> blocks
    let mut inline_styles = String::new();
    let link_re = Regex::new(r#"<link[^>]*rel=["']stylesheet["'][^>]*href=["']([^"']*)["'][^>]*/?>"#).unwrap();
    for cap in link_re.captures_iter(xhtml) {
        let href = cap.get(1).unwrap().as_str();
        let resolved = resolve_path(base_path, href);
        if let Some(css) = read_resource_by_path(epub, &resolved) {
            inline_styles.push_str(&format!("<style>{}</style>", css));
        }
    }
    // Also extract inline <style> blocks from the head
    let style_block_re = Regex::new(r"(?is)<style[^>]*>(.*?)</style>").unwrap();
    for cap in style_block_re.captures_iter(xhtml) {
        if let Some(css) = cap.get(1) {
            inline_styles.push_str(&format!("<style>{}</style>", css.as_str()));
        }
    }

    // Get body content
    let body_re = Regex::new(r"<body[^>]*>([\s\S]*)</body>").unwrap();
    let body_content = match body_re.captures(xhtml) {
        Some(caps) => caps.get(1).unwrap().as_str().to_string(),
        None => {
            // No body tags — strip xml/doctype/html/head wrappers
            let mut c = xhtml.to_string();
            let xml_decl = Regex::new(r"<\?xml[^?]*\?>").unwrap();
            c = xml_decl.replace(&c, "").to_string();
            let doctype = Regex::new(r"<!DOCTYPE[^>]*>").unwrap();
            c = doctype.replace(&c, "").to_string();
            let head_block = Regex::new(r"<head[^>]*>[\s\S]*?</head>").unwrap();
            c = head_block.replace(&c, "").to_string();
            let html_open = Regex::new(r"<html[^>]*>").unwrap();
            c = html_open.replace(&c, "").to_string();
            let html_close = Regex::new(r"</html>").unwrap();
            c = html_close.replace(&c, "").to_string();
            c
        }
    };

    // Inline images in <img> tags (case-insensitive: handle <img>, <IMG>, <Img>)
    let img_re = Regex::new(r#"(?i)<img[^>]*src=["']([^"']*)["'][^>]*>"#).unwrap();
    let mut img_found = 0;
    let mut img_inlined = 0;
    let body_with_images = img_re
        .replace_all(&body_content, |caps: &regex::Captures| {
            let full_tag = caps.get(0).unwrap().as_str();
            let src = caps.get(1).unwrap().as_str();
            img_found += 1;
            if src.starts_with("data:") || src.starts_with("http") {
                return full_tag.to_string();
            }
            let resolved = resolve_path(base_path, src);
            if let Some((mime, data)) = read_image_resource(epub, &resolved) {
                img_inlined += 1;
                let b64 = base64::engine::general_purpose::STANDARD.encode(&data);
                let data_uri = format!("data:{};base64,{}", mime, b64);
                full_tag.replace(src, &data_uri)
            } else {
                eprintln!(
                    "[DEBUG] img NOT inlined: src='{}' resolved='{}'",
                    src, resolved
                );
                full_tag.to_string()
            }
        })
        .to_string();

    // Also handle SVG <image> tags with href/xlink:href
    let svg_img_re = Regex::new(r#"(?i)<image[^>]*(?:href|xlink:href)=["']([^"']*)["'][^>]*>"#).unwrap();
    let mut svg_found = 0;
    let mut svg_inlined = 0;
    let body_with_svg_images = svg_img_re
        .replace_all(&body_with_images, |caps: &regex::Captures| {
            let full_tag = caps.get(0).unwrap().as_str();
            let src = caps.get(1).unwrap().as_str();
            svg_found += 1;
            if src.starts_with("data:") || src.starts_with("http") {
                return full_tag.to_string();
            }
            let resolved = resolve_path(base_path, src);
            if let Some((mime, data)) = read_image_resource(epub, &resolved) {
                svg_inlined += 1;
                let b64 = base64::engine::general_purpose::STANDARD.encode(&data);
                let data_uri = format!("data:{};base64,{}", mime, b64);
                full_tag.replace(src, &data_uri)
            } else {
                eprintln!("[DEBUG] SVG image NOT inlined: src='{}' resolved='{}'", src, resolved);
                full_tag.to_string()
            }
        })
        .to_string();

    // Inline CSS background-image: url(...) in <style> blocks and link stylesheets
    let css_url_re =
        Regex::new(r#"(?i)background-image:\s*url\(["']?([^"')]+)["']?\)"#).unwrap();
    let mut css_bg_found = 0;
    let mut css_bg_inlined = 0;
    let body_with_bg_images = css_url_re
        .replace_all(&body_with_svg_images, |caps: &regex::Captures| {
            let full_match = caps.get(0).unwrap().as_str();
            let src = caps.get(1).unwrap().as_str();
            css_bg_found += 1;
            if src.starts_with("data:") || src.starts_with("http") {
                return full_match.to_string();
            }
            let resolved = resolve_path(base_path, src);
            if let Some((mime, data)) = read_image_resource(epub, &resolved) {
                css_bg_inlined += 1;
                let b64 = base64::engine::general_purpose::STANDARD.encode(&data);
                let data_uri = format!("data:{};base64,{}", mime, b64);
                format!("background-image: url({})", data_uri)
            } else {
                eprintln!("[DEBUG] CSS bg NOT inlined: src='{}' resolved='{}'", src, resolved);
                full_match.to_string()
            }
        })
        .to_string();

    // Inline images in <object> tags (some EPUBs use <object data="..."> instead of <img>)
    let object_re = Regex::new(r#"(?i)<object[^>]*data=["']([^"']*)["'][^>]*>"#).unwrap();
    let mut object_found = 0;
    let mut object_inlined = 0;
    let body_with_objects = object_re
        .replace_all(&body_with_bg_images, |caps: &regex::Captures| {
            let full_tag = caps.get(0).unwrap().as_str();
            let src = caps.get(1).unwrap().as_str();
            object_found += 1;
            if src.starts_with("data:") || src.starts_with("http") {
                return full_tag.to_string();
            }
            let resolved = resolve_path(base_path, src);
            if let Some((mime, data)) = read_image_resource(epub, &resolved) {
                object_inlined += 1;
                let b64 = base64::engine::general_purpose::STANDARD.encode(&data);
                let data_uri = format!("data:{};base64,{}", mime, b64);
                full_tag.replace(src, &data_uri)
            } else {
                eprintln!("[DEBUG] <object> NOT inlined: src='{}' resolved='{}'", src, resolved);
                full_tag.to_string()
            }
        })
        .to_string();

    // Inline images in inline style attributes (e.g., style="background-image: url(...)")
    let inline_style_re =
        Regex::new(r#"(?i)(style=["'])([^"']*background-image:\s*url\(["']?([^"')]+)["']?\)[^"']*)(["'])"#).unwrap();
    let mut inline_style_found = 0;
    let mut inline_style_inlined = 0;
    let body_final = inline_style_re
        .replace_all(&body_with_objects, |caps: &regex::Captures| {
            let prefix = caps.get(1).unwrap().as_str(); // style="
            let full_style = caps.get(2).unwrap().as_str();
            let src = caps.get(3).unwrap().as_str();
            let suffix = caps.get(4).unwrap().as_str(); // "
            inline_style_found += 1;
            if src.starts_with("data:") || src.starts_with("http") {
                return format!("{}{}{}", prefix, full_style, suffix);
            }
            let resolved = resolve_path(base_path, src);
            if let Some((mime, data)) = read_image_resource(epub, &resolved) {
                inline_style_inlined += 1;
                let b64 = base64::engine::general_purpose::STANDARD.encode(&data);
                let data_uri = format!("data:{};base64,{}", mime, b64);
                let new_style = full_style.replace(src, &data_uri);
                format!("{}{}{}", prefix, new_style, suffix)
            } else {
                eprintln!(
                    "[DEBUG] Inline style NOT inlined: src='{}' resolved='{}'",
                    src, resolved
                );
                format!("{}{}{}", prefix, full_style, suffix)
            }
        })
        .to_string();

    let total_found = img_found + svg_found + css_bg_found + object_found + inline_style_found;
    let total_inlined = img_inlined + svg_inlined + css_bg_inlined + object_inlined + inline_style_inlined;
    if total_found > 0 || total_inlined > 0 {
        eprintln!(
            "[DEBUG] Images: <img>={}/{}, <svg:image>={}/{}, css-bg={}/{}, <object>={}/{}, inline-style={}/{}, total={}/{}",
            img_inlined, img_found,
            svg_inlined, svg_found,
            css_bg_inlined, css_bg_found,
            object_inlined, object_found,
            inline_style_inlined, inline_style_found,
            total_inlined, total_found
        );
    }

    format!("{}{}", inline_styles, body_final)
}

/// Resolve a relative path against a base directory path
fn resolve_path(base: &str, relative: &str) -> String {
    if relative.starts_with('/') {
        return relative.to_string();
    }
    let mut parts: Vec<&str> = base.split('/').filter(|s| !s.is_empty()).collect();
    if !base.ends_with('/') {
        parts.pop(); // Remove filename, keep directory
    }
    for segment in relative.split('/') {
        match segment {
            ".." => {
                parts.pop();
            }
            "." => {}
            _ => parts.push(segment),
        }
    }
    format!("/{}", parts.join("/"))
}

/// Extract just the filename from a path (last component after the final '/')
fn filename_from_path(path: &str) -> &str {
    match path.rfind('/') {
        Some(pos) => &path[pos + 1..],
        None => path,
    }
}

/// Percent-decode a URL-encoded string (handles %20, %2F, etc.)
fn percent_decode(s: &str) -> String {
    let mut result = String::with_capacity(s.len());
    let bytes = s.as_bytes();
    let mut i = 0;
    while i < bytes.len() {
        if bytes[i] == b'%' && i + 2 < bytes.len() {
            if let Ok(hex) = u8::from_str_radix(
                std::str::from_utf8(&bytes[i + 1..i + 3]).unwrap_or("00"),
                16,
            ) {
                result.push(hex as char);
                i += 3;
                continue;
            }
        }
        result.push(bytes[i] as char);
        i += 1;
    }
    result
}

/// Normalize a path for loose comparison: strip leading /, percent-decode, lowercase
fn normalize_path_for_match(p: &str) -> String {
    percent_decode(p.trim_start_matches('/')).to_lowercase()
}

/// Read a text resource by its path within the EPUB
fn read_resource_by_path(epub: &rbook::Epub, path: &str) -> Option<String> {
    let norm_path = normalize_path_for_match(path);
    let filename = filename_from_path(&norm_path);
    let manifest = epub.manifest();
    for entry in manifest.entries() {
        let resource = entry.resource();
        match resource.key() {
            ResourceKey::Value(href) => {
                let norm_href = normalize_path_for_match(href);
                let href_file = filename_from_path(&norm_href);
                if norm_href == norm_path || href_file == filename {
                    return epub.read_resource_str(resource).ok();
                }
            }
            ResourceKey::Position(_) => {}
        }
    }
    None
}

/// Read an image resource by its path within the EPUB, returns (mime, bytes)
fn read_image_resource(epub: &rbook::Epub, path: &str) -> Option<(String, Vec<u8>)> {
    let norm_path = normalize_path_for_match(path);
    let filename = filename_from_path(&norm_path);
    let manifest = epub.manifest();

    // First pass: match by resource key (normalized, case-insensitive, URL-decoded)
    for entry in manifest.entries() {
        let resource = entry.resource();
        let href_str = match resource.key() {
            ResourceKey::Value(href) => href.to_string(),
            ResourceKey::Position(_) => continue,
        };
        let norm_href = normalize_path_for_match(&href_str);
        let href_file = filename_from_path(&norm_href);
        if norm_href == norm_path || href_file == filename {
            let kind = entry.resource_kind();
            let subtype = kind.subtype().to_string();
            let mime = subtype_to_mime(&subtype);
            match epub.read_resource_bytes(resource) {
                Ok(data) => return Some((mime.to_string(), data)),
                Err(e) => {
                    eprintln!(
                        "[DEBUG] Resource-key match href='{}' for path='{}' but read failed: {}",
                        href_str, path, e
                    );
                }
            }
        }
    }

    // Second pass: match by manifest entry href (some EPUBs store href differently)
    for entry in manifest.entries() {
        let data_href = entry.href().as_str();
        let norm_data_href = normalize_path_for_match(data_href);
        let data_file = filename_from_path(&norm_data_href);
        if norm_data_href == norm_path || data_file == filename {
            let resource = entry.resource();
            let kind = entry.resource_kind();
            let subtype = kind.subtype().to_string();
            let mime = subtype_to_mime(&subtype);
            match epub.read_resource_bytes(resource) {
                Ok(data) => return Some((mime.to_string(), data)),
                Err(e) => {
                    eprintln!(
                        "[DEBUG] Data-href match '{}' for '{}' but read failed: {}",
                        data_href, path, e
                    );
                }
            }
        }
    }

    // Third pass: fallback by manifest entry id
    for entry in manifest.entries() {
        if let Some(id) = entry.key() {
            let id_str = id.to_string();
            let norm_id = normalize_path_for_match(&id_str);
            let id_file = filename_from_path(&norm_id);
            if norm_id == norm_path || id_file == filename {
                let resource = entry.resource();
                let kind = entry.resource_kind();
                let subtype = kind.subtype().to_string();
                let mime = subtype_to_mime(&subtype);
                match epub.read_resource_bytes(resource) {
                    Ok(data) => return Some((mime.to_string(), data)),
                    Err(e) => {
                        eprintln!(
                            "[DEBUG] ID match '{}' for '{}' but read failed: {}",
                            id_str, path, e
                        );
                    }
                }
            }
        }
    }

    eprintln!(
        "[DEBUG] Image not found in manifest: path='{}' norm='{}' filename='{}'",
        path, norm_path, filename
    );
    None
}

fn subtype_to_mime(subtype: &str) -> &str {
    match subtype {
        "png" => "image/png",
        "gif" => "image/gif",
        "webp" => "image/webp",
        "svg" | "svg+xml" => "image/svg+xml",
        _ => "image/jpeg",
    }
}

/// Extract a TXT chapter by splitting content
pub fn extract_txt_chapter(file_path: &str, chapter_index: u32) -> Result<String, String> {
    let content = fs::read_to_string(file_path).map_err(|e| format!("Read error: {}", e))?;

    let chapter_re = Regex::new(
        r"(?m)^\s*(第[0-9零一二三四五六七八九十百千万]+[章节話回]|第\s*[0-9]+\s*[章节話回]|Chapter\s+\d+|CH\.\s*\d+)",
    )
    .unwrap();

    let mut chapter_starts: Vec<usize> = Vec::new();
    for cap in chapter_re.captures_iter(&content) {
        if let Some(m) = cap.get(0) {
            chapter_starts.push(m.start());
        }
    }

    if chapter_starts.is_empty() {
        let html = content
            .split('\n')
            .map(|p| format!("<p>{}</p>", p))
            .collect::<String>();
        return Ok(html);
    }

    let has_intro = chapter_starts[0] > 0
        && content[..chapter_starts[0]].trim().len() > 50;

    let actual_index = if has_intro && chapter_index == 0 {
        return Ok(content[..chapter_starts[0]]
            .split('\n')
            .map(|p| format!("<p>{}</p>", p))
            .collect::<String>());
    } else {
        let idx = if has_intro {
            chapter_index - 1
        } else {
            chapter_index
        };
        idx as usize
    };

    let start = chapter_starts[actual_index];
    let end = if actual_index + 1 < chapter_starts.len() {
        chapter_starts[actual_index + 1]
    } else {
        content.len()
    };

    let chapter_content = &content[start..end];
    let html = chapter_content
        .split('\n')
        .map(|p| format!("<p>{}</p>", p))
        .collect::<String>();

    Ok(html)
}

/// Full-text search across all chapters
pub fn search_book(file_path: &str, query: &str) -> Result<Vec<SearchResult>, String> {
    let path = Path::new(file_path);
    let ext = path
        .extension()
        .and_then(|e| e.to_str())
        .unwrap_or("")
        .to_lowercase();

    match ext.as_str() {
        "epub" => search_epub(file_path, query),
        "txt" => search_txt(file_path, query),
        _ => Err(format!("Unsupported format: {}", ext)),
    }
}

#[derive(Debug, Clone, serde::Serialize)]
#[serde(rename_all = "camelCase")]
pub struct SearchResult {
    pub chapter_index: u32,
    pub context: String,
}

fn search_epub(file_path: &str, query: &str) -> Result<Vec<SearchResult>, String> {
    let epub = rbook::Epub::open(file_path).map_err(|e| format!("EPUB open error: {}", e))?;
    let spine = epub.spine();
    let mut results = Vec::new();

    for (i, entry) in spine.entries().enumerate() {
        if let Some(resource) = entry.resource() {
            if let Ok(content) = epub.read_resource_str(resource) {
                let text = strip_html(&content);
                if let Some(pos) = text.to_lowercase().find(&query.to_lowercase()) {
                    let start = pos.saturating_sub(40);
                    let end = (pos + query.len() + 40).min(text.len());
                    let context = text[start..end].to_string();
                    results.push(SearchResult {
                        chapter_index: i as u32,
                        context: format!("...{}...", context),
                    });
                }
            }
        }
        if results.len() >= 50 {
            break;
        }
    }

    Ok(results)
}

fn search_txt(file_path: &str, query: &str) -> Result<Vec<SearchResult>, String> {
    let content = fs::read_to_string(file_path).map_err(|e| format!("Read error: {}", e))?;

    let chapter_re = Regex::new(
        r"(?m)^\s*(第[0-9零一二三四五六七八九十百千万]+[章节話回]|第\s*[0-9]+\s*[章节話回]|Chapter\s+\d+|CH\.\s*\d+)",
    )
    .unwrap();

    let mut chapter_starts: Vec<(usize, String)> = Vec::new();
    for cap in chapter_re.captures_iter(&content) {
        if let Some(m) = cap.get(0) {
            chapter_starts.push((m.start(), m.as_str().to_string()));
        }
    }

    if chapter_starts.is_empty() {
        chapter_starts.push((0, "正文".to_string()));
    }

    let mut results = Vec::new();
    for (ch_idx, (start, _title)) in chapter_starts.iter().enumerate() {
        let end = chapter_starts
            .get(ch_idx + 1)
            .map(|(s, _)| *s)
            .unwrap_or(content.len());
        let ch_content = &content[*start..end].to_lowercase();
        let query_lower = query.to_lowercase();

        if let Some(pos) = ch_content.find(&query_lower) {
            let full = &content[*start..end];
            let ctx_start = pos.saturating_sub(40);
            let ctx_end = (pos + query.len() + 40).min(full.len());
            results.push(SearchResult {
                chapter_index: ch_idx as u32,
                context: format!("...{}...", &full[ctx_start..ctx_end]),
            });
        }
        if results.len() >= 50 {
            break;
        }
    }

    Ok(results)
}

fn strip_html(html: &str) -> String {
    let re = Regex::new(r"<[^>]*>").unwrap();
    re.replace_all(html, "").to_string()
}

/// Dump all image resources in an EPUB manifest for debugging
/// Returns a formatted summary string and prints details to stderr
pub fn dump_epub_images(file_path: &str) -> Result<String, String> {
    let epub = rbook::Epub::open(file_path).map_err(|e| format!("EPUB open error: {}", e))?;
    dump_epub_images_internal(&epub, file_path)
}
