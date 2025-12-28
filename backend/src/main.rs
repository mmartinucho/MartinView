use actix_web::{web, App, HttpResponse, HttpServer, Responder};
use actix_cors::Cors;
use tracing::{info, Level};
use tracing_subscriber;

mod config;
mod storage;
mod api;

use config::AppConfig;

#[actix_web::main]
async fn main() -> std::io::Result<()> {
    // Initialize tracing
    tracing_subscriber::fmt()
        .with_max_level(Level::INFO)
        .init();

    info!("🎬 Starting MartinView Backend");

    // Load configuration
    let config = AppConfig::load().expect("Failed to load configuration");
    info!("📁 Media paths: {:?}", config.media.paths);

    // Initialize database
    let database_url = format!("sqlite://{}", config.database.path.display());
    let db = storage::Database::new(&database_url)
        .await
        .expect("Failed to connect to database");
    
    // Run migrations
    db.run_migrations()
        .await
        .expect("Failed to run migrations");

    let host = config.server.host.clone();
    let port = config.server.port;

    info!("🚀 Starting server on {}:{}", host, port);

    HttpServer::new(move || {
        let cors = Cors::default()
            .allow_any_origin()
            .allow_any_method()
            .allow_any_header();

        App::new()
            .wrap(cors)
            .route("/api/health", web::get().to(health_check))
            .route("/", web::get().to(index))
    })
    .bind((host.as_str(), port))?
    .run()
    .await
}

async fn health_check() -> impl Responder {
    HttpResponse::Ok().json(serde_json::json!({
        "status": "ok",
        "version": env!("CARGO_PKG_VERSION"),
        "service": "martinview-backend"
    }))
}

async fn index() -> impl Responder {
    HttpResponse::Ok().body(
        r#"
        <!DOCTYPE html>
        <html>
        <head>
            <title>MartinView</title>
            <style>
                body {
                    font-family: -apple-system, BlinkMacSystemFont, 'Segoe UI', sans-serif;
                    display: flex;
                    align-items: center;
                    justify-content: center;
                    height: 100vh;
                    margin: 0;
                    background: linear-gradient(135deg, #667eea 0%, #764ba2 100%);
                    color: white;
                }
                .container {
                    text-align: center;
                }
                h1 {
                    font-size: 4em;
                    margin: 0;
                }
                p {
                    font-size: 1.5em;
                    opacity: 0.9;
                }
                .status {
                    margin-top: 2em;
                    padding: 1em 2em;
                    background: rgba(255,255,255,0.1);
                    border-radius: 10px;
                    backdrop-filter: blur(10px);
                }
            </style>
        </head>
        <body>
            <div class="container">
                <h1>🎬 MartinView</h1>
                <p>Streaming Media Center</p>
                <div class="status">
                    <p>✅ Backend is running</p>
                    <p><a href="/api/health" style="color: white;">Health Check</a></p>
                </div>
            </div>
        </body>
        </html>
        "#
    )
}
