# Jira MCP Server

The Jira MCP Server allows AI agents to manage projects, issues, and sprints in Atlassian Jira.

## Features

- **Issue Tracking**: Create, list, and update Jira issues.
- **Project Exploration**: Access project metadata and board information.

## Configuration

### Prerequisites

1.  **API Token**: Generate an Atlassian API Token from your account settings.

### Environment Variables

| Variable | Description | Required |
| --- | --- | --- |
| `JIRA_HOST` | Your Jira instance URL (e.g., `your-domain.atlassian.net`). | Yes |
| `JIRA_EMAIL` | Your Atlassian account email. | Yes |
| `JIRA_API_TOKEN` | Your Atlassian API Token. | Yes |

## Usage in Kaigents

```yaml
spec:
  allowedTools:
    - jira/*
```
