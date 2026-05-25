/*
 * File: kaicatalog/src/main.rs
 * Purpose: Entry point for the KaiCatalog microservice.
 * Product/business importance: Provides a centralized registry for AI agent tools (MCP).
 *
 * Copyright (c) 2026 John K Johansen
 * License: MIT (see LICENSE)
 */

mod models;
mod db;

use axum::{
    routing::{get, post},
    extract::{Path, State, Query},
    Json, Router,
};
use std::net::SocketAddr;
use crate::db::Db;
use crate::models::McpCatalogEntry;
use tower_http::trace::TraceLayer;
use tracing_subscriber::{layer::SubscriberExt, util::SubscriberInitExt};
use serde::Deserialize;
use std::path::PathBuf;
use walkdir::WalkDir;

#[derive(Deserialize)]
struct SearchParams {
    q: Option<String>,
}

#[tokio::main]
async fn main() -> anyhow::Result<()> {
    // Initialize logging
    tracing_subscriber::registry()
        .with(tracing_subscriber::EnvFilter::new(
            std::env::var("RUST_LOG").unwrap_or_else(|_| "kaicatalog=debug,tower_http=debug".into()),
        ))
        .with(tracing_subscriber::fmt::layer())
        .init();

    // Configuration
    dotenvy::dotenv().ok();
    let rethink_host = std::env::var("RETHINKDB_HOST").unwrap_or_else(|_| "localhost".to_string());
    let rethink_port = std::env::var("RETHINKDB_PORT")
        .unwrap_or_else(|_| "28015".to_string())
        .parse::<u16>()?;
    let database_name = std::env::var("DATABASE_NAME").unwrap_or_else(|_| "kaicatalog".to_string());
    let catalog_path = std::env::var("CATALOG_PATH").unwrap_or_else(|_| "./catalog".to_string());

    // Initialize Database
    let db = Db::new(&rethink_host, rethink_port, &database_name).await?;

    // Auto-sync from disk on startup
    if let Err(e) = sync_from_disk(&db, &catalog_path).await {
        tracing::error!("Failed to sync catalog from disk: {}", e);
    }

    // Build application with routes
    let app = Router::new()
        .route("/health", get(health_check))
        .route("/entries", get(list_entries).post(upsert_entry))
        .route("/entries/:id", get(get_entry))
        .route("/search", get(search_entries))
        .route("/scan", get(scan_all_entries))
        .layer(TraceLayer::new_for_http())
        .with_state(db);

    // Run server
    let addr = SocketAddr::from(([0, 0, 0, 0], 8080));
    tracing::info!("listening on {}", addr);
    let listener = tokio::net::TcpListener::bind(&addr).await?;
    axum::serve(listener, app).await
        .map_err(|e| anyhow::anyhow!("Server error: {}", e))?;

    Ok(())
}

async fn health_check() -> &'static str {
    "OK"
}

async fn list_entries(
    State(db): State<Db>,
) -> Result<Json<Vec<McpCatalogEntry>>, (axum::http::StatusCode, String)> {
    match db.get_entries().await {
        Ok(entries) => Ok(Json(entries)),
        Err(e) => Err((axum::http::StatusCode::INTERNAL_SERVER_ERROR, e.to_string())),
    }
}

async fn upsert_entry(
    State(db): State<Db>,
    Json(entry): Json<McpCatalogEntry>,
) -> Result<axum::http::StatusCode, (axum::http::StatusCode, String)> {
    // Basic validation
    let schema_path = std::env::var("SCHEMA_PATH").unwrap_or_else(|_| "./schemas/catalog-entry-v1.json".to_string());
    if let Ok(schema_json) = std::fs::read_to_string(schema_path) {
        if let Ok(schema) = serde_json::from_str::<serde_json::Value>(&schema_json) {
            let entry_value = serde_json::to_value(&entry).map_err(|e| (axum::http::StatusCode::INTERNAL_SERVER_ERROR, e.to_string()))?;
            if let Err(errors) = jsonschema::validate(&schema, &entry_value) {
                let error_msgs: Vec<String> = errors.map(|e| e.to_string()).collect();
                return Err((axum::http::StatusCode::BAD_REQUEST, format!("Validation failed: {:?}", error_msgs)));
            }
        }
    }

    // Security Scan
    let scan_result = entry.scan_security();
    if !scan_result.passed {
        tracing::warn!("Security scan found issues for {}: {:?}", entry.metadata.name, scan_result.issues);
        // We still allow it for now, but we could block it if we wanted to be strict.
    }

    match db.upsert_entry(entry).await {
        Ok(_) => Ok(axum::http::StatusCode::CREATED),
        Err(e) => Err((axum::http::StatusCode::INTERNAL_SERVER_ERROR, e.to_string())),
    }
}

async fn scan_all_entries(
    State(db): State<Db>,
) -> Result<Json<serde_json::Value>, (axum::http::StatusCode, String)> {
    match db.get_entries().await {
        Ok(entries) => {
            let mut report = serde_json::json!({
                "total_checked": entries.len(),
                "total_issues": 0,
                "entries_with_issues": []
            });

            let mut total_issues = 0;
            let mut entries_with_issues = Vec::new();

            for entry in entries {
                let scan = entry.scan_security();
                if !scan.passed {
                    total_issues += scan.issues.len();
                    entries_with_issues.push(serde_json::json!({
                        "id": entry.id.unwrap_or_else(|| entry.metadata.name.clone()),
                        "name": entry.metadata.name,
                        "issues": scan.issues
                    }));
                }
            }

            report["total_issues"] = serde_json::json!(total_issues);
            report["entries_with_issues"] = serde_json::json!(entries_with_issues);

            Ok(Json(report))
        }
        Err(e) => Err((axum::http::StatusCode::INTERNAL_SERVER_ERROR, e.to_string())),
    }
}

async fn get_entry(
    State(db): State<Db>,
    Path(id): Path<String>,
) -> Result<Json<McpCatalogEntry>, (axum::http::StatusCode, String)> {
    match db.get_entry_by_id(&id).await {
        Ok(Some(entry)) => Ok(Json(entry)),
        Ok(None) => Err((axum::http::StatusCode::NOT_FOUND, "Entry not found".to_string())),
        Err(e) => Err((axum::http::StatusCode::INTERNAL_SERVER_ERROR, e.to_string())),
    }
}

async fn search_entries(
    State(db): State<Db>,
    Query(params): Query<SearchParams>,
) -> Result<Json<Vec<McpCatalogEntry>>, (axum::http::StatusCode, String)> {
    let query = params.q.unwrap_or_default();
    match db.search_entries(&query).await {
        Ok(entries) => Ok(Json(entries)),
        Err(e) => Err((axum::http::StatusCode::INTERNAL_SERVER_ERROR, e.to_string())),
    }
}

async fn sync_from_disk(db: &Db, path: &str) -> anyhow::Result<()> {
    tracing::info!("Syncing catalog from disk: {}", path);
    for entry in WalkDir::new(path)
        .max_depth(2)
        .into_iter()
        .filter_map(|e| e.ok())
        .filter(|e| e.file_name() == "catalog.yaml")
    {
        let entry_dir = entry.path().parent().unwrap();
        let catalog_content = std::fs::read_to_string(entry.path())?;
        let mut mcp_entry: McpCatalogEntry = serde_yaml::from_str(&catalog_content)?;

        // Try to load manifest if it exists
        let manifest_path = entry_dir.join("kmcp-manifest.yaml");
        if manifest_path.exists() {
            mcp_entry.manifest = Some(std::fs::read_to_string(manifest_path)?);
        }

        // Set ID to name if not present
        if mcp_entry.id.is_none() {
            mcp_entry.id = Some(mcp_entry.metadata.name.clone());
        }

        db.upsert_entry(mcp_entry).await?;
        tracing::debug!("Synced entry: {}", entry_dir.display());
    }
    Ok(())
}
