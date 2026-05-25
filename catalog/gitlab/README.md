# GitLab MCP Server

The GitLab MCP Server provides access to GitLab projects, merge requests, and issues.

## Features

- **Project Access**: List projects, read files, and manage issues.
- **CI/CD Integration**: Interact with GitLab pipelines and merge requests.

## Configuration

### Prerequisites

1.  **Personal Access Token**: Create a GitLab PAT with `api` scope.

### Environment Variables

| Variable | Description | Required |
| --- | --- | --- |
| `GITLAB_TOKEN` | Your GitLab PAT. | Yes |
| `GITLAB_URL` | Optional GitLab instance URL (defaults to gitlab.com). | No |

## Usage in Kaigents

```yaml
spec:
  allowedTools:
    - gitlab/*
```
