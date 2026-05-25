# Trello MCP Server

The Trello MCP Server allows AI agents to manage boards, lists, and cards in Trello.

## Features

- **Board Management**: List and search boards.
- **Card Operations**: Create, move, and update Trello cards and comments.

## Configuration

### Prerequisites

1.  **API Key & Token**: Obtain your Trello API Key and Token from the Trello Power-Up Admin Portal.

### Environment Variables

| Variable | Description | Required |
| --- | --- | --- |
| `TRELLO_API_KEY` | Your Trello API Key. | Yes |
| `TRELLO_TOKEN` | Your Trello API Token. | Yes |

## Usage in Kaigents

```yaml
spec:
  allowedTools:
    - trello/*
```
