# Changelog

All notable changes to the Poltergeist Smart Contract are documented here.

## [0.1.0] - 2026-12-04

### 🎉 Initial Release

**Poltergeist Contract** is a Stellar Soroban smart contract for on-chain report anchoring and analyst reputation tracking.

#### Added

- **Core Functions**
  - `anchor()` — Anchor a network forensics report hash on-chain (requires auth)
    - Accepts: analyst address, SHA-256 hash, severity level, findings count, scenario type
    - Returns: ReportRecord (immutable proof of analysis)
    - Storage: Persistent (1-year TTL)
  - `get_report()` — Retrieve a report record by hash (public read)
  - `get_analyst_count()` — Query how many reports an analyst has anchored (public read)

- **Features**
  - Immutable audit trails for investigation completion
  - Analyst reputation system (tracked by address → report count)
  - Severity encoding (1=Low, 2=Medium, 3=High)
  - Scenario tagging for context (upload, port_scan, brute_force, data_exfiltration, stellar_account, stellar_demo)
  - Error codes: AlreadyAnchored, InvalidSeverity, InvalidFindingsCount
  - Persistent storage with 1-year TTL (extendable)
  - Instance storage for analyst counts

- **Testing**
  - 12/12 tests passing
    - anchor_success: Basic anchoring workflow
    - duplicate_anchor_error: Prevents double-anchoring same hash
    - analyst_count_increments: Tracks analyst report count
    - analyst_count_zero_default: New analysts start at zero
    - various_scenarios: Tests all 6 scenario types
    - event_emitted: Verifies proper event emission
    - auth_required: Enforces authorization
    - ttl_extended: Confirms 1-year storage TTL

- **Build & Deployment**
  - Rust 2021 edition
  - soroban-sdk 22.0.0
  - Builds to 3,995 bytes WASM
  - Deployed to Stellar testnet
  - Contract ID: `CA4KQZEIMYEUXLSA25C27KX7ROVZKK5BSWXY6UYFJ7KQOFQKBC7MBK6R`

#### Technical Specifications

- **Language**: Rust 2021
- **Framework**: soroban-sdk 22.0.0
- **Target**: wasm32-unknown-unknown
- **Storage Model**
  - Persistent: Reports with key `hash` (1-year TTL)
  - Instance: Analyst counts with key `analyst_address` (1-year TTL)
- **Authorization**: ed25519 signature required for `anchor()`
- **Build Time**: ~15 seconds
- **Contract Size**: 3,995 bytes WASM

#### Known Limitations

- **Report Content Not Stored**: Only SHA-256 hash + metadata (gas efficiency)
- **Testnet Only**: Currently deployed to Stellar testnet; mainnet deployment pending
- **No Auth Delegation**: Each anchor requires direct authorization from analyst address
- **TTL Management**: Storage entries expire after 1 year (requires re-anchoring for persistent records)

#### Breaking Changes

None — this is the initial release.

---

## Planned for Future Releases

- **Phase 2 (v0.2.0)**
  - Mainnet deployment
  - Analyst reputation scoring (weighted by severity of anchored reports)
  - Batch anchoring for efficiency

- **Phase 3 (v0.3.0)**
  - Multi-signature analysis (collaborative investigations)
  - Report versioning (track updates to investigations)
  - Integration with Stellar trustlines for analyst verification

- **Phase 4 (v0.4.0)**
  - Cross-chain bridging support
  - Oracle integration for external data feeds
  - Governance token for community rule voting

- **Phase 5 (v1.0.0)**
  - Production security audit by third-party firm
  - SLA guarantees for uptime & storage
  - Commercial incentive structure

---

## References

- **GitHub**: https://github.com/Poltergeist-Team/poltergeist-contract
- **Explorer (Testnet)**: https://stellar.expert/explorer/testnet/contract/CA4KQZEIMYEUXLSA25C27KX7ROVZKK5BSWXY6UYFJ7KQOFQKBC7MBK6R
- **Stellar Docs**: https://developers.stellar.org/
- **Soroban Docs**: https://soroban.stellar.org/
- **Frontend Repo**: https://github.com/Poltergeist-Team/poltergeist

---

## Contributing

See [CONTRIBUTING.md](./CONTRIBUTING.md) for how to report issues, request features, and submit pull requests.

## Security

Found a security issue? See [SECURITY.md](./SECURITY.md) for responsible disclosure.

## License

Apache 2.0 — See [LICENSE](./LICENSE) file.
