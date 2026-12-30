use std::fs;
use std::io;
use std::path::{Path, PathBuf};

#[derive(Clone, Debug)]
pub struct FileEntry {
    pub name: String,
    pub path: PathBuf,
    pub is_dir: bool,
    pub size: u64,
}

#[derive(Clone, Debug)]
pub struct SearchHit {
    pub path: PathBuf,
    pub line: usize,
    pub preview: String,
}

pub fn list_directory(dir: &Path) -> io::Result<Vec<FileEntry>> {
    let mut entries = Vec::new();
    for entry in fs::read_dir(dir)? {
        let entry = entry?;
        let path = entry.path();
        let meta = entry.metadata()?;
        let name = entry.file_name().to_string_lossy().to_string();
        if name == ".git" || name == "target" {
            continue;
        }
        entries.push(FileEntry {
            name,
            path,
            is_dir: meta.is_dir(),
            size: if meta.is_file() { meta.len() } else { 0 },
        });
    }
    entries.sort_by(|a, b| b.is_dir.cmp(&a.is_dir).then(a.name.cmp(&b.name)));
    Ok(entries)
}

pub fn read_file(path: &Path) -> io::Result<String> {
    fs::read_to_string(path)
}

pub fn write_file(path: &Path, content: &str) -> io::Result<()> {
    if let Some(parent) = path.parent() {
        fs::create_dir_all(parent)?;
    }
    fs::write(path, content)
}

pub fn search_in_workspace(root: &Path, query: &str, max_hits: usize) -> io::Result<Vec<SearchHit>> {
    let mut hits = Vec::new();
    if query.is_empty() || max_hits == 0 {
        return Ok(hits);
    }
    let query_lower = query.to_lowercase();
    walk_search(root, &query_lower, max_hits, &mut hits)?;
    Ok(hits)
}

fn walk_search(
    dir: &Path,
    query_lower: &str,
    max_hits: usize,
    hits: &mut Vec<SearchHit>,
) -> io::Result<()> {
    if hits.len() >= max_hits {
        return Ok(());
    }
    for entry in fs::read_dir(dir)? {
        if hits.len() >= max_hits {
            break;
        }
        let entry = entry?;
        let path = entry.path();
        let name = entry.file_name().to_string_lossy().to_string();
        if name == ".git" || name == "target" || name == "build" || name == ".dart_tool" {
            continue;
        }
        let meta = entry.metadata()?;
        if meta.is_dir() {
            let _ = walk_search(&path, query_lower, max_hits, hits);
        } else if meta.is_file() && meta.len() < 1_000_000 {
            if let Ok(content) = fs::read_to_string(&path) {
                for (idx, line) in content.lines().enumerate() {
                    if line.to_lowercase().contains(query_lower) {
                        hits.push(SearchHit {
                            path: path.clone(),
                            line: idx + 1,
                            preview: line.trim().to_string(),
                        });
                        if hits.len() >= max_hits {
                            break;
                        }
                    }
                }
            }
        }
    }
    Ok(())
}
