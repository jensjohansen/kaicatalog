# Loki MCP Server

The Loki MCP Server allows AI agents to query and retrieve logs from Grafana Loki.

## Features

- **Log Retrieval**: Execute queries to fetch logs based on labels and time ranges.
- **Observability**: Analyze system behavior through structured log data.

## Configuration

### Environment Variables

| Variable | Description | Required |
| --- | --- | --- |
| `LOKI_URL` | Loki instance URL. | Yes |

## Usage in Kaigents

```yaml
spec:
  allowedTools:
    - loki/*
```
