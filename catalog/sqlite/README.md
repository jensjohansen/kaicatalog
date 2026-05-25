# SQLite MCP Server

The SQLite MCP Server enables AI agents to query and manage SQLite databases.

## Features

- **Querying**: Execute SQL statements against local SQLite files.
- **Schema Discovery**: Inspect table structures and data.

## Configuration

### Environment Variables

| Variable | Description | Required |
| --- | --- | --- |
| `SQLITE_DB_PATH` | Path to the SQLite database file. | Yes |

## Usage in Kaigents

```yaml
spec:
  allowedTools:
    - sqlite/*
```
