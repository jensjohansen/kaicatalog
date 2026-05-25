# Notion MCP Server

The Notion MCP Server enables AI agents to interact with Notion databases, pages, and blocks.

## Features

- **Content Retrieval**: Read and list Notion pages and databases.
- **Search**: Perform full-text search across authorized Notion content.

## Configuration

### Prerequisites

1.  **Integration Token**: Create a Notion integration and obtain an Internal Integration Token.
2.  **Access Permissions**: Ensure the integration has access to the relevant databases/pages.

### Environment Variables

| Variable | Description | Required |
| --- | --- | --- |
| `NOTION_API_KEY` | Your Notion Integration Token. | Yes |

## Usage in Kaigents

```yaml
spec:
  allowedTools:
    - notion/*
```
