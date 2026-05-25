import os
import sys
import yaml
from pathlib import Path

def scan_catalog():
    base_dir = Path(__file__).parent.parent
    catalog_dir = base_dir / "catalog"
    
    issues = 0
    checked = 0
    
    print("🔍 Running KaiCatalog Security Scanner...")
    
    for entry_dir in catalog_dir.iterdir():
        if not entry_dir.is_dir():
            continue
            
        manifest_file = entry_dir / "kmcp-manifest.yaml"
        catalog_file = entry_dir / "catalog.yaml"
        
        if not manifest_file.exists() or not catalog_file.exists():
            continue

        print(f"Scanning: {entry_dir.name}...")
        
        # 1. Check for privileged containers
        with open(manifest_file, 'r') as f:
            content = f.read()
            if "privileged: true" in content:
                print(f"  [ALERT] Privileged container detected in {manifest_file}")
                issues += 1
            
            if "hostNetwork: true" in content:
                print(f"  [ALERT] Host network access detected in {manifest_file}")
                issues += 1

        # 2. Check for hardcoded secrets (basic heuristic)
        with open(catalog_file, 'r') as f:
            data = yaml.safe_load(f)
            # Ensure every required secret has a description and is classified as injected-secret
            if data.get('security', {}).get('credentialHandling') != 'injected-secret':
                if data.get('configuration', {}).get('requiredSecrets'):
                    print(f"  [WARN] Required secrets detected but credentialHandling is not 'injected-secret'")
                    issues += 1

        # 3. Network Access Declaration
        network_access = data.get('security', {}).get('networkAccess', [])
        if not network_access and data.get('spec', {}).get('runtimePosture') == 'cloud-dependent':
            print(f"  [WARN] Entry is cloud-dependent but networkAccess list is empty")
            issues += 1
            
        checked += 1

    print(f"\nScan complete. Found {issues} potential security issues across {checked} entries.")
    if issues > 0:
        sys.exit(1)

if __name__ == "__main__":
    scan_catalog()
