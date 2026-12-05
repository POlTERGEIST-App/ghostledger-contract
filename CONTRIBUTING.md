# Contributing to Poltergeist Ledger

## Setup

```bash
git clone https://github.com/Poltergeist-Team/poltergeist-ledger
cd poltergeist-ledger
cargo install stellar-cli
stellar contract build
cargo test --all
```

## Development Workflow

1. **Fork & Branch**: Create a new branch from `main`
   ```bash
   git checkout -b feat/your-feature
   ```

2. **Commit**: One commit per logical unit (one function, one type, one test block)
   ```bash
   git add src/lib.rs
   git commit -m "feat(anchor): add report linking"
   git push origin feat/your-feature
   ```

3. **Conventional Commits**: Use this format:
   ```
   type(scope): description
   
   - type: feat, fix, test, docs, ci, chore, refactor
   - scope: anchor, errors, events, types, tests
   - description: lowercase, no period
   
   Example: feat(anchor): add parent hash validation
   ```

4. **PR & Review**: Open a PR against `main`
   - CI must pass (tests, clippy, build)
   - Requires 1 approval before merge
   - Push immediately after each commit

5. **Merge**: Squash or rebase (team preference)

## Code Standards (Non-Negotiable)

- ❌ No `unwrap()` outside `#[cfg(test)]`
- ❌ No floats or floating-point math
- ✅ Extend TTL on every persistent storage write
- ✅ Emit an event on every state-changing function
- ✅ Every public function must have a test
- ✅ No clippy warnings (`cargo clippy --all-targets`)
- ✅ Proper error handling (no panic outside tests)

## Testing Requirements

```bash
# Run all tests
cargo test

# Check for warnings
cargo clippy --all-targets

# Format check
cargo fmt --check
```

**All tests must pass before opening a PR.**

## Drips Wave Contribution

This repo participates in [Drips Network Stellar Wave](https://www.drips.network/wave/stellar).

- Look for issues labeled `drips-wave`
- Submit your application via the GitHub issue interface
- Merge requirements: Same as above, plus the reviewer will verify Wave labeling
- Rewards: Paid directly to your Stellar address after merge

## Documentation

- Write doc comments for all public functions
- Keep README.md up to date
- Update CHANGELOG.md for feature additions

## Questions?

Open an issue, or reach out on Telegram: @kdeejah
