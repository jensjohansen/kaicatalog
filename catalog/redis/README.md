# Redis MCP Server

The Redis MCP Server allows AI agents to interact with Redis data stores.

## Features

- **Key-Value Operations**: Get, set, and delete keys.
- **Data Structures**: Interact with lists, sets, and hashes.

## Configuration

### Environment Variables

| Variable | Description | Required |
| --- | --- | --- |
| `REDIS_URL` | Redis connection URL (e.g., `redis://host:port`). | Yes |

## Usage in Kaigents

```yaml
spec:
  allowedTools:
    - redis/*
```
