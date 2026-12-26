# Security Policy

## Supported Versions

| Version | Supported          |
| ------- | ------------------ |
| 1.4.x   | ✅ Yes             |
| 1.3.x   | ✅ Yes             |
| 1.2.x   | ✅ Yes             |
| < 1.2   | ❌ No              |

## Reporting a Vulnerability

**Please do NOT report security vulnerabilities via public GitHub issues.**

Instead, report them privately through:

1. **GitHub Security Advisories** (preferred): https://github.com/opiumpibble/pulse-optimizer/security/advisories/new
2. **Email**: 372625603+opiumpibble@users.noreply.github.com

### What to Include

- Description of the vulnerability
- Steps to reproduce
- Potential impact
- Affected versions
- Any suggested fix (optional)

## Response Timeline

- **Acknowledgment**: Within 48 hours
- **Initial Assessment**: Within 7 days
- **Fix Timeline**: Depends on severity
  - Critical: ASAP (within 7 days)
  - High: Within 14 days
  - Medium: Within 30 days
  - Low: Next release cycle

## Disclosure Policy

- Vulnerabilities will be disclosed publicly **after a fix is released**
- Credit will be given to the reporter (unless anonymity is requested)
- CVE will be requested for significant vulnerabilities

## Security Best Practices for Users

- Always download from official [GitHub Releases](https://github.com/opiumpibble/pulse-optimizer/releases)
- Verify file checksums when possible
- Run with minimal privileges (Admin only when prompted)
- Keep Pulse Optimizer updated
- Review registry changes before applying

## Scope

This policy covers:
- Pulse Optimizer application code
- Build pipeline (GitHub Actions)
- Dependencies (via Dependabot)

Out of scope:
- Windows OS vulnerabilities
- Third-party driver issues
- Hardware-specific problems