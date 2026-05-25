# Azure MCP Server

The Azure MCP Server enables AI agents to manage Microsoft Azure resources, including resource groups, virtual machines, and storage accounts.

## Features

- **Resource Groups**: List and manage Azure resource groups.
- **VM Management**: Check the status and manage Azure Virtual Machines.
- **Storage**: List and interact with Azure Storage Accounts.

## Configuration

This server requires an Azure Service Principal with appropriate permissions.

### Prerequisites

1.  **Service Principal**: Create an Azure Service Principal (App Registration).
2.  **Credentials**: Obtain the `AZURE_CLIENT_ID`, `AZURE_CLIENT_SECRET`, and `AZURE_TENANT_ID`.
3.  **Subscription**: Provide your `AZURE_SUBSCRIPTION_ID`.

### Environment Variables

| Variable | Description | Required |
| --- | --- | --- |
| `AZURE_CLIENT_ID` | The Client ID of your service principal. | Yes |
| `AZURE_CLIENT_SECRET` | The Secret of your service principal. | Yes |
| `AZURE_TENANT_ID` | Your Azure Tenant ID. | Yes |
| `AZURE_SUBSCRIPTION_ID` | Your Azure Subscription ID. | Yes |

## Usage in Kaigents

```yaml
spec:
  allowedTools:
    - azure/*
```
