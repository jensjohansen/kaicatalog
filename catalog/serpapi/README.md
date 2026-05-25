# SerpApi MCP Server

The SerpApi MCP Server provides AI agents with access to search results from multiple search engines (Google, Bing, Yahoo, etc.).

## Features

- **Search Aggregation**: Access structured search data from various providers.
- **Engine Support**: Specify different search engines and parameters.

## Configuration

### Prerequisites

1.  **API Key**: Register and obtain an API Key from SerpApi.

### Environment Variables

| Variable | Description | Required |
| --- | --- | --- |
| `SERPAPI_API_KEY` | Your SerpApi API Key. | Yes |

## Usage in Kaigents

```yaml
spec:
  allowedTools:
    - serpapi/*
```
