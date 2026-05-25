# Docker MCP Server

The Docker MCP Server allows AI agents to manage local or remote Docker environments, including containers, images, and volumes.

## Features

- **Container Control**: List, start, stop, and retrieve logs for containers.
- **Image Management**: List and manage Docker images.
- **Resource Discovery**: Inspect Docker volumes and networks.

## Configuration

### Prerequisites

1.  **Docker Socket**: The server requires access to the Docker socket (`/var/run/docker.sock`).
2.  **Permissions**: Ensure the container has the necessary permissions to interact with the socket.

### Environment Variables

Typically, this server uses the standard `DOCKER_HOST` environment variable if not using the local socket.

## Usage in Kaigents

```yaml
spec:
  allowedTools:
    - docker/*
```
