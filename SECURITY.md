# Security Policy

## Scope

This policy covers the **Poltergeist Ledger** Soroban smart contract and its test suite.

**In-Scope**:
- `anchor()` contract function and related storage operations
- Event emission and data integrity
- Input validation and error handling

**Out-of-Scope**:
- Frontend application security (see poltergeist-core repo)
- Indexer security (see poltergeist-astral repo)
- Network infrastructure or Stellar network security

## Reporting a Vulnerability

**Please do NOT open a public GitHub issue for security vulnerabilities.**

### Responsible Disclosure

1. **Email**: [@k-deejah](https://github.com/k-deejah) (Telegram: @kdeejah)
2. **GitHub Private Security Advisory**: 
   - Visit https://github.com/Poltergeist-Team/poltergeist-ledger/security/advisories
   - Click "Report a vulnerability" (private to maintainers only)

### What to Include

- **Title**: Brief description of the vulnerability
- **Description**: What was discovered and how to reproduce it
- **Impact**: Potential consequences (financial, operational, privacy)
- **Steps to Reproduce**: Clear reproduction steps
- **Suggested Fix**: If you have one (optional)

### Response Timeline

- **Response**: Within 72 hours
- **Patch**: Within 2 weeks (depends on severity)
- **Disclosure**: After patch is released and verified

## Audit Status

**Current Status**: ⚠️ **UNAUDITED** (v0.1.0)

- Testnet deployment live and functional
- Full test coverage (12 tests, 100% passing)
- Code review by core team completed
- **Formal security audit**: Pending (post-Wave approval)

### Testnet-Only Release

Do **NOT** use this contract on mainnet with significant funds until a formal audit is complete.

### Post-Audit Roadmap

1. ✅ Testnet launch and testing (complete)
2. ⏳ Drips Wave program entry (in progress)
3. ⏳ Security audit by third-party firm (planned for Q1 2026)
4. ⏳ Mainnet v1.0 release (after audit clearance)

## Known Limitations

| Item | Status | Mitigation |
|------|--------|-----------|
| Formal audit | Pending | Testnet-only deployment |
| TTL expiration handling | By-design | Indexers cache reports to database |
| Cross-contract calls | Not used | Standalone contract, no dependencies |
| Oracle dependencies | None | No external data feeds required |

## Responsible Contributors

The Poltergeist team maintains a **no-penalty** vulnerability disclosure policy:
- Researchers who report issues privately receive public credit (if desired)
- Good-faith security researchers are welcomed
- Reward consideration for critical vulnerabilities (case-by-case basis)

## Questions About Security?

Contact: [@k-deejah](https://github.com/k-deejah) on Telegram @kdeejah

---

**Last Updated**: December 2025
**Status**: v0.1.0 (Testnet-Only Release)
