# Elasticsearch MCP Server

The Elasticsearch MCP Server enables AI agents to search and analyze data in Elasticsearch.

## Features

- **Search**: Execute complex search queries and filters.
- **Aggregation**: Retrieve metrics and analytical data from indices.

## Configuration

### Environment Variables

| Variable | Description | Required |
| --- | --- | --- |
| `ELASTICSEARCH_URL` | Elasticsearch cluster URL. | Yes |
| `ELASTICSEARCH_API_KEY` | Optional API Key for authentication. | No |

## Usage in Kaigents

```yaml
spec:
  allowedTools:
    - elasticsearch/*
```
