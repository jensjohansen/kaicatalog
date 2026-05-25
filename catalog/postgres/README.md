# PostgreSQL MCP Server

The PostgreSQL MCP Server enables AI agents to query and manage PostgreSQL databases.

## Features

- **Schema Inspection**: Read database schemas and table structures.
- **SQL Execution**: Execute SELECT queries and basic data management.

## Configuration

### Environment Variables

| Variable | Description | Required |
| --- | --- | --- |
| `POSTGRES_URL` | PostgreSQL connection string (e.g., `postgresql://user:pass@host:port/db`). | Yes |

## Usage in Kaigents

```yaml
spec:
  allowedTools:
    - postgres/*
```
