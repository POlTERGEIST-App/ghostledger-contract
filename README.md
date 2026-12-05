# Poltergeist Ledger

[![License](https://img.shields.io/badge/License-Apache%202.0-blue.svg)](LICENSE)
[![Stellar](https://img.shields.io/badge/Stellar-Network-7D00FF)](https://stellar.org)
[![Drips Wave](https://img.shields.io/badge/Drips-Wave-7D00FF)](https://www.drips.network/wave/stellar)

> Anchor investigation reports on the Stellar blockchain. Prove when an analyst completed a forensic investigation. Immutable, verifiable, low-cost.

## The Problem

Security analysts, forensic teams, and compliance officers need cryptographic proof that an investigation was completed at a specific time. Email timestamps can be forged. Spreadsheets go missing. Insurance claims get disputed over dates.

Poltergeist Ledger fixes this: anchor a SHA-256 hash of your report on Stellar. The blockchain records who, when, and severity—permanently.

## How It Works

1. **Analyst** completes investigation in Poltergeist app
2. **App** calculates SHA-256 hash of report (stays off-chain)
3. **Contract** anchors hash + metadata on Stellar
4. **Blockchain** records: analyst address, timestamp, severity, findings count
5. **Proof** lives forever on Stellar ledger

No intermediary. No signature verification. No trust required.

## Use Cases

- **Compliance audits**: Timestamped evidence of investigation completion
- **Insurance claims**: Cryptographic proof of incident response timeline
- **Analyst reputation**: Build on-chain portfolio of verified investigations
- **Dispute resolution**: Blockchain timestamp ends "when did you actually start?" arguments
- **SOC reports**: Anchored findings for incident response playbooks

## Stack

- **Rust**: 2021 edition
- **soroban-sdk**: 22.0.0
- **Target**: wasm32-unknown-unknown
- **Stellar**: Protocol 23+ (parallel execution ready)

## Contract Interface

| Function | Purpose | Auth |
|----------|---------|------|
| `anchor(analyst, hash, severity, findings, scenario)` | Record report hash on-chain | ✅ Requires |
| `get_report(hash)` | Retrieve report record | ❌ Public |
| `get_analyst_count(analyst)` | Get analyst's report count | ❌ Public |

### Severity Levels
- `1` = Low
- `2` = Medium
- `3` = High

### Investigation Scenarios
`upload` | `port_scan` | `brute_force` | `data_exfiltration` | `stellar_account` | `stellar_demo`

## Deployed Contracts

| Network | Contract ID | Status | Explorer |
|---------|-------------|--------|----------|
| **Testnet** | `CA4KQZEIMYEUXLSA25C27KX7ROVZKK5BSWXY6UYFJ7KQOFQKBC7MBK6R` | ✅ Live | [StellarExpert](https://stellar.expert/explorer/testnet/contract/CA4KQZEIMYEUXLSA25C27KX7ROVZKK5BSWXY6UYFJ7KQOFQKBC7MBK6R) |
| **Mainnet** | Pending audit | — | — |

## Quick Start

### Prerequisites
- Rust toolchain + `wasm32-unknown-unknown` target
- stellar-cli (`cargo install stellar-cli`)
- Stellar testnet account with XLM (use [Friendbot](https://developers.stellar.org/docs/build/guides/get-credentials#friendbot))

### Build
```bash
stellar contract build
# Output: target/wasm32-unknown-unknown/release/poltergeist_anchor_contract.wasm
```

### Test
```bash
cargo test
# Expected: 12/12 passing
```

### Deploy to Testnet
```bash
# Step 1: Create deployer key (first time only)
stellar keys generate poltergeist --network testnet

# Step 2: Get testnet XLM
# Visit https://laboratory.stellar.org/#account-creator with your public key

# Step 3: Deploy contract
stellar contract deploy \
  --wasm target/wasm32-unknown-unknown/release/poltergeist_anchor_contract.wasm \
  --source poltergeist \
  --network testnet
# Output: Contract ID like CA4KQZEIMYEUXLSA25C27KX7ROVZKK5BSWXY6UYFJ7KQOFQKBC7MBK6R
```

### Connect to Frontend
```bash
# In poltergeist-core or poltergeist-app repo:
export VITE_POLTERGEIST_CONTRACT_ID=CA4KQZEIMYEUXLSA25C27KX7ROVZKK5BSWXY6UYFJ7KQOFQKBC7MBK6R
```

## Storage Design

### Persistent Storage (User-Paid TTL)
- **Key**: `Report(hash)` — indexed by SHA-256 hash
- **Value**: `ReportRecord` with analyst, timestamp, severity, findings count
- **TTL**: ~1 year (5,184,000 ledgers at 6-sec blocks)
- **Cost**: Analyst pays for report storage at anchor time

### Instance Storage (Contract-Paid TTL)
- **Key**: `AnalystCount(address)` — analyst reputation
- **Value**: `u32` count of anchored reports
- **TTL**: ~1 year (extends on every anchor)

## Error Handling

| Error | Code | Meaning |
|-------|------|---------|
| `AlreadyAnchored` | 1 | Report hash already exists (prevent duplicates) |
| `InvalidSeverity` | 2 | Severity must be 1, 2, or 3 |
| `InvalidFindingsCount` | 3 | Findings must be > 0 |

## Events

**`anchor` Event** (emitted on successful anchor)
- **Topics**: `("anchor", analyst_address)`
- **Data**: Full `ReportRecord` struct
- **Use**: Off-chain indexers consume events to build analytics, leaderboards, alerting

## Project Structure

```
poltergeist-ledger/
  contracts/
    anchor/
      src/
        lib.rs         # Contract implementation + 12 tests
        types.rs       # ReportRecord, DataKey enum
        events.rs      # Event emission helpers
        errors.rs      # Error definitions
      Cargo.toml
  Cargo.toml           # Workspace root
  README.md
  CONTRIBUTING.md
  SECURITY.md
  LICENSE
```

## Development

### Run Tests
```bash
cargo test                    # Run all 12 tests
cargo test -- --nocapture    # With output
cargo test test_anchor_success  # Specific test
```

### Lint
```bash
cargo clippy --all-targets
```

### Format
```bash
cargo fmt --check
```

## Related Repos

| Repo | Purpose |
|------|---------|
| [poltergeist](https://github.com/Poltergeist-Team/poltergeist) | React frontend + backend indexer |
| [poltergeist-kit](https://github.com/Poltergeist-Team/poltergeist-kit) | TypeScript/JavaScript SDK |
| [poltergeist-astral](https://github.com/Poltergeist-Team/poltergeist-astral) | Indexer + analytics API |

## Documentation

- **[Architecture Decisions](docs/ARCHITECTURE.md)** — Storage patterns, TTL strategy, event design
- **[API Reference](docs/API.md)** — Full function signatures with examples
- **[Deployment Guide](docs/DEPLOYMENT.md)** — Testnet and mainnet instructions
- **[Integration Guide](docs/INTEGRATION.md)** — SDK usage patterns, RPC call examples

## Security

⚠️ **Testnet-Only Release** — This contract is unaudited and deployed on Stellar testnet only.

- **Audit Status**: Pending security review
- **Responsible Disclosure**: See [SECURITY.md](SECURITY.md)
- **Mainnet Readiness**: Post-audit only

## Contributing

We welcome contributions from the Stellar and Drips community.

**This repo participates in [Drips Network Stellar Wave](https://www.drips.network/wave/stellar)** — contributors can earn rewards for merged PRs.

### How to Contribute

1. Read [CONTRIBUTING.md](CONTRIBUTING.md) for workflow
2. Check [open issues](https://github.com/Poltergeist-Team/poltergeist-ledger/issues)
3. Work on an issue, push commits, open a PR
4. Apply to Drips Wave for contributor rewards

### Contribution Areas

- Rust/Soroban developers (new features, optimizations)
- Security researchers (audit prep, hardening)
- Technical writers (docs, examples)
- Integration builders (SDK improvements)

## Maintainers

| Maintainer | Role | Telegram |
|------------|------|----------|
| [@k-deejah](https://github.com/k-deejah) | Lead Developer | @kdeejah |

## License

Apache-2.0 — See [LICENSE](LICENSE) for details.

## Contributors

[![Contributors](https://contrib.rocks/image?repo=Poltergeist-Team/poltergeist-ledger)](https://github.com/Poltergeist-Team/poltergeist-ledger/graphs/contributors)

Made with [contrib.rocks](https://contrib.rocks).

---

**Status**: v0.1.0 — Testnet deployment live. Ready for Drips Wave program.


