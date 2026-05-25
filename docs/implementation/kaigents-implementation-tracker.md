# KaiCatalog: Implementation Tracker

## Milestone 1: Core Substrate & Initial 25
- [x] Define catalog metadata schema (`kaicatalog/v1`)
- [x] Refactor KaiCatalog service to **Rust/Axum**
- [x] Implement initial "Core 25" metadata entries (GitHub, Slack, Postgres, etc.)
- [x] Implement **Auto-Sync from Disk** logic for startup initialization
- [x] Integrate `kaigents mcp add|search|inspect` in **KaiCLI (Go)**

## Milestone 2: Hardening & Security
- [x] Implement **JSON Schema validation** for API upserts
- [x] Define Security Review rubric and initial vetting (`docs/product/security-rubric.md`)
- [x] Add "Security Posture" ratings to all catalog manifests (Verified 44 entries)

## Milestone 3: Air-Gapped & Sovereign Mode
- [x] Create air-gapped mirroring/pre-fetch script (`mirror.sh --images`)
- [ ] Implement `KAIGENTS_REGISTRY_MIRROR` rewriting in KaiCLI
- [ ] Implement local manifest supply via `--manifest-file`
