# Intercom MCP Server

The Intercom MCP Server enables AI agents to manage customer conversations and data in Intercom.

## Features

- **Conversation Management**: List and reply to customer conversations.
- **Data Access**: Search for customer profiles and attributes.

## Configuration

### Prerequisites

1.  **Access Token**: Create an Intercom app and obtain an Access Token.

### Environment Variables

| Variable | Description | Required |
| --- | --- | --- |
| `INTERCOM_ACCESS_TOKEN` | Your Intercom Access Token. | Yes |

## Usage in Kaigents

```yaml
spec:
  allowedTools:
    - intercom/*
```
