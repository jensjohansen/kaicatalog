# Filesystem MCP Server

The Filesystem MCP Server allows AI agents to read and write files on the local or mounted filesystem.

## Features

- **File Operations**: Read, write, and list files.
- **Directory Management**: Create and manage directory structures.

## Configuration

### Prerequisites

1.  **Access Permissions**: Ensure the service has read/write permissions to the target directories.

### Environment Variables

| Variable | Description | Required |
| --- | --- | --- |
| `ALLOWED_DIRECTORIES` | Comma-separated list of directories the agent can access. | Yes |

## Usage in Kaigents

```yaml
spec:
  allowedTools:
    - filesystem/*
```
