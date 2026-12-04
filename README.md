# ghostledger-contract

Soroban smart contract for GhostLedger — on-chain incident anchoring for Poltergeist.

When an analyst finishes a network investigation in Poltergeist, they anchor a
SHA-256 hash of the report on Stellar. The contract records who anchored it, when,
and the severity summary — permanently and verifiably, without any trusted intermediary.

## Stack

- Rust 2021 edition
- soroban-sdk 22.0.0
- Stellar CLI 28+
- Target: wasm32-unknown-unknown

## Contract: `anchor`

| Function | Description |
|---|---|
| `anchor(analyst, hash, severity, findings, scenario)` | Anchor a report hash on-chain |
| `get_report(hash)` | Read a report record by hash |
| `get_analyst_count(analyst)` | How many reports an analyst has anchored |

## Quick start

```bash
# Build
cargo build --target wasm32-unknown-unknown --release --package ghostledger-anchor

# Test
cargo test --all

# Deploy to testnet (after stellar keys fund)
stellar contract deploy \
  --wasm target/wasm32-unknown-unknown/release/ghostledger_anchor.wasm \
  --source <YOUR_KEY_ALIAS> \
  --network testnet
```

## Deployed contract

| Network | Contract ID |
|---|---|
| Testnet | _TBD after deployment_ |
| Mainnet | _TBD_ |

## Related repos

- [Poltergeist](https://github.com/POlTERGEIST-App/Poltergeist) — the network log analysis frontend + backend
- ghostledger-app — TypeScript SDK and UI integration _(coming soon)_
