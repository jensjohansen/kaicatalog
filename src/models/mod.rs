/*
 * File: kaicatalog/src/models/mod.rs
 * Purpose: Defines the data models for the KaiCatalog service.
 * Product/business importance: Ensures consistent representation of MCP tool metadata across the ecosystem.
 *
 * Copyright (c) 2026 John K Johansen
 * License: MIT (see LICENSE)
 */

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Metadata {
    pub name: String,
    pub version: String,
    pub catalog_version: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Upstream {
    pub repository: String,
    pub upstream_version: String,
    pub license: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct KaigentsPosture {
    pub classification: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub classification_reason: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Security {
    pub review_status: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub review_date: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub review_notes: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub credential_handling: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub network_access: Option<Vec<String>>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Tools {
    pub count: i32,
    pub names: Vec<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ConfigItem {
    pub name: String,
    pub description: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub default: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Configuration {
    pub required_secrets: Vec<ConfigItem>,
    pub optional_secrets: Vec<ConfigItem>,
    pub required_config: Vec<ConfigItem>,
    pub optional_config: Vec<ConfigItem>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Spec {
    pub display_name: String,
    pub description: String,
    pub category: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub tags: Option<Vec<String>>,
    pub runtime_posture: String,
    pub upstream: Upstream,
    pub kaigents_posture: KaigentsPosture,
    pub security: Security,
    pub tools: Tools,
    pub configuration: Configuration,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct McpCatalogEntry {
    #[serde(rename = "id", skip_serializing_if = "Option::is_none")]
    pub id: Option<String>,
    pub api_version: String,
    pub kind: String,
    pub metadata: Metadata,
    pub spec: Spec,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub manifest: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SecurityScanResult {
    pub issues: Vec<String>,
    pub passed: bool,
}

impl McpCatalogEntry {
    pub fn scan_security(&self) -> SecurityScanResult {
        let mut issues = Vec::new();

        // 1. Check Manifest for risky settings
        if let Some(ref manifest) = self.manifest {
            if manifest.contains("privileged: true") {
                issues.push("Privileged container detected in manifest".to_string());
            }
            if manifest.contains("hostNetwork: true") {
                issues.push("Host network access detected in manifest".to_string());
            }
        }

        // 2. Check Credential Handling
        if self.spec.security.credential_handling.as_deref().unwrap_or("") != "injected-secret" {
            if !self.spec.configuration.required_secrets.is_empty() {
                issues.push("Required secrets detected but credentialHandling is not 'injected-secret'".to_string());
            }
        }

        // 3. Network Access Declaration
        let network_access = self.spec.security.network_access.as_ref();
        if (network_access.is_none() || network_access.unwrap().is_empty()) 
            && self.spec.runtime_posture == "cloud-dependent" {
            issues.push("Entry is cloud-dependent but networkAccess list is empty".to_string());
        }

        SecurityScanResult {
            passed: issues.is_empty(),
            issues,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_security_scan_privileged() {
        let entry = McpCatalogEntry {
            id: Some("test".to_string()),
            api_version: "v1".to_string(),
            kind: "McpCatalogEntry".to_string(),
            metadata: Metadata {
                name: "test".to_string(),
                version: "1.0.0".to_string(),
                catalog_version: "1.0.0".to_string(),
            },
            spec: Spec {
                display_name: "Test".to_string(),
                description: "Test".to_string(),
                category: "test".to_string(),
                tags: None,
                runtime_posture: "local-only".to_string(),
                upstream: Upstream {
                    repository: "test".to_string(),
                    upstream_version: "1.0.0".to_string(),
                    license: "MIT".to_string(),
                },
                kaigents_posture: KaigentsPosture {
                    classification: "redistribute".to_string(),
                    classification_reason: None,
                },
                security: Security {
                    review_status: "reviewed".to_string(),
                    review_date: None,
                    review_notes: None,
                    credential_handling: Some("none".to_string()),
                    network_access: None,
                },
                tools: Tools {
                    count: 1,
                    names: vec!["test".to_string()],
                },
                configuration: Configuration {
                    required_secrets: vec![],
                    optional_secrets: vec![],
                    required_config: vec![],
                    optional_config: vec![],
                },
            },
            manifest: Some("privileged: true".to_string()),
        };

        let result = entry.scan_security();
        assert!(!result.passed);
        assert!(result.issues.contains(&"Privileged container detected in manifest".to_string()));
    }
}
