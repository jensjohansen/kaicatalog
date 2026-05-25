# GitHub MCP Server

The GitHub MCP Server enables AI agents to interact with GitHub repositories, pull requests, and issues.

## Features

- **Code Review**: Read files, list pull requests, and manage issues.
- **Automation**: Perform automated code tasks within repositories.

## Configuration

### Prerequisites

1.  **Personal Access Token**: Create a GitHub PAT with `repo` scope.

### Environment Variables

| Variable | Description | Required |
| --- | --- | --- |
| `GITHUB_TOKEN` | Your GitHub PAT. | Yes |

## Usage in Kaigents

```yaml
spec:
  allowedTools:
    - github/*
```
