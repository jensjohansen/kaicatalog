# MongoDB MCP Server

The MongoDB MCP Server provides access to MongoDB collections and documents.

## Features

- **Querying**: Search and retrieve documents using MongoDB query syntax.
- **Aggregation**: Perform basic data aggregation tasks.

## Configuration

### Environment Variables

| Variable | Description | Required |
| --- | --- | --- |
| `MONGODB_URL` | MongoDB connection URI (e.g., `mongodb://host:port`). | Yes |

## Usage in Kaigents

```yaml
spec:
  allowedTools:
    - mongodb/*
```
