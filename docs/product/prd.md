# KaiCatalog: Product Requirements Document (PRD)

## 1. Overview

KaiCatalog is a **centralized catalog service** for MCP servers. It provides a REST/JSON API for discovery and retrieval, backed by a **JSON Document Store** with **Full-Version Snapshots** (consistent with TeamKnowl architecture).

The catalog itself is:
- A **curated service** of MCP server entries with tested KMCP manifests, configuration notes, and security posture ratings.
- A **Service-First model**: Consumed via API by KaiCLI and KaiManager, rather than requiring raw Git clones in the operational environment.
- **Auto-Sync from Disk**: Curated entries are shipped within the container and automatically synchronized into the operational database on startup, ensuring immediate availability.

KaiCatalog is a separate service in the Kaigents ecosystem. It runs in the cluster and provides the authoritative registry for tools.

### 1.1 At a glance

| Area | Summary |
| --- | --- |
| Primary value proposition | Any popular MCP server available in one command; adopters never feel unsupported |
| Primary users | AI application developers and platform engineers adding tool capabilities to agent teams |
| Artifact type | A running cluster service (Rust/Axum) with a JSON backend (RethinkDB) |
| CLI surface | `kaigents mcp add|search|list|inspect` (calls KaiCatalog API) |
| Persistence | JSON Document Store with Full-Version Snapshots (No line-diff overhead) |
| Initial scope | 25–35 high-value MCP servers covering the most common enterprise tool categories |

---

## 2. Problem Statement

The MCP ecosystem is growing rapidly. Hundreds of community MCP servers exist across GitHub, Anthropic's MCP hub, `mcp.run`, and `glama.ai/mcp`. The problem is not supply — it is **discoverability, quality, and trust**.

For a Kaigents adopter:
- **No central registry**: finding the right MCP server for a given capability requires hunting across multiple sources.
- **No trust signal**: there is no vetting for security, license compatibility, or basic functionality. Using an unreviewed MCP server in a production agent team is a supply-chain risk.
- **No deployment shortcut**: even when a good MCP server is found, writing a tested KMCP manifest requires understanding both the MCP server's deployment model and KMCP's CRD semantics.
- **No license classification**: the Kaigents OSS posture requires knowing whether a component can be redistributed, integrated-only, or excluded. Community MCP servers are not pre-classified.

The resulting perception risk is real: an enterprise evaluator who finds that adding a basic GitHub integration requires 2 hours of research may walk away from the platform as "too raw." KaiCatalog makes the first 25+ integrations a 30-second experience.

---

## 3. Goals and Non-Goals

### 3.1 Goals

- Provide a curated catalog of **25–35 high-value MCP servers** at initial release, covering the most common enterprise tool categories.
- Each catalog entry includes: a tested KMCP deployment manifest, configuration guide, license classification, and security posture rating.
- Provide a **community contribution model** with a clear submission process and review criteria.
- Provide **CLI integration** via KaiCLI (`kaigents mcp add`, `kaigents mcp search`, etc.) as the primary consumption surface.
- Maintain **Kaigents OSS posture** for each entry: every entry is classified as `redistribute`, `integrate-only`, or `excluded` using the same framework as the Kaigents OSS components document.
- Provide a **versioning model** for catalog entries so that `kaigents mcp add github` installs a specific, pinnable version rather than an ever-changing latest.
- Establish **security review criteria** that every entry must satisfy before merging.

### 3.2 Non-Goals

- KaiCatalog does not build or maintain MCP servers. It packages deployment manifests for existing MCP servers.
- KaiCatalog does not replace ClawHub, mcp.run, or any other community registry. It is Kaigents-specific and Kaigents-curated.
- KaiCatalog does not manage skills or behavioral instructions (that is KaiManager's Persona and Case File surfaces).
- KaiCatalog does not provide runtime health monitoring of installed MCP servers (that is handled by KMCP and `kaigents status`).
- KaiCatalog entries for MCP servers with supply-chain risk histories (e.g., sourced from ClawHub without independent vetting) are excluded. The catalog is curated, not comprehensive.

---

## 4. Target Users

- **AI application developers (new adopters)**: Want to add tool capabilities to their agent team without becoming MCP or KMCP experts.
- **Platform engineers**: Want a trusted, pre-vetted, pre-tested source of MCP server manifests they can approve and apply to production clusters.
- **Community contributors**: Want to share a tested MCP server integration with the Kaigents community and make it available to all users.

---

## 5. Catalog Structure

### 5.1 Repository layout

KaiCatalog is published as a public GitHub repository at `kaigents/mcp-catalog` (or equivalent). The repository structure:

```
mcp-catalog/
  catalog/
    github/
      catalog.yaml          # Entry metadata
      kmcp-manifest.yaml    # KMCP MCPServer CRD manifest
      README.md             # Configuration guide and notes
    slack/
      ...
    postgres/
      ...
  schemas/
    catalog-entry-v1.json   # JSON schema for catalog.yaml
  scripts/
    validate.py             # Entry validation script (CI)
    scan.py                 # Basic security scan script (CI)
  CONTRIBUTING.md           # Contribution guide
  SECURITY.md               # Security review criteria
  LICENSE                   # MIT
```

### 5.2 Catalog entry schema (`catalog.yaml`)

Each entry's `catalog.yaml` contains:

```yaml
apiVersion: kaicatalog/v1
kind: McpCatalogEntry
metadata:
  name: github
  version: "0.4.1"
  catalogVersion: "1.0.0"

spec:
  displayName: GitHub
  description: >
    Read and write GitHub repositories: issues, pull requests, file contents,
    and code search. Requires a GitHub personal access token or GitHub App credentials.
  category: developer
  tags: [git, code, issues, prs, repositories]

  upstream:
    repository: https://github.com/github/github-mcp-server
    upstreamVersion: "0.4.1"
    license: MIT

  kaigentsPosture:
    classification: redistribute          # redistribute | integrate-only | excluded
    classificationReason: >
      MIT license; no redistribution restrictions; no telemetry; no vendor lock-in.

  security:
    reviewStatus: reviewed                # reviewed | pending | flagged
    reviewDate: "2026-05-01"
    reviewNotes: >
      No credential storage beyond the injected secret; no outbound calls except
      to api.github.com; sandboxed network policy recommended.
    credentialHandling: injected-secret   # injected-secret | env-var | none
    networkAccess: [api.github.com]       # explicit outbound domains

  tools:
    count: 4
    names: [create_issue, list_prs, get_file, search_code]

  configuration:
    requiredSecrets:
      - name: GITHUB_TOKEN
        description: GitHub personal access token or GitHub App token.
    optionalSecrets: []
    requiredConfig: []
    optionalConfig:
      - name: GITHUB_API_URL
        description: Override for GitHub Enterprise Server URL.
        default: https://api.github.com
```

### 5.3 KMCP manifest (`kmcp-manifest.yaml`)

The `kmcp-manifest.yaml` is a complete, tested `MCPServer` CRD resource that can be applied directly to a Kaigents cluster. It uses template placeholders (marked with `{{ }}`) for values that the CLI substitutes at install time (namespace, secret references).

The manifest is tested against the current KMCP version specified in the catalog entry metadata. Compatibility with older KMCP versions is noted where relevant.

### 5.4 Configuration guide (`README.md`)

Each entry's `README.md` provides:
- What this MCP server does and when to use it.
- Prerequisite accounts, API keys, or service dependencies.
- Step-by-step configuration instructions.
- Known limitations, edge cases, or compatibility notes.
- Example agent CRD snippet showing how to allow the tool in `AgentSpec.AllowedTools`.

---

## 6. Initial Catalog Scope

The initial release targets **25–35 entries** covering the highest-value enterprise tool categories. Priority is determined by: frequency of use across agent teams, quality of the upstream MCP server, and availability of a permissive license.

### Category: Developer

| Name | Description | License | Status |
| --- | --- | --- | --- |
| `github` | Issues, PRs, file contents, code search | MIT | Priority |
| `filesystem` | Read/write local or mounted filesystem | MIT | Priority |
| `shell` | Execute shell commands in sandboxed environment | MIT | Priority |
| `postgres` | Query and manage PostgreSQL databases | MIT | Priority |
| `sqlite` | Query SQLite databases | MIT | Priority |

### Category: Productivity and Collaboration

| Name | Description | License | Status |
| --- | --- | --- | --- |
| `slack` | Post messages, read channels, manage threads | MIT | Priority |
| `gmail` | Read, draft, and send Gmail | Apache-2.0 | Priority |
| `google-calendar` | Read and create calendar events | Apache-2.0 | Priority |
| `notion` | Read and write Notion pages and databases | MIT | Priority |
| `linear` | Manage Linear issues and projects | MIT | Priority |
| `jira` | Read and create Jira issues | Apache-2.0 | Standard |
| `google-drive` | Read and write Google Drive files | Apache-2.0 | Standard |

### Category: Web and Research

| Name | Description | License | Status |
| --- | --- | --- | --- |
| `brave-search` | Web search via Brave Search API | MIT | Priority |
| `tavily` | Structured web search optimized for LLMs | MIT | Priority |
| `firecrawl` | Web scraping and extraction for JS-heavy pages | MIT | Standard |
| `fetch` | Simple HTTP fetch and content extraction | MIT | Priority |
| `puppeteer` | Browser automation via Puppeteer | MIT | Standard |

### Category: Data and Storage

| Name | Description | License | Status |
| --- | --- | --- | --- |
| `qdrant` | Vector store search and management | Apache-2.0 | Priority |
| `redis` | Key-value store operations | MIT | Standard |
| `s3` | S3-compatible object store operations | Apache-2.0 | Standard |

### Category: Observability and Operations

| Name | Description | License | Status |
| --- | --- | --- | --- |
| `prometheus` | Query Prometheus metrics | Apache-2.0 | Priority |
| `loki` | Query Loki log store | Apache-2.0 | Priority |
| `pagerduty` | Manage PagerDuty incidents and alerts | MIT | Standard |
| `sentry` | Query Sentry error tracking | MIT | Standard |

### Category: Communication and Outreach

| Name | Description | License | Status |
| --- | --- | --- | --- |
| `sendgrid` | Send transactional email via SendGrid | MIT | Standard |
| `twilio` | Send SMS and initiate calls via Twilio | MIT | Standard |
| `discord` | Post messages and read channels in Discord | MIT | Standard |

**Priority** entries are targeted for the initial catalog release. **Standard** entries follow in the next catalog release cycle.

---

## 7. Security Review Criteria

Every catalog entry must satisfy the following before merging. These criteria are encoded in `SECURITY.md` and enforced by CI checks where automatable.

### 7.1 License check (required)

- Upstream MCP server license is identified and recorded.
- License is classified per Kaigents OSS posture (`redistribute`, `integrate-only`, or `excluded`).
- `excluded` entries are not accepted into the catalog.

### 7.2 Credential handling review (required)

- All credentials are injected via Kubernetes secrets. Credentials must never be hardcoded in the manifest.
- The MCP server must not log credentials to stdout/stderr.
- The MCP server must not transmit credentials to endpoints other than the target service.

### 7.3 Network access declaration (required)

- All outbound network destinations the MCP server contacts are declared in `catalog.yaml` under `security.networkAccess`.
- A network policy template restricting egress to declared destinations is included in the manifest.

### 7.4 No supply chain red flags (required)

- The upstream repository has a visible maintainer and recent commit activity.
- The upstream package (if published to npm, PyPI, etc.) is not flagged by VirusTotal or known supply chain scanning tools.
- The upstream project does not source from ClawHub or other registries with documented malware campaigns.

### 7.5 Basic functionality test (required)

- The KMCP manifest has been applied to a test cluster and the MCP server has been confirmed healthy.
- At least one tool call has been confirmed working.

### 7.6 Review status values

- `reviewed`: all criteria satisfied; entry is eligible for the catalog.
- `pending`: criteria not yet fully checked; entry is in the contribution queue.
- `flagged`: one or more criteria failed or raised concerns; entry is blocked pending resolution.

---

## 8. Community Contribution Model

### 8.1 Contribution process

1. **Fork and create entry**: contributor creates a new directory under `catalog/<name>/` with `catalog.yaml`, `kmcp-manifest.yaml`, and `README.md`.
2. **Run validation**: contributor runs `scripts/validate.py` locally to check schema conformance.
3. **Submit pull request**: PR triggers CI validation (schema check, VirusTotal scan, manifest syntax check).
4. **Security review**: a catalog maintainer reviews against the security criteria in `SECURITY.md`.
5. **Merge**: entry is merged and becomes available in the next catalog release.

### 8.2 Contribution requirements (minimum bar, enforced by CI)

- `catalog.yaml` passes schema validation.
- `kmcp-manifest.yaml` passes KMCP manifest syntax validation.
- `README.md` is present and not empty.
- `security.reviewStatus` is set to `pending` (maintainers change to `reviewed` or `flagged` after review).
- Upstream license is identified and not `excluded`.

### 8.3 Maintainer responsibilities

- Review security criteria for all submitted entries within 14 days of PR submission.
- Set `reviewStatus` to `reviewed` or `flagged` with a clear explanation.
- Keep the catalog's KMCP manifest versions current with KMCP releases (automated where possible via Renovate or Dependabot).

---

## 9. Versioning and Release Model

### 9.1 Catalog versioning

- The catalog is versioned as a whole (e.g., `v1.0.0`, `v1.1.0`) following semver.
- Individual entries are also versioned (`metadata.version` in `catalog.yaml`) and track the upstream MCP server version.
- The KaiCLI default catalog URL points to the latest stable release tag of the catalog repository.
- Users can pin to a specific catalog version via `KAIGENTS_CATALOG_VERSION` or `kaigents config set catalog-version`.

### 9.2 Catalog releases

- Minor releases (new entries, updated manifests) happen on a rolling basis — no fixed cadence.
- Major releases (breaking changes to the catalog entry schema) require a CLI update to consume the new schema.
- A catalog release is a tagged release on the `kaigents/mcp-catalog` repository with a release artifact (e.g., a `catalog.tar.gz` index file) that the CLI fetches.

### 9.3 Offline and air-gapped support

- The CLI caches the catalog index locally after the first fetch.
- `kaigents mcp list` works from the local cache when offline.
- `kaigents mcp add` requires network access unless the `--manifest-file` flag is used to supply a local manifest.
- **Air-Gapped Mirroring (Sovereign Mode)**:
    - KaiCatalog provides a mirroring script that downloads the catalog index and **pre-fetches all container images** referenced in the KMCP manifests.
    - Supports a `KAIGENTS_REGISTRY_MIRROR` override, allowing the CLI to rewrite image paths from `docker.io/mcp/github` to `internal-registry.local/mcp/github` at install time.
    - Air-gapped deployments can mirror the catalog index and supply a custom `KAIGENTS_CATALOG_URL` pointing to the internal mirror.
- **Local-Only Classification**: 
    - Every entry must declare a `runtimePosture`: `local-only` (no outbound network required, e.g., Postgres, SQLite) vs `cloud-dependent` (requires internet access, e.g., Slack, GitHub).
    - KaiManager can enforce policies that prohibit `cloud-dependent` tools in high-security workspaces.

---

## 10. Quality Attributes

- **First install time**: `kaigents mcp add github` should complete in under 30 seconds on a healthy cluster.
- **Trust**: every entry in the catalog has been reviewed against explicit security criteria; the review status and date are visible in `kaigents mcp inspect`.
- **License safety**: every entry has an explicit Kaigents OSS posture classification. No entry with an `excluded` classification can be present in the catalog.
- **Community health**: contributions must receive a security review response within 14 days.
- **Freshness**: catalog entries are kept current with upstream MCP server releases; stale entries (upstream version more than 2 major versions behind) are flagged for update.

---

## 11. Milestones (proposed)

| Milestone | Deliverables |
| --- | --- |
| KC-1 | Repository structure, `catalog.yaml` schema, `CONTRIBUTING.md`, `SECURITY.md`; CI validation pipeline |
| KC-2 | Initial catalog: 10 Priority entries (github, filesystem, shell, postgres, slack, gmail, brave-search, tavily, fetch, qdrant) tested and reviewed |
| KC-3 | Remaining Priority entries (15–20 total); CLI integration with KaiCLI (`kaigents mcp add|search|list|inspect`) |
| KC-4 | Standard entries (25–35 total); air-gapped mirror support; Renovate/Dependabot automation for manifest version tracking |
| KC-5 | Community contribution pipeline live; first external contributor entries reviewed and merged |
