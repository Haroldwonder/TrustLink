# Implementation Guide for Issues #1879 and #1881

This document provides step-by-step instructions for completing the remaining TrustLink release and security infrastructure fixes.

## Issue #1879: Security Contact Process Improvement

### Current Problem
- `.well-known/security.txt` instructs reporters to create a new issue titled "Security contact request" when private vulnerability reporting is unavailable
- Private vulnerability reporting is currently disabled
- This creates duplicate issues in the tracker

### Recommended Solution

#### Step 1: Create a Pinned Security Contact Issue
1. Go to GitHub Issues: https://github.com/Haroldwonder/TrustLink/issues
2. Create a new issue with:
   - Title: "🔒 Security Vulnerability Report - Contact Form"
   - Body:
     ```markdown
     # Security Vulnerability Reporting
     
     This is the official security contact form for TrustLink. 
     
     **Please do not describe the vulnerability details in this issue.**
     
     Instead, use this issue to request a private security advisory form:
     1. Comment on this issue requesting access to report a vulnerability
     2. We will create a private security advisory for you
     
     **Private vulnerability reporting will be fully enabled soon.**
     
     In the meantime, please:
     - Comment on this issue with your GitHub handle or email
     - We will respond within 24 hours with a private advisory link
     
     Thank you for helping keep TrustLink secure.
     ```
3. Pin this issue (GitHub issue settings → Pin to this repository)
4. Note the issue number for step 2

#### Step 2: Update .well-known/security.txt
Replace the current content with:
```
Contact: https://github.com/Haroldwonder/TrustLink/issues/{PINNED_ISSUE_NUMBER}
Expires: 2027-12-31T23:59:00.000Z
Preferred-Languages: en
Canonical: https://github.com/Haroldwonder/TrustLink/blob/main/.well-known/security.txt
Policy: https://github.com/Haroldwonder/TrustLink/blob/main/SECURITY.md
# Private vulnerability reporting is in progress and will be enabled soon.
```

#### Step 3: Update SECURITY.md
Add a new section at the top:
```markdown
# Security Policy

## Reporting a Vulnerability

**Private vulnerability reporting is currently in development.**

### Temporary Contact Process (Until private reporting is enabled)
1. Create a comment on our [security contact issue](https://github.com/Haroldwonder/TrustLink/issues/{PINNED_ISSUE_NUMBER})
2. Request a private security advisory
3. We will respond within 24 hours with a private advisory form
4. Use the private form to report vulnerability details

### Responsible Disclosure
- Do not publicly discuss unpatched vulnerabilities
- Do not create public issues for security vulnerabilities
- Do not email non-existent security@trustlink.io addresses

[Rest of existing SECURITY.md content...]
```

#### Step 4: Create GitHub Issue Template (Optional, for future)
Create `.github/ISSUE_TEMPLATE/security-report.yml`:
```yaml
name: Security Vulnerability Report
description: Report a security vulnerability
labels: ["security"]
body:
  - type: markdown
    attributes:
      value: |
        ⚠️ **DO NOT DESCRIBE THE VULNERABILITY HERE**
        
        Please use our [security contact form](https://github.com/Haroldwonder/TrustLink/issues/{PINNED_ISSUE_NUMBER}) instead.
        
        When private vulnerability reporting is enabled, you'll be able to report privately via the security advisories tab above.
```

### Commit Message
```
docs: improve security contact process (issue #1879)

- Replace confusing fallback instruction with stable security contact issue
- Update SECURITY.md with clear vulnerability reporting process
- Add private reporting timeline documentation
- Prevents duplicate "Security contact request" issues
```

---

## Issue #1881: Configure release-please for All Packages

### Current Problem
- release-please-config.json only manages the root Rust package "."
- Multiple npm/python/rust packages in the monorepo never get version bumped:
  - `sdk/typescript` (@trustlink/sdk) - v0.1.0
  - `bindings/typescript` (@trustlink/contract) - v0.1.0
  - `sdk/react` (@trustlink/react) - v0.1.0
  - `indexer` - v1.0.0
- Published package versions drift from contract version

### Solution

#### Step 1: Update release-please-config.json

Replace the entire file with:
```json
{
  "packages": {
    ".": {
      "changelog-path": "CHANGELOG.md",
      "release-type": "rust",
      "bump-minor-pre-major": false,
      "bump-patch-for-minor-pre-major": false,
      "prerelease": false
    },
    "sdk/typescript": {
      "changelog-path": "sdk/typescript/CHANGELOG.md",
      "release-type": "node",
      "version-file": "sdk/typescript/package.json",
      "package-name": "@trustlink/sdk",
      "bump-minor-pre-major": false,
      "bump-patch-for-minor-pre-major": false,
      "prerelease": false
    },
    "bindings/typescript": {
      "changelog-path": "bindings/typescript/CHANGELOG.md",
      "release-type": "node",
      "version-file": "bindings/typescript/package.json",
      "package-name": "@trustlink/contract",
      "bump-minor-pre-major": false,
      "bump-patch-for-minor-pre-major": false,
      "prerelease": false
    },
    "sdk/react": {
      "changelog-path": "sdk/react/CHANGELOG.md",
      "release-type": "node",
      "version-file": "sdk/react/package.json",
      "package-name": "@trustlink/react",
      "bump-minor-pre-major": false,
      "bump-patch-for-minor-pre-major": false,
      "prerelease": false
    },
    "indexer": {
      "changelog-path": "indexer/CHANGELOG.md",
      "release-type": "node",
      "version-file": "indexer/package.json",
      "package-name": "trustlink-indexer",
      "bump-minor-pre-major": false,
      "bump-patch-for-minor-pre-major": false,
      "prerelease": false
    },
    "bindings/python": {
      "changelog-path": "bindings/python/CHANGELOG.md",
      "release-type": "python",
      "version-file": "bindings/python/setup.py",
      "bump-minor-pre-major": false,
      "bump-patch-for-minor-pre-major": false,
      "prerelease": false
    },
    "bindings/rust": {
      "changelog-path": "bindings/rust/CHANGELOG.md",
      "release-type": "rust",
      "bump-minor-pre-major": false,
      "bump-patch-for-minor-pre-major": false,
      "prerelease": false
    }
  },
  "changelog-sections": [
    {
      "type": "feat",
      "section": "Features",
      "hidden": false
    },
    {
      "type": "fix",
      "section": "Bug Fixes",
      "hidden": false
    },
    {
      "type": "perf",
      "section": "Performance",
      "hidden": false
    },
    {
      "type": "docs",
      "section": "Documentation",
      "hidden": false
    },
    {
      "type": "refactor",
      "section": "Refactoring",
      "hidden": false
    },
    {
      "type": "test",
      "section": "Tests",
      "hidden": true
    },
    {
      "type": "chore",
      "section": "Miscellaneous",
      "hidden": true
    }
  ],
  "version-file": "Cargo.toml",
  "version-file-type": "toml"
}
```

#### Step 2: Update .release-please-manifest.json

Replace with:
```json
{
  ".": "0.1.0",
  "sdk/typescript": "0.1.0",
  "bindings/typescript": "0.1.0",
  "sdk/react": "0.1.0",
  "indexer": "1.0.0",
  "bindings/python": "0.1.0",
  "bindings/rust": "0.1.0"
}
```

#### Step 3: Create CHANGELOG.md files for each package

Create starter CHANGELOG.md files in:

**sdk/typescript/CHANGELOG.md**
```markdown
# Changelog - @trustlink/sdk

All notable changes to this project will be documented in this file.

The format is based on [Keep a Changelog](https://keepachangelog.com/en/1.0.0/),
and this project adheres to [Semantic Versioning](https://semver.org/spec/v2.0.0.html).

## [0.1.0] - 2024-01-XX

### Initial Release
- Initial release of @trustlink/sdk
- Full TypeScript SDK for TrustLink contract
- Complete API client implementation
```

Repeat for:
- **bindings/typescript/CHANGELOG.md**
- **sdk/react/CHANGELOG.md**
- **bindings/python/CHANGELOG.md**
- **bindings/rust/CHANGELOG.md**
- **indexer/CHANGELOG.md** (note: starts at 1.0.0)

#### Step 4: Update RELEASE.md documentation

Add a new section to `RELEASE.md`:

```markdown
## Monorepo Package Versioning (Release-Please)

TrustLink is a monorepo with multiple published packages. Release-Please automatically manages version bumps for each package.

### Packages Managed by Release-Please

| Package | Type | Current Version | Location |
|---------|------|-----------------|----------|
| trustlink-contract | Rust | 0.1.0 | `.` (root) |
| @trustlink/sdk | Node | 0.1.0 | `sdk/typescript` |
| @trustlink/contract | Node | 0.1.0 | `bindings/typescript` |
| @trustlink/react | Node | 0.1.0 | `sdk/react` |
| trustlink-indexer | Node | 1.0.0 | `indexer` |
| trustlink-bindings (Python) | Python | 0.1.0 | `bindings/python` |
| trustlink-bindings (Rust) | Rust | 0.1.0 | `bindings/rust` |

### Versioning Strategy

- **Main contract (Rust root crate)**: Follows semantic versioning from 0.1.0
- **SDK packages**: Follow contract version (SDK v0.X.Y tracks contract v0.X.Y)
- **Bindings**: Each binding package follows its own semantic version
- **Indexer**: Currently at v1.0.0, follows its own versioning track

### Release Workflow

1. Maintainer creates conventional commits (feat:, fix:, etc.)
2. Release-Please detects commits to main branch
3. For each changed package:
   - Bumps version (major/minor/patch)
   - Updates CHANGELOG.md
   - Creates GitHub Release
   - Publishes to respective registries (npm, PyPI, crates.io)

### Manual Release Process (If Needed)

To manually release a specific package:

```bash
# Update version manually in respective package.json or Cargo.toml
# Commit and push
# Release-Please will automatically create a release for changed packages
```

### Monorepo Design Notes

- Each package has its own CHANGELOG.md
- Root Cargo.toml version drives contract releases
- SDK packages intentionally version-locked to contract
- Indexer can be released independently
```

#### Step 5: Verify Configuration Locally (Optional)

Test the config is valid JSON:
```bash
# In repo root
npm install -g @release-please/cli
release-please config validate
```

### Commit Message

```
chore: configure release-please for monorepo packages (issue #1881)

Add multiple packages to release-please configuration:
- sdk/typescript (@trustlink/sdk)
- bindings/typescript (@trustlink/contract)
- sdk/react (@trustlink/react)
- indexer (trustlink-indexer)
- bindings/python
- bindings/rust

This enables automatic version bumping and release management for all
npm, Python, and Rust packages in the monorepo, preventing version drift.

Also:
- Update RELEASE.md with versioning strategy and package table
- Create starter CHANGELOG.md files for each package
- Seed .release-please-manifest.json with current versions
```

---

## Implementation Checklist

### Issue #1879 (Security Contact)
- [ ] Create pinned security contact GitHub issue
- [ ] Get pinned issue number
- [ ] Update .well-known/security.txt with issue link
- [ ] Update SECURITY.md with new reporting process
- [ ] (Optional) Create .github/ISSUE_TEMPLATE/security-report.yml
- [ ] Test that security.txt is accessible
- [ ] Create PR and merge

### Issue #1881 (Release-Please Monorepo)
- [ ] Update release-please-config.json
- [ ] Update .release-please-manifest.json
- [ ] Create CHANGELOG.md files for each package
- [ ] Update RELEASE.md documentation
- [ ] Validate JSON config: `release-please config validate`
- [ ] Test locally if possible
- [ ] Create PR and merge
- [ ] Verify next release creates per-package releases

---

## Questions & Decisions Needed

### For Issue #1879
1. Should temporary contact be a pinned issue or a GitHub Discussion?
2. When will private vulnerability reporting be enabled?
3. Should security-report.yml issue template be created now or later?

### For Issue #1881
1. Should indexer version reset to 0.1.0 (aligning with other packages) or stay at 1.0.0?
   - **Recommendation**: Keep at 1.0.0 to indicate maturity, document choice
2. Should Python bindings be released to PyPI automatically?
3. Should Rust bindings be released to crates.io automatically?

---

## References

- [Release-Please Documentation](https://github.com/googleapis/release-please)
- [RFC 2142 - Mailbox Names for Common Services](https://tools.ietf.org/html/rfc2142) - for security contacts
- [GitHub Security Advisories](https://docs.github.com/en/code-security/security-advisories)
