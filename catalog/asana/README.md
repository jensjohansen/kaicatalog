# Asana MCP Server

The Asana MCP Server provides access to Asana tasks, projects, and workspaces.

## Features

- **Task Management**: Create, list, and update Asana tasks.
- **Project Tracking**: Access project metadata and section details.

## Configuration

### Prerequisites

1.  **Personal Access Token**: Create an Asana PAT from the Developer Console.

### Environment Variables

| Variable | Description | Required |
| --- | --- | --- |
| `ASANA_PAT` | Your Asana Personal Access Token. | Yes |

## Usage in Kaigents

```yaml
spec:
  allowedTools:
    - asana/*
```
