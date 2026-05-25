/*
 * File: kaicatalog/src/db/mod.rs
 * Purpose: RethinkDB-backed persistence for KaiCatalog entries.
 * Product/business importance: Ensures durable and queryable MCP tool definitions.
 *
 * Copyright (c) 2026 John K Johansen
 * License: MIT (see LICENSE)
 */

use crate::models::McpCatalogEntry;
use std::sync::Arc;
use tokio::sync::Mutex;
use unreql::{r, Session, cmd::options::{InsertOptions, Conflict}};
use anyhow::{anyhow, Result};

#[derive(Clone)]
pub struct Db {
    pub session: Arc<Mutex<Session>>,
    pub database: String,
    pub table: String,
}

impl Db {
    pub async fn new(host: &str, port: u16, database: &str) -> Result<Self> {
        let session = r.connect(unreql::cmd::connect::Options::new()
            .host(host.to_string())
            .port(port)
            .db(database.to_string()))
            .await
            .map_err(|e| anyhow!("RethinkDB connect failed: {}", e))?;

        let db = Self {
            session: Arc::new(Mutex::new(session)),
            database: database.to_string(),
            table: "entries".to_string(),
        };

        db.ensure_schema().await?;
        Ok(db)
    }

    async fn ensure_schema(&self) -> Result<()> {
        let mut session = self.session.lock().await;
        
        // Ensure database exists
        let _ = r.db_create(self.database.clone()).exec::<_, serde_json::Value>(&mut *session).await;
        
        // Ensure table exists
        let _ = r.db(self.database.clone()).table_create(self.table.clone()).exec::<_, serde_json::Value>(&mut *session).await;

        Ok(())
    }

    pub async fn upsert_entry(&self, entry: McpCatalogEntry) -> Result<()> {
        let mut session = self.session.lock().await;
        let options = InsertOptions::new().conflict(Conflict::Replace);
        r.db(self.database.clone())
            .table(self.table.clone())
            .insert(unreql::r.with_opt(entry, options))
            .exec::<_, serde_json::Value>(&mut *session)
            .await
            .map_err(|e| anyhow!("Failed to upsert entry: {}", e))?;
        Ok(())
    }

    pub async fn get_entries(&self) -> Result<Vec<McpCatalogEntry>> {
        let mut session = self.session.lock().await;
        let entries: Vec<McpCatalogEntry> = r.db(self.database.clone())
            .table(self.table.clone())
            .exec_to_vec(&mut *session)
            .await
            .map_err(|e| anyhow!("Failed to get entries: {}", e))?;
        Ok(entries)
    }

    pub async fn get_entry_by_id(&self, id: &str) -> Result<Option<McpCatalogEntry>> {
        let mut session = self.session.lock().await;
        let entry: Option<McpCatalogEntry> = r.db(self.database.clone())
            .table(self.table.clone())
            .get(id.to_string())
            .exec(&mut *session)
            .await
            .map_err(|e| anyhow!("Failed to get entry by ID: {}", e))?;
        Ok(entry)
    }

    pub async fn search_entries(&self, query: &str) -> Result<Vec<McpCatalogEntry>> {
        let mut session = self.session.lock().await;
        let entries: Vec<McpCatalogEntry> = r.db(self.database.clone())
            .table(self.table.clone())
            .filter(r.row().get("spec").get("displayName").match_(format!("(?i){}", query))
                .or(r.row().get("spec").get("description").match_(format!("(?i){}", query)))
                .or(r.row().get("spec").get("category").match_(format!("(?i){}", query)))
                .or(r.row().get("metadata").get("name").match_(format!("(?i){}", query)))
                .or(r.row().get("spec").get("tools").get("names").contains(|name| name.match_(format!("(?i){}", query)))))
            .exec_to_vec(&mut *session)
            .await
            .map_err(|e| anyhow!("Failed to search entries: {}", e))?;
        Ok(entries)
    }
}
