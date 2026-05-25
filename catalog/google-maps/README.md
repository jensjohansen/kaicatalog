# Google Maps MCP Server

The Google Maps MCP Server provides AI agents with location-aware intelligence using Google Maps Platform services.

## Features

- **Search**: Find places and locations.
- **Geocoding**: Convert between addresses and geographic coordinates.
- **Distance Matrix**: Calculate travel times and distances.

## Configuration

### Prerequisites

1.  **API Key**: Obtain a Google Maps API Key from the Google Cloud Console.

### Environment Variables

| Variable | Description | Required |
| --- | --- | --- |
| `GOOGLE_MAPS_API_KEY` | Your Google Maps API Key. | Yes |

## Usage in Kaigents

```yaml
spec:
  allowedTools:
    - google-maps/*
```
