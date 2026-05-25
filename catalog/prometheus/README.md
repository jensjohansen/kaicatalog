# Prometheus MCP Server

The Prometheus MCP Server enables AI agents to query metrics from a Prometheus instance.

## Features

- **Metric Querying**: Run PromQL queries to retrieve time-series data.
- **Alert Monitoring**: Inspect active alerts in Prometheus.
- **Target Discovery**: List Prometheus targets and their health.

## Configuration

### Prerequisites

1.  **Prometheus Instance**: A running Prometheus server.
2.  **URL**: The base URL of the Prometheus API.

### Environment Variables

| Variable | Description | Required |
| --- | --- | --- |
| `PROMETHEUS_URL` | The URL of your Prometheus instance. | Yes |

## Usage in Kaigents

```yaml
spec:
  allowedTools:
    - prometheus/*
```
