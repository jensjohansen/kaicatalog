# Google Cloud Platform (GCP) MCP Server

The GCP MCP Server allows AI agents to manage resources in Google Cloud, including Compute Engine instances, Cloud Storage buckets, and GKE clusters.

## Features

- **Compute Engine**: List and monitor VM instances.
- **Cloud Storage**: List and manage storage buckets.
- **Kubernetes (GKE)**: List and monitor GKE clusters.

## Configuration

### Prerequisites

1.  **Service Account**: Create a GCP Service Account with the required IAM roles.
2.  **Key File**: Download the Service Account JSON key file.

### Environment Variables

| Variable | Description | Required |
| --- | --- | --- |
| `GOOGLE_APPLICATION_CREDENTIALS` | Path to the service account JSON key file. | Yes |
| `GCP_PROJECT_ID` | Your GCP Project ID. | Yes |

## Usage in Kaigents

```yaml
spec:
  allowedTools:
    - gcp/*
```
