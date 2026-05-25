import os
import sys
import yaml
import json
import jsonschema
from pathlib import Path

def validate_catalog():
    base_dir = Path(__file__).parent.parent
    schema_path = base_dir / "schemas" / "catalog-entry-v1.json"
    catalog_dir = base_dir / "catalog"
    
    with open(schema_path, 'r') as f:
        schema = json.load(f)
    
    errors = 0
    entries = 0
    
    for entry_dir in catalog_dir.iterdir():
        if not entry_dir.is_dir():
            continue
            
        catalog_file = entry_dir / "catalog.yaml"
        manifest_file = entry_dir / "kmcp-manifest.yaml"
        readme_file = entry_dir / "README.md"
        
        print(f"Validating entry: {entry_dir.name}...")
        
        # 1. Check required files
        for f in [catalog_file, manifest_file, readme_file]:
            if not f.exists():
                print(f"  [ERROR] Missing file: {f.name}")
                errors += 1
                
        if not catalog_file.exists():
            continue

        # 2. Validate catalog.yaml against schema
        try:
            with open(catalog_file, 'r') as f:
                data = yaml.safe_load(f)
            jsonschema.validate(instance=data, schema=schema)
            print(f"  [OK] catalog.yaml schema valid")
        except Exception as e:
            print(f"  [ERROR] catalog.yaml validation failed: {str(e)}")
            errors += 1

        # 3. Basic KMCP manifest check (ensure it's valid YAML)
        try:
            with open(manifest_file, 'r') as f:
                content = f.read()
                # Simple check for template placeholders
                if "{{" not in content:
                    print(f"  [WARNING] No template placeholders found in kmcp-manifest.yaml")
                yaml.safe_load(content.replace("{{", "").replace("}}", ""))
            print(f"  [OK] kmcp-manifest.yaml is valid YAML")
        except Exception as e:
            print(f"  [ERROR] kmcp-manifest.yaml is invalid YAML: {str(e)}")
            errors += 1
            
        entries += 1

    if errors > 0:
        print(f"\nValidation failed with {errors} errors across {entries} entries.")
        sys.exit(1)
    else:
        print(f"\nValidation successful! {entries} entries checked.")

if __name__ == "__main__":
    validate_catalog()
