# Linear MCP Server

The Linear MCP Server allows AI agents to manage Linear issues, projects, and cycles.

## Features

- **Issue Tracking**: Create, list, update, and search Linear issues.
- **Project Management**: Access project and cycle metadata.

## Configuration

### Prerequisites

1.  **API Key**: Obtain an API Key from your Linear settings.

### Environment Variables

| Variable | Description | Required |
| --- | --- | --- |
| `LINEAR_API_KEY` | Your Linear API Key. | Yes |

## Usage in Kaigents

```yaml
spec:
  allowedTools:
    - linear/*
```
