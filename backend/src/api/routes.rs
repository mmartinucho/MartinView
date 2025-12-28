use actix_web::{web, HttpResponse, Responder};
use crate::{config::AppConfig, scanner::MediaScanner, storage::Database, tmdb::TmdbClient};
use serde_json::json;

pub fn config(cfg: &mut web::ServiceConfig) {
    cfg.service(
        web::scope("/api")
            .route("/health", web::get().to(health))
            .route("/scan", web::post().to(scan_library))
            .route("/search/movie", web::get().to(search_movie))
            .route("/library", web::get().to(get_library))
    );
}

// ... health ...

async fn search_movie(
    config: web::Data<AppConfig>, 
    web::Query(info): web::Query<std::collections::HashMap<String, String>>
) -> impl Responder {
    let query = info.get("q").map(|s| s.as_str()).unwrap_or("");
    
    if query.is_empty() {
        return HttpResponse::BadRequest().json(json!({"error": "Missing query parameter 'q'"}));
    }

    let tmdb = TmdbClient::new(config.tmdb.clone());
    
    match tmdb.search_movie(query, None).await {
        Ok(results) => HttpResponse::Ok().json(json!({
            "results": results
        })),
        Err(e) => {
            tracing::error!("TMDb error: {}", e);
            HttpResponse::InternalServerError().json(json!({"error": e.to_string()}))
        }
    }
}

async fn health() -> impl Responder {
    HttpResponse::Ok().json(json!({
        "status": "ok",
        "version": env!("CARGO_PKG_VERSION"),
        "service": "martinview-backend"
    }))
}

async fn scan_library(config: web::Data<AppConfig>, db: web::Data<Database>) -> impl Responder {
    let scanner = MediaScanner::new(config.media.clone());
    
    // Spawn blocking scan task
    let scanned_files = web::block(move || {
        scanner.scan_all()
    }).await.unwrap_or_default();

    // TODO: Save to database
    // For now just return the count
    
    HttpResponse::Ok().json(json!({
        "status": "scan_complete",
        "files_found": scanned_files.len(),
        "files": scanned_files
    }))
}

async fn get_library(db: web::Data<Database>) -> impl Responder {
    // Placeholder for fetching library from DB
    HttpResponse::Ok().json(json!({
        "items": []
    }))
}
