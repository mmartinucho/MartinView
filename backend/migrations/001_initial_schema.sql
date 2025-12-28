-- Create library table for user's media collection
CREATE TABLE IF NOT EXISTS library (
    id TEXT PRIMARY KEY,
    type TEXT NOT NULL,  -- 'movie' or 'series'
    name TEXT NOT NULL,
    poster TEXT,
    background TEXT,
    imdb_id TEXT,
    tmdb_id INTEGER,
    
    -- State tracking
    watched BOOLEAN DEFAULT 0,
    times_watched INTEGER DEFAULT 0,
    overall_time_watched INTEGER DEFAULT 0,  -- seconds
    last_watched_at DATETIME,
    
    -- Metadata
    created_at DATETIME DEFAULT CURRENT_TIMESTAMP,
    updated_at DATETIME DEFAULT CURRENT_TIMESTAMP
);

-- Create index for faster queries
CREATE INDEX IF NOT EXISTS idx_library_type ON library(type);
CREATE INDEX IF NOT EXISTS idx_library_watched ON library(watched);
CREATE INDEX IF NOT EXISTS idx_library_last_watched ON library(last_watched_at DESC);

-- Create watch progress table
CREATE TABLE IF NOT EXISTS watch_progress (
    id INTEGER PRIMARY KEY AUTOINCREMENT,
    library_id TEXT NOT NULL,
    video_id TEXT NOT NULL,  -- For series: "imdb_id:season:episode"
    position INTEGER NOT NULL,  -- seconds
    duration INTEGER NOT NULL,  -- seconds
    updated_at DATETIME DEFAULT CURRENT_TIMESTAMP,
    
    FOREIGN KEY (library_id) REFERENCES library(id) ON DELETE CASCADE,
    UNIQUE(library_id, video_id)
);

CREATE INDEX IF NOT EXISTS idx_progress_library ON watch_progress(library_id);
CREATE INDEX IF NOT EXISTS idx_progress_updated ON watch_progress(updated_at DESC);

-- Create local media files table
CREATE TABLE IF NOT EXISTS media_files (
    id INTEGER PRIMARY KEY AUTOINCREMENT,
    file_path TEXT NOT NULL UNIQUE,
    file_size INTEGER,
    file_modified DATETIME,
    
    -- Parsed info
    media_type TEXT,  -- 'movie' or 'series'
    title TEXT,
    year INTEGER,
    season INTEGER,
    episode INTEGER,
    
    -- TMDb metadata
    tmdb_id INTEGER,
    imdb_id TEXT,
    
    -- Status
    scanned BOOLEAN DEFAULT 0,
    metadata_fetched BOOLEAN DEFAULT 0,
    scan_error TEXT,
    
    created_at DATETIME DEFAULT CURRENT_TIMESTAMP,
    updated_at DATETIME DEFAULT CURRENT_TIMESTAMP
);

CREATE INDEX IF NOT EXISTS idx_files_path ON media_files(file_path);
CREATE INDEX IF NOT EXISTS idx_files_type ON media_files(media_type);
CREATE INDEX IF NOT EXISTS idx_files_scanned ON media_files(scanned);
CREATE INDEX IF NOT EXISTS idx_files_tmdb ON media_files(tmdb_id);

-- Create metadata cache table
CREATE TABLE IF NOT EXISTS metadata_cache (
    id TEXT PRIMARY KEY,  -- "movie:tmdb:12345" or "series:imdb:tt1234567"
    type TEXT NOT NULL,
    source TEXT NOT NULL,  -- 'tmdb' or 'imdb'
    data TEXT NOT NULL,  -- JSON
    cached_at DATETIME DEFAULT CURRENT_TIMESTAMP,
    expires_at DATETIME
);

CREATE INDEX IF NOT EXISTS idx_cache_expires ON metadata_cache(expires_at);

-- Create settings table
CREATE TABLE IF NOT EXISTS settings (
    key TEXT PRIMARY KEY,
    value TEXT NOT NULL,
    updated_at DATETIME DEFAULT CURRENT_TIMESTAMP
);

-- Insert default settings
INSERT OR IGNORE INTO settings (key, value) VALUES 
    ('last_scan', ''),
    ('scan_interval_hours', '24'),
    ('language', 'pt-BR'),
    ('auto_scan', '1');
