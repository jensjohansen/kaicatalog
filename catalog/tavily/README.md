# Tavily MCP Server

The Tavily MCP Server provides AI agents with AI-optimized search results.

## Features

- **Contextual Search**: Retrieve search results optimized for LLM consumption.
- **Search Filters**: Apply filters for specific content types or sources.

## Configuration

### Prerequisites

1.  **API Key**: Obtain a Tavily API Key from the Tavily platform.

### Environment Variables

| Variable | Description | Required |
| --- | --- | --- |
| `TAVILY_API_KEY` | Your Tavily API Key. | Yes |

## Usage in Kaigents

```yaml
spec:
  allowedTools:
    - tavily/*
```
