# Salesforce MCP Server

The Salesforce MCP Server provides access to Salesforce CRM data.

## Features

- **Object Management**: Query and update standard and custom Salesforce objects (e.g., Leads, Accounts, Opportunities).
- **Search**: Search for records across the organization.

## Configuration

### Prerequisites

1.  **Connected App**: Create a Salesforce Connected App for OAuth authentication.
2.  **API Access**: Ensure the user has the necessary API permissions.

### Environment Variables

| Variable | Description | Required |
| --- | --- | --- |
| `SALESFORCE_INSTANCE_URL` | Your Salesforce instance URL. | Yes |
| `SALESFORCE_ACCESS_TOKEN` | A valid Salesforce access token. | Yes |

## Usage in Kaigents

```yaml
spec:
  allowedTools:
    - salesforce/*
```
