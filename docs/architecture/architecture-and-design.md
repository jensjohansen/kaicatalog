# KaiCatalog: Architecture & Design

## 1. Overview
KaiCatalog is the curated registry service for MCP servers in the Kaigents ecosystem. It provides a REST/JSON API for discovery and manifest retrieval, consistent with the "Service-First" substrate strategy.

## 2. Design Principles
- **JSON Snapshotting**: Every entry and version is stored as a full JSON document snapshot (RethinkDB), avoiding Git's diff-reconstruction overhead.
- **Service-Centric**: KaiCLI and KaiManager consume the catalog via API, unblocking air-gapped and high-security environments.
- **Auto-Syncing**: The service implements an **Auto-Sync from Disk** model on startup, loading curated entries from the container's filesystem into the operational JSON store. This ensures the service is "batteries-included" upon deployment.

## 3. High-Level Architecture

```mermaid
graph TB
    subgraph UI[User Interface]
        CLI[KaiCLI - Go]
        Dash[KaiManager Dashboard]
    end

    subgraph API[Catalog Service]
        CSRV[KaiCatalog API - Rust/Axum]
        VAL[JSON Schema Validator]
        SYNC[Auto-Sync Logic]
    end

    subgraph DATA[Operational State]
        DB[RethinkDB - JSON Snapshots]
    end

    subgraph SOURCE[Provisioning Layer]
        DISK[Local Catalog Files - YAML]
    end

    CLI --> CSRV
    Dash --> CSRV
    CSRV --> DB
    CSRV --> VAL
    SYNC --> DISK
    SYNC --> DB
```

## 4. Component Definitions

### 4.1 KaiCatalog API (Rust/Axum)
The central backend service. It handles:
- **Discovery API**: Searching, listing, and inspecting catalog entries.
- **Manifest Delivery**: Serving the templated KMCP manifests to KaiCLI.
- **Hardening**: Every entry submission via API is validated against the **JSON Schema** (`catalog-entry-v1.json`) before persistence.
- **Productization**: Implements `sync_from_disk` on startup to ensure a prepopulated registry.

### 4.2 Storage Strategy
- **RethinkDB**: Stores the authoritative tool definitions, manifests, and their version history as JSON documents. O(1) retrieval of any tool version.

## 5. Workflows

### 5.1 Initialization
- On startup, the service scans the `./catalog` directory.
- Parses `catalog.yaml` and `kmcp-manifest.yaml` for each tool.
- Upserts the resulting JSON snapshot into RethinkDB.

### 5.2 Discovery (CLI)
- `kaigents mcp search` calls `GET /search?q={query}`.
- Service performs a regex-based filter in RethinkDB across display names, descriptions, and IDs.

### 5.3 Installation (CLI)
- `kaigents mcp add github` calls `GET /entries/github`.
- Service returns the **Full JSON Snapshot** including the `manifest` field.
- CLI performs placeholder substitution and applies the manifest.
