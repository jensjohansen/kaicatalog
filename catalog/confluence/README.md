# Confluence MCP Server

The Confluence MCP Server enables AI agents to read and manage documentation in Atlassian Confluence.

## Features

- **Content Access**: Search and read Confluence pages and spaces.
- **Organization**: List spaces and page hierarchies.

## Configuration

### Prerequisites

1.  **API Token**: Generate an Atlassian API Token from your account settings.

### Environment Variables

| Variable | Description | Required |
| --- | --- | --- |
| `CONFLUENCE_HOST` | Your Confluence instance URL. | Yes |
| `CONFLUENCE_EMAIL` | Your Atlassian account email. | Yes |
| `CONFLUENCE_API_TOKEN` | Your Atlassian API Token. | Yes |

## Usage in Kaigents

```yaml
spec:
  allowedTools:
    - confluence/*
```
