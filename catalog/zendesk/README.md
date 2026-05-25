# Zendesk MCP Server

The Zendesk MCP Server enables AI agents to manage customer support tickets.

## Features

- **Ticket Management**: Create, list, and update Zendesk tickets.
- **User Search**: Look up customer information and history.

## Configuration

### Environment Variables

| Variable | Description | Required |
| --- | --- | --- |
| `ZENDESK_SUBDOMAIN` | Your Zendesk subdomain. | Yes |
| `ZENDESK_EMAIL` | Admin or agent email address. | Yes |
| `ZENDESK_TOKEN` | Zendesk API Token. | Yes |

## Usage in Kaigents

```yaml
spec:
  allowedTools:
    - zendesk/*
```
