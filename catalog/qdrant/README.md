# Qdrant MCP Server

The Qdrant MCP Server provides AI agents with access to vector search capabilities.

## Features

- **Vector Search**: Search and manage vector embeddings.
- **Memory Management**: Store and retrieve agent memories efficiently.

## Configuration

### Environment Variables

| Variable | Description | Required |
| --- | --- | --- |
| `QDRANT_URL` | Qdrant instance URL. | Yes |

## Usage in Kaigents

```yaml
spec:
  allowedTools:
    - qdrant/*
```
