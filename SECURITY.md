# Security Policy

This document describes the security policy for `vesting-cliff-drip-stream`, including supported versions, how to report vulnerabilities responsibly, response expectations, and safe harbor protections.

## Supported Versions

| Version | Supported |
|---------|-----------|
| 1.x.x   | ✅ Actively supported |
| < 1.0   | ❌ Not supported |

> **Deployment Status:** This repository is currently a development / Stellar Testnet project and is **not** deployed on Stellar Mainnet with live user funds. There is currently **no funded monetary bug bounty program**; valid reports are gratefully acknowledged and patched promptly.

---

## Scope

The following components are **in scope** for vulnerability reports:

| Component | Location | Examples of in-scope issues |
|-----------|----------|-----------------------------|
| **Soroban Smart Contract** | `src/` | Auth bypass, arithmetic overflow, incorrect vesting/scaling math, vault drain, reentrancy |
| **Backend API** | `backend/` | Injection, broken auth, data exposure, insecure deserialization |
| **Frontend Application** | `frontend/` | XSS, CSRF, wallet/key handling flaws |
| **CI/CD & Infrastructure** | `.github/workflows/`, `terraform/`, `k8s/`, `helm/` | Secret exposure, supply-chain issues, privilege escalation |

### Out of Scope

- Vulnerabilities in upstream third-party dependencies that are already publicly known (please open a standard dependency update PR instead).
- Denial-of-service via high-volume RPC/API flooding.
- Social engineering, phishing, or attacks requiring physical access to a device.
- Theoretical reports without a reproducible proof of concept.
- Automated scanner output with no manual verification.
- Issues already documented under [Known Issues](#known-issues).

---

## Reporting a Vulnerability

**Please do NOT report security vulnerabilities through public GitHub issues or pull requests.**

### Preferred Channel — GitHub Private Security Advisory

Submit a confidential report directly on GitHub:

[→ Open a Private Security Advisory](https://github.com/AlienScroll78/vesting-cliff-drip-stream/security/advisories/new)

To help us triage quickly, please include:

1. **Affected component** (contract, backend, frontend, infra, CI) and commit hash / version.
2. **Vulnerability summary & impact** (what an attacker can achieve).
3. **Steps to reproduce** and a minimal **proof of concept** (e.g. a local Soroban test).
4. **Suggested fix** (optional, but appreciated).
5. **Disclosure status** (whether the issue has been disclosed elsewhere).

---

## Response Targets

| Milestone | Target |
|-----------|--------|
| **Acknowledgement** | Within **48 hours** |
| **Triage & severity assessment** | Within **5 business days** |
| **Patch — Critical / High** | Best-effort priority (target within **7–14 days**) |
| **Patch — Medium / Low** | Addressed in the next regular update |
| **Coordinated disclosure** | Agreed with reporter after a fix is published |

---

## Safe Harbor

We consider good-faith security research to be authorized activity and will not pursue legal action against researchers who:

- Report vulnerabilities privately before public disclosure.
- Test only against local environments or their own Testnet accounts.
- Do not access, modify, or exfiltrate other users' data or disrupt services.
- Give maintainers reasonable time to remediate before any public disclosure.

---

## Known Issues and Accepted Risks

| Issue | Rationale |
|-------|-----------|
| **On-chain rollback not possible after contract upgrade** | Soroban platform limitation; mitigated by upgrade procedures. |
| **TTL expiry of persistent storage entries** | Mitigated by automatic TTL bumps on reads/writes and permissionless `keeper_bump`. |
| **No global contract-wide pause** | By design; individual streams can be paused via `pause_stream`. |
| **Sponsor can cancel a stream before the cliff** | By design and documented in the contract API. |
| **Integer overflow boundary for extreme `rate × duration` values** | Checked arithmetic returns `DepositOverflow` (code 5) instead of silently wrapping. |
| **`drain_expired_stream` is permissionless** | Intentional cleanup mechanism callable only after `end_ledger + DRAIN_DELAY_LEDGERS`; funds always return to the original sponsor. |
