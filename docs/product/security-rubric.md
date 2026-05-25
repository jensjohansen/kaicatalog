# KaiCatalog: Security Review Rubric

Every catalog entry must undergo a security review before being marked as `reviewed`.

## 1. Licensing & Posture
- [ ] Upstream license is identified and permissive (MIT, Apache-2.0, BSD).
- [ ] Posture classification is correct (`redistribute`, `integrate-only`).
- [ ] No "excluded" licenses (e.g., non-commercial only, highly restrictive copyleft without attribution).

## 2. Credential Security
- [ ] No hardcoded credentials in `kmcp-manifest.yaml`.
- [ ] All credentials use Kubernetes `secretKeyRef` or `env` injection.
- [ ] Verified that upstream code does not log secrets to stdout/stderr.

## 3. Network Hygiene
- [ ] Outbound domains are explicitly declared in `networkAccess`.
- [ ] Verified that the server does not beacon to unexpected third-party analytics or telemetry endpoints.

## 4. Supply Chain Trust
- [ ] Upstream repository is reputable and active.
- [ ] No known CVEs or supply chain red flags in the specific version pinned.

## 5. Functional Integrity
- [ ] KMCP manifest is valid YAML.
- [ ] Placeholders `{{ namespace }}` and `{{ secretName }}` are correctly implemented.
