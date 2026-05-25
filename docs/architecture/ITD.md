# KaiCatalog: Important Technical Decisions (ITD)

## ITD-001: Language Choice (Rust/Axum)
- **Status**: Decided
- **Context**: Need a high-performance, memory-safe service for catalog discovery.
- **Decision**: Use Rust with the Axum web framework.
- **Consequences**: Fast startup, low memory footprint, strict type safety for catalog schemas.

## ITD-002: Persistence Strategy (RethinkDB Snapshots)
- **Status**: Decided
- **Context**: Need to store complex JSON metadata and KMCP manifests.
- **Decision**: Use RethinkDB with a "Full-Version Snapshot" model.
- **Consequences**: No line-diff overhead; O(1) retrieval of any tool version; consistent with TeamKnowl architecture.

## ITD-003: Auto-Sync from Disk
- **Status**: Decided
- **Context**: Registry should be "batteries-included" on first deployment.
- **Decision**: Implement a startup sync logic that loads curated YAML files from the container's local filesystem into the database.
- **Consequences**: Immediate availability of Core 44 tools without manual import.
