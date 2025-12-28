use serde::{Deserialize, Serialize};
use anyhow::{Result, Context};
use crate::config::TmdbConfig;
use tracing::info;

#[derive(Clone)]
pub struct TmdbClient {
    client: reqwest::Client,
    base_url: String,
    api_key: String,
    language: String,
}

#[derive(Debug, Deserialize)]
pub struct TmdbSearchResponse<T> {
    pub results: Vec<T>,
    pub page: i32,
    pub total_results: i32,
    pub total_pages: i32,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct TmdbMovie {
    pub id: i32,
    pub title: String,
    pub overview: String,
    pub poster_path: Option<String>,
    pub backdrop_path: Option<String>,
    pub release_date: Option<String>,
    pub vote_average: f64,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct TmdbSeries {
    pub id: i32,
    pub name: String,
    pub overview: String,
    pub poster_path: Option<String>,
    pub backdrop_path: Option<String>,
    pub first_air_date: Option<String>,
    pub vote_average: f64,
}

impl TmdbClient {
    pub fn new(config: TmdbConfig) -> Self {
        Self {
            client: reqwest::Client::new(),
            base_url: "https://api.themoviedb.org/3".to_string(),
            api_key: config.api_key,
            language: config.language,
        }
    }

    pub async fn search_movie(&self, query: &str, year: Option<i32>) -> Result<Vec<TmdbMovie>> {
        let mut url = format!(
            "{}/search/movie?api_key={}&language={}&query={}",
            self.base_url, self.api_key, self.language, urlencoding::encode(query)
        );

        if let Some(y) = year {
            url.push_str(&format!("&year={}", y));
        }

        info!("🔍 TMDb Search Movie: {} (Year: {:?})", query, year);

        let response: TmdbSearchResponse<TmdbMovie> = self.client
            .get(&url)
            .send()
            .await?
            .json()
            .await
            .context("Failed to parse TMDb response")?;

        Ok(response.results)
    }

    pub async fn search_series(&self, query: &str) -> Result<Vec<TmdbSeries>> {
        let url = format!(
            "{}/search/tv?api_key={}&language={}&query={}",
            self.base_url, self.api_key, self.language, urlencoding::encode(query)
        );

        info!("🔍 TMDb Search Series: {}", query);

        let response: TmdbSearchResponse<TmdbSeries> = self.client
            .get(&url)
            .send()
            .await?
            .json()
            .await
            .context("Failed to parse TMDb response")?;

        Ok(response.results)
    }
}
