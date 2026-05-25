#!/bin/bash
# KaiCatalog Mirroring Script
# Used to bundle the catalog for air-gapped deployments.

set -e

CATALOG_DIR="../catalog"
BUNDLE_NAME="kaicatalog-bundle-$(date +%Y%m%d).tar.gz"
PULL_IMAGES=false

# Check for --images flag
if [[ "$1" == "--images" ]]; then
    PULL_IMAGES=true
fi

echo "📦 Bundling KaiCatalog for air-gapped deployment..."

if [ ! -d "$CATALOG_DIR" ]; then
    echo "❌ Error: Catalog directory $CATALOG_DIR not found."
    exit 1
fi

if [ "$PULL_IMAGES" = true ]; then
    echo "🐳 Pre-fetching container images..."
    # Extract images from kmcp-manifest.yaml files
    IMAGES=$(grep -r "image:" "$CATALOG_DIR" | awk '{print $NF}' | sort -u)
    for img in $IMAGES; do
        echo "  - Pulling $img..."
        docker pull "$img" || echo "    ⚠️ Warning: Failed to pull $img"
    done
    echo "✅ Image pre-fetch complete."
fi

# Create tarball of the catalog
tar -czf "$BUNDLE_NAME" -C "$(dirname "$CATALOG_DIR")" "$(basename "$CATALOG_DIR")"

echo "✅ Bundle created: $BUNDLE_NAME"
echo "🚀 To deploy in air-gapped environment:"
echo "1. Copy $BUNDLE_NAME to the target machine."
echo "2. Extract: tar -xzf $BUNDLE_NAME -C /path/to/kaicatalog/"
echo "3. Ensure KaiCatalog service is configured to load from that path."
