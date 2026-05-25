# Slack MCP Server

The Slack MCP Server allows AI agents to read from and post to Slack channels.

## Features

- **Messaging**: Send messages and replies to channels.
- **Channel History**: Retrieve channel history and thread information.

## Configuration

### Prerequisites

1.  **Slack App**: Create a Slack App in your workspace.
2.  **Scopes**: Add `chat:write`, `channels:read`, `channels:history`, `groups:read`, `groups:history` scopes.
3.  **Bot Token**: Install the app to your workspace and obtain the Bot User OAuth Token.

### Environment Variables

| Variable | Description | Required |
| --- | --- | --- |
| `SLACK_BOT_TOKEN` | Your Slack Bot User OAuth Token. | Yes |

## Usage in Kaigents

```yaml
spec:
  allowedTools:
    - slack/*
```
