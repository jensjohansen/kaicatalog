# AWS MCP Server

The AWS MCP Server allows AI agents to interact with Amazon Web Services resources, including S3 buckets, EC2 instances, Lambda functions, and RDS clusters.

## Features

- **List S3 Buckets**: View all S3 buckets in the account.
- **Manage EC2**: List and monitor EC2 instance statuses.
- **Invoke Lambda**: Directly execute AWS Lambda functions.
- **RDS Discovery**: Describe RDS database clusters and instances.

## Configuration

This server requires AWS credentials with appropriate permissions.

### Prerequisites

1.  **AWS IAM User/Role**: Create an IAM user or role with permissions for the services you want the agent to access.
2.  **Access Keys**: Obtain an `AWS_ACCESS_KEY_ID` and `AWS_SECRET_ACCESS_KEY`.

### Environment Variables

| Variable | Description | Required |
| --- | --- | --- |
| `AWS_ACCESS_KEY_ID` | Your AWS Access Key ID. | Yes |
| `AWS_SECRET_ACCESS_KEY` | Your AWS Secret Access Key. | Yes |
| `AWS_REGION` | The AWS region (e.g., `us-east-1`). | Yes |

## Usage in Kaigents

To use this tool in an agent, add it to the `allowedTools` list in your Agent CRD:

```yaml
spec:
  allowedTools:
    - aws/*
```
