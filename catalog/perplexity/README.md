# Perplexity MCP Server

The Perplexity MCP Server allows AI agents to perform research queries using the Perplexity API.

## Features

- **Knowledge Retrieval**: Access real-time information and citations.
- **Natural Language Search**: Execute complex research tasks through Perplexity.

## Configuration

### Prerequisites

1.  **API Key**: Obtain a Perplexity API Key from the Perplexity settings.

### Environment Variables

| Variable | Description | Required |
| --- | --- | --- |
| `PERPLEXITY_API_KEY` | Your Perplexity API Key. | Yes |

## Usage in Kaigents

```yaml
spec:
  allowedTools:
    - perplexity/*
```
