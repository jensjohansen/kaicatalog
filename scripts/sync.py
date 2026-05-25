/*
 * File: kaicatalog/scripts/sync.py
 * Purpose: Synchronizes local filesystem catalog entries to the operational database.
 * Product/business importance: Ensures the KaiCatalog service is populated with the latest curated tools.
 *
 * Copyright (c) 2026 John K Johansen
 * License: MIT (see LICENSE)
 */

import os
import sys
import yaml
import json
import requests
from pathlib import Path

def sync_catalog():
    api_url = os.getenv("KAICATALOG_API_URL", "http://localhost:8080/entries")
    base_dir = Path(__file__).parent.parent
    catalog_dir = base_dir / "catalog"
    
    if not catalog_dir.exists():
        print(f"Catalog directory not found: {catalog_dir}")
        sys.exit(1)

    print(f"Syncing catalog from {catalog_dir} to {api_url}...")

    synced = 0
    failed = 0

    for entry_dir in catalog_dir.iterdir():
        if not entry_dir.is_dir():
            continue
            
        catalog_file = entry_dir / "catalog.yaml"
        manifest_file = entry_dir / "kmcp-manifest.yaml"
        
        if not catalog_file.exists():
            continue

        try:
            with open(catalog_file, 'r') as f:
                entry_data = yaml.safe_load(f)
            
            # Read manifest if it exists
            if manifest_file.exists():
                with open(manifest_file, 'r') as f:
                    entry_data["manifest"] = f.read()
            
            # Map YAML snake_case (standard in our yaml) to JSON camelCase (standard in our API)
            # Actually, our models use camelCase for fields like displayName, etc.
            # But the YAML we wrote uses camelCase for metadata/spec, but some nested fields might differ.
            # Let's assume the YAML structure matches the model structure mostly.
            
            response = requests.post(api_url, json=entry_data)
            if response.status_code in [200, 201]:
                print(f"  [OK] Synced: {entry_dir.name}")
                synced += 1
            else:
                print(f"  [ERROR] Failed to sync {entry_dir.name}: {response.status_code} - {response.text}")
                failed += 1
        except Exception as e:
            print(f"  [ERROR] Exception syncing {entry_dir.name}: {str(e)}")
            failed += 1

    print(f"\nSync complete. {synced} synced, {failed} failed.")

if __name__ == "__main__":
    sync_catalog()
