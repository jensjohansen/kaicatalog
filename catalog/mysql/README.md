# MySQL MCP Server

The MySQL MCP Server enables AI agents to query and manage MySQL/MariaDB databases.

## Features

- **Schema Discovery**: Inspect tables and column definitions.
- **SQL Queries**: Execute SQL statements for data retrieval and analysis.

## Configuration

### Environment Variables

| Variable | Description | Required |
| --- | --- | --- |
| `MYSQL_URL` | MySQL connection string (e.g., `mysql://user:pass@host:port/db`). | Yes |

## Usage in Kaigents

```yaml
spec:
  allowedTools:
    - mysql/*
```
