# Contributing to ghostledger-contract

## Setup

```bash
git clone https://github.com/POlTERGEIST-App/ghostledger-contract
cd ghostledger-contract
stellar contract build
cargo test --package ghostledger-anchor
```

## Workflow

- Branch from `main`
- One commit per logical unit (one function, one type, one test block)
- Use conventional commit format: `type(scope): description`
- Open a PR against `main` - CI must pass before merge

## Commit types

`feat` `fix` `test` `docs` `ci` `chore` `refactor`

## Code standards

- No `unwrap()` outside `#[cfg(test)]`
- No floats
- Extend TTL on every persistent write
- Emit an event on every state-changing function
- Every public function must have a test
