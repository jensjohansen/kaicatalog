# Snowflake MCP Server

The Snowflake MCP Server provides access to Snowflake data warehouses.

## Features

- **Data Querying**: Execute SQL queries against Snowflake tables and views.
- **Metadata Inspection**: List databases, schemas, and tables.

## Configuration

### Environment Variables

| Variable | Description | Required |
| --- | --- | --- |
| `SNOWFLAKE_ACCOUNT` | Your Snowflake account identifier. | Yes |
| `SNOWFLAKE_USER` | Snowflake username. | Yes |
| `SNOWFLAKE_PASSWORD` | Snowflake password. | Yes |
| `SNOWFLAKE_WAREHOUSE` | Default warehouse to use. | Yes |

## Usage in Kaigents

```yaml
spec:
  allowedTools:
    - snowflake/*
```
