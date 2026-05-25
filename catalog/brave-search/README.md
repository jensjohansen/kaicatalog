# Brave Search MCP Server

The Brave Search MCP Server allows AI agents to perform web searches using the Brave Search API.

## Features

- **Web Search**: Execute general web searches for information gathering.
- **Local Search**: Search for local businesses and places.

## Configuration

### Prerequisites

1.  **API Key**: Obtain a Brave Search API Key from the Brave Developer Portal.

### Environment Variables

| Variable | Description | Required |
| --- | --- | --- |
| `BRAVE_API_KEY` | Your Brave Search API Key. | Yes |

## Usage in Kaigents

```yaml
spec:
  allowedTools:
    - brave-search/*
```
