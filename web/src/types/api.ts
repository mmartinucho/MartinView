export interface MediaItem {
    path: string;
    size: number;
    modified: string; // ISO date
    name: string;

    // Metadata
    title?: string;
    year?: number;
    season?: number;
    episode?: number;
    is_movie: boolean;
}

export interface ScanResponse {
    status: string;
    files_found: number;
    files: MediaItem[];
}
