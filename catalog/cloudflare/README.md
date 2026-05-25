# Cloudflare MCP Server

The Cloudflare MCP Server allows AI agents to manage Cloudflare DNS zones, Workers, and KV storage.

## Features

- **DNS Management**: List zones and manage DNS records.
- **Workers**: List and monitor deployed Cloudflare Workers.
- **KV Storage**: Interact with Cloudflare Workers KV pairs.

## Configuration

### Prerequisites

1.  **API Token**: Create a Cloudflare API Token with appropriate permissions (e.g., DNS Edit, Workers Edit).

### Environment Variables

| Variable | Description | Required |
| --- | --- | --- |
| `CLOUDFLARE_API_TOKEN` | Your Cloudflare API Token. | Yes |

## Usage in Kaigents

```yaml
spec:
  allowedTools:
    - cloudflare/*
```
