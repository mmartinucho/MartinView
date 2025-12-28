use std::path::{Path, PathBuf};
use walkdir::WalkDir;
use regex::Regex;
use serde::{Serialize, Deserialize};
use tracing::{info, warn, error};
use crate::config::MediaConfig;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ScannedFile {
    pub path: PathBuf,
    pub size: u64,
    pub modified: std::time::SystemTime,
    pub name: String,
    
    // Parsed Metadata
    pub title: Option<String>,
    pub year: Option<i32>,
    pub season: Option<i32>,
    pub episode: Option<i32>,
    pub is_movie: bool,
}

pub struct MediaScanner {
    config: MediaConfig,
    video_extensions: Vec<String>,
}

impl MediaScanner {
    pub fn new(config: MediaConfig) -> Self {
        let video_extensions = if config.video_extensions.is_empty() {
            vec![
                "mp4".to_string(), "mkv".to_string(), "avi".to_string(), 
                "mov".to_string(), "flv".to_string(), "wmv".to_string()
            ]
        } else {
            config.video_extensions.clone()
        };

        Self {
            config,
            video_extensions,
        }
    }

    pub fn scan_all(&self) -> Vec<ScannedFile> {
        let mut results = Vec::new();

        for path in &self.config.paths {
            info!("🔍 Scanning directory: {:?}", path);
            match self.scan_directory(path) {
                Ok(mut files) => results.append(&mut files),
                Err(e) => error!("❌ Error scanning {:?}: {}", path, e),
            }
        }

        info!("✅ Scan complete. Found {} valid video files.", results.len());
        results
    }

    fn scan_directory(&self, path: &Path) -> anyhow::Result<Vec<ScannedFile>> {
        let mut files = Vec::new();

        for entry in WalkDir::new(path).follow_links(true).into_iter().filter_map(|e| e.ok()) {
            if entry.file_type().is_file() {
                let path = entry.path();
                if let Some(ext) = path.extension() {
                    if let Some(ext_str) = ext.to_str() {
                        if self.video_extensions.contains(&ext_str.to_lowercase()) {
                            if let Ok(metadata) = entry.metadata() {
                                let name = entry.file_name().to_string_lossy().to_string();
                                let (title, year, season, episode, is_movie) = self.parse_filename(&name);
                                
                                files.push(ScannedFile {
                                    path: path.to_path_buf(),
                                    size: metadata.len(),
                                    modified: metadata.modified().unwrap_or(std::time::SystemTime::UNIX_EPOCH),
                                    name,
                                    title,
                                    year,
                                    season,
                                    episode,
                                    is_movie,
                                });
                            }
                        }
                    }
                }
            }
        }

        Ok(files)
    }

    fn parse_filename(&self, filename: &str) -> (Option<String>, Option<i32>, Option<i32>, Option<i32>, bool) {
        // Regex patterns for parsing
        // S01E01, 1x01, etc.
        let series_regex = Regex::new(r"(?i)(.+?)[\. ]S(\d{1,2})E(\d{1,2})").unwrap();
        let year_regex = Regex::new(r"[\. \(](\d{4})[\. \)]").unwrap();
        
        // Default values
        let mut title = None;
        let mut year = None;
        let mut season = None;
        let mut episode = None;
        let mut is_movie = true;

        // Check for Series pattern
        if let Some(caps) = series_regex.captures(filename) {
            title = Some(caps[1].replace(".", " ").trim().to_string());
            season = caps[2].parse().ok();
            episode = caps[3].parse().ok();
            is_movie = false;
        } else {
            // Assume movie, try to extract title and year
            // Simple heuristic: Take everything before the year
             if let Some(caps) = year_regex.captures(filename) {
                let match_start = caps.get(0).unwrap().start();
                let params = &filename[..match_start];
                title = Some(params.replace(".", " ").trim().to_string());
                year = caps[1].parse().ok();
            } else {
                // Fallback: entire filename minus extension
                if let Some((name, _)) = filename.rsplit_once('.') {
                     title = Some(name.replace(".", " ").trim().to_string());
                } else {
                    title = Some(filename.to_string());
                }
            }
        }

        (title, year, season, episode, is_movie)
    }
}
