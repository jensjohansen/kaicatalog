# KaiCatalog

KaiCatalog is the curated registry service for MCP servers in the Kaigents ecosystem. It provides a REST/JSON API for discovery and manifest delivery, enabling "one-command" tool integration for agent teams.

## API Endpoints

- `GET /health`: Health check.
- `GET /entries`: List all MCP catalog entries.
- `GET /entries/{id}`: Get a specific entry by ID.
- `GET /search?q={query}`: Search for entries by name, description, or ID.
- `POST /entries`: Upsert a catalog entry (Requires JSON Schema validation).

## Productization & Hardening

- **Auto-Sync**: The service automatically synchronizes curated entries from the `./catalog` directory into the operational database on startup.
- **Validation**: Every entry submitted via the API is validated against `schemas/catalog-entry-v1.json`.
- **Rust/Axum**: High-performance, memory-safe substrate implementation.

## Development

### Local Development

1. Ensure RethinkDB is running (default: `localhost:28015`).
2. Set environment variables:
   ```bash
   export CATALOG_PATH="./catalog"
   export RUST_LOG=debug
   ```
3. Run the service:
   ```bash
   cargo run
   ```

### Configuration

Environment variables:
- `RETHINKDB_HOST`: RethinkDB host (default: `localhost`).
- `RETHINKDB_PORT`: RethinkDB port (default: `28015`).
- `DATABASE_NAME`: RethinkDB database name (default: `kaicatalog`).
- `CATALOG_PATH`: Path to the local catalog files for auto-sync (default: `./catalog`).
- `SCHEMA_PATH`: Path to the validation schema (default: `./schemas/catalog-entry-v1.json`).
