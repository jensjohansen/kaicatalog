# Kubernetes MCP Server

The Kubernetes MCP Server provides AI agents with the ability to manage in-cluster resources like Pods, Deployments, and Services.

## Features

- **Resource Discovery**: List pods and other objects across namespaces.
- **Log Retrieval**: Fetch logs from running containers.
- **Orchestration**: Apply or delete Kubernetes manifests.

## Configuration

### Prerequisites

1.  **RBAC**: The server requires a ServiceAccount with appropriate permissions in the cluster.
2.  **In-Cluster Access**: This server is designed to run within the Kubernetes cluster.

### Usage in Kaigents

```yaml
spec:
  allowedTools:
    - kubernetes/*
```
