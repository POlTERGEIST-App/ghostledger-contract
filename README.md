# Poltergeist Contract

[![License](https://img.shields.io/badge/License-Apache%202.0-blue.svg)](LICENSE)
[![Stellar](https://img.shields.io/badge/Stellar-Network-7D00FF)](https://stellar.org)
[![Drips Wave](https://img.shields.io/badge/Drips-Wave-00D1FF)](https://www.drips.network/wave/stellar)

Soroban smart contract for **Poltergeist** — on-chain report anchoring for network forensics investigations.

When an analyst finishes a network investigation in Poltergeist, they anchor a SHA-256 hash of the report on Stellar. The contract records who anchored it, when, and the severity summary — permanently and verifiably, without any trusted intermediary.

---

## What This Does

- **Immutable audit trails**: Prove an investigation was conducted at a specific time
- **Analyst reputation**: Build credibility by anchoring findings on-chain
- **Compliance documentation**: Verifiable records for security audits
- **Dispute resolution**: Timestamped evidence of analysis completion

**Non-goals**: The contract does NOT store full report content (too expensive); only a SHA-256 hash + metadata. Frontend handles hash calculation and full report storage.

---

## Stack

- **Rust**: 2021 edition
- **soroban-sdk**: 22.0.0
- **stellar-cli**: 28+
- **Target**: wasm32-unknown-unknown

---

## Contract: `anchor`

| Function | Signature | Description |
|----------|-----------|-------------|
| `anchor` | `(analyst: Address, hash: BytesN<32>, severity: u32, findings: u32, scenario: Symbol) -> Result<ReportRecord, AnchorError>` | Anchor a report hash on-chain (requires auth) |
| `get_report` | `(hash: BytesN<32>) -> Option<ReportRecord>` | Read a report record by hash (public read) |
| `get_analyst_count` | `(analyst: Address) -> u32` | How many reports an analyst has anchored (public read) |

### Severity Encoding
- `3` = High
- `2` = Medium
- `1` = Low

### Scenario Types
`"upload"` | `"port_scan"` | `"brute_force"` | `"data_exfiltration"` | `"stellar_account"` | `"stellar_demo"`

---

## Quick Start

### Prerequisites
- Rust toolchain
- stellar-cli (`cargo install stellar-cli`)
- Stellar account with testnet XLM (use Friendbot)

### Build
```bash
stellar contract build
```

### Test
```bash
cargo test
```

**Expected output**: 12/12 tests passing

### Deploy to Testnet
```bash
# Generate deployer identity (first time only)
stellar keys generate poltergeist-deployer --network testnet

# Deploy contract
stellar contract deploy \
  --wasm target/wasm32-unknown-unknown/release/poltergeist_anchor_contract.wasm \
  --source poltergeist-deployer \
  --network testnet
```

**Output**: Contract ID (e.g., `CCCK...`)

### Set Frontend Environment Variable
```bash
# In poltergeist-core repo, update .env.local:
VITE_POLTERGEIST_CONTRACT_ID=<CONTRACT_ID_FROM_DEPLOY>
```

---

## Deployed Contracts

| Network | Contract ID | Explorer |
|---------|-------------|----------|
| Testnet | `CCCKAUHDEKEN52JPV6T7GGEPAH2DZRJTTEOMJJH5WFUNEZLXYDKBTUQG` | [StellarExpert](https://stellar.expert/explorer/testnet/contract/CCCKAUHDEKEN52JPV6T7GGEPAH2DZRJTTEOMJJH5WFUNEZLXYDKBTUQG) |
| Mainnet | TBD (awaiting audit) | — |

---

## Storage Design

### Persistent Storage (User-paid TTL)
- **Key**: `Report(BytesN<32>)` — report hash
- **Value**: `ReportRecord` struct
- **TTL**: 5,184,000 ledgers (≈1 year)

### Instance Storage (Contract-paid TTL)
- **Key**: `AnalystCount(Address)` — analyst address
- **Value**: `u32` count
- **TTL**: 5,184,000 ledgers (≈1 year)

---

## Error Codes

| Code | Error | Description |
|------|-------|-------------|
| 1 | `AlreadyAnchored` | Report hash already exists on-chain |
| 2 | `InvalidSeverity` | Severity must be 1, 2, or 3 |
| 3 | `InvalidFindingsCount` | Findings count must be > 0 |

---

## Events

### `anchor` Event
- **Topics**: `("anchor", analyst_address)`
- **Data**: Full `ReportRecord` struct
- **Purpose**: Off-chain indexers can track all anchored reports

---

## Development

### Project Structure
```
poltergeist-contract/
  contracts/anchor/
    src/
      lib.rs        # Contract implementation
      types.rs      # ReportRecord, DataKey, AnchorError
      events.rs     # emit_anchor helper
      errors.rs     # AnchorError enum
  tests/            # Integration tests (12 cases)
  Cargo.toml        # Workspace config
```

### Run Tests
```bash
cargo test

# With output
cargo test -- --nocapture

# Specific test
cargo test test_anchor_success
```

### Lint
```bash
cargo clippy --all-targets
```

---

## Related Repos

- **[poltergeist-core](https://github.com/Poltergeist-Team/poltergeist)** — React/TypeScript frontend + backend integration
  - Maintainer: [@k-deejah](https://github.com/k-deejah)

---

## Security

⚠️ **TESTNET ONLY** — This contract has NOT been audited. Do not use on mainnet with significant funds.

**Audit status**: Unaudited (v0.1.0)

See [SECURITY.md](SECURITY.md) for responsible disclosure policy.

---

## Contributing

We welcome contributions from the Stellar and Drips community!

1. Read [CONTRIBUTING.md](CONTRIBUTING.md)
2. Check [open issues](https://github.com/Poltergeist-Team/poltergeist-contract/issues)
3. Fork, branch, commit, push, and open a PR

### Drips Wave Contributors

This repo participates in the [Drips Network Stellar Wave Program](https://www.drips.network/wave/stellar). Contributors can apply to work on labeled issues and earn rewards for merged PRs.

---

## Maintainers

| Maintainer | Role | Contact |
|------------|------|---------|
| [@k-deejah](https://github.com/k-deejah) | Lead Developer | Telegram: @kdeejah |

---

## License

Apache-2.0. See [LICENSE](LICENSE) for details.

---

## Contributors

[![Contributors](https://contrib.rocks/image?repo=Poltergeist-Team/poltergeist-contract)](https://github.com/Poltergeist-Team/poltergeist-contract/graphs/contributors)

Made with [contrib.rocks](https://contrib.rocks).

---

**Version**: v0.1.0 (Initial release, testnet-only)
