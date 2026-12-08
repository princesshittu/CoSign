# CoSign

> **Funds move only when enough people sign.**

A multi-sig wallet smart contract built on [Stellar](https://stellar.org) using [Soroban](https://soroban.stellar.org) (Rust). Signers propose withdrawals, approve or revoke them, and execution is gated by a configurable approval threshold and an optional timelock.

---

## Features

- **Multi-sig**: set any M-of-N threshold at deploy time
- **Timelock**: enforce a mandatory delay between threshold being reached and execution
- **Proposals**: signers create, approve, revoke, and cancel withdrawal proposals
- **Any token**: works with any Stellar asset via the SEP-41 token interface
- **On-chain events**: every state change emits a contract event

---

## Project Structure

```
cosign/
├── Cargo.toml                  # workspace root (profiles live here)
└── cosign-contract/
    ├── Cargo.toml
    └── src/
        └── lib.rs              # contract code and tests
```

---

## Building

```bash
# Install the Soroban target if you haven't already
rustup target add wasm32-unknown-unknown

# Build (dev)
cargo build

# Build optimised WASM for deployment
cargo build --release --target wasm32-unknown-unknown
```

The compiled WASM lands at:
```
target/wasm32-unknown-unknown/release/cosign_contract.wasm
```

---

## Running Tests

```bash
cargo test
```

---

## Deploy & Invoke on Testnet

### Prerequisites

```bash
# Install Stellar CLI
cargo install --locked stellar-cli --features opt

# Generate or import a testnet identity
stellar keys generate --global alice --network testnet
stellar keys fund alice --network testnet   # funds via Friendbot
```

### Deploy

```bash
stellar contract deploy \
  --wasm target/wasm32-unknown-unknown/release/cosign_contract.wasm \
  --source alice \
  --network testnet
```

This prints a contract ID, e.g. `CXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXX`. Export it:

```bash
export CONTRACT_ID=CXXXXXXX...
```

### Initialize

```bash
stellar contract invoke \
  --id $CONTRACT_ID \
  --source alice \
  --network testnet \
  -- initialize \
  --signers '["GALICE...","GBOB...","GCAROL..."]' \
  --threshold 2 \
  --delay_seconds 3600
```

### Deposit

```bash
stellar contract invoke \
  --id $CONTRACT_ID \
  --source alice \
  --network testnet \
  -- deposit \
  --from GALICE... \
  --token CTOKEN... \
  --amount 1000000000
```

### Propose a Withdrawal

```bash
stellar contract invoke \
  --id $CONTRACT_ID \
  --source alice \
  --network testnet \
  -- propose \
  --proposer GALICE... \
  --token CTOKEN... \
  --to GDEST... \
  --amount 500000000
# Returns a proposal ID (u32), e.g. 0
```

### Approve

```bash
stellar contract invoke \
  --id $CONTRACT_ID \
  --source bob \
  --network testnet \
  -- approve \
  --signer GBOB... \
  --proposal_id 0
```

### Execute (after threshold + timelock)

```bash
stellar contract invoke \
  --id $CONTRACT_ID \
  --source alice \
  --network testnet \
  -- execute \
  --caller GALICE... \
  --proposal_id 0
```

### Other Commands

```bash
# Revoke an approval
stellar contract invoke -- revoke --signer GBOB... --proposal_id 0

# Cancel a proposal
stellar contract invoke -- cancel --signer GALICE... --proposal_id 0

# Read proposal state
stellar contract invoke -- get_proposal --proposal_id 0

# Read signers / threshold / balance
stellar contract invoke -- get_signers
stellar contract invoke -- get_threshold
stellar contract invoke -- get_balance --token CTOKEN...
```

---

## Contract Functions

| Function | Auth required | Description |
|---|---|---|
| `initialize(signers, threshold, delay_seconds)` | — | One-time setup |
| `deposit(from, token, amount)` | `from` | Deposit any Stellar token |
| `propose(proposer, token, to, amount) → u32` | `proposer` (must be signer) | Create a withdrawal proposal; counts as proposer's approval |
| `approve(signer, proposal_id)` | `signer` | Approve a proposal |
| `revoke(signer, proposal_id)` | `signer` | Remove your approval |
| `execute(caller, proposal_id)` | `caller` | Execute if threshold met and timelock elapsed |
| `cancel(signer, proposal_id)` | `signer` | Cancel an unexecuted proposal |
| `get_proposal(proposal_id)` | — | Read proposal state |
| `get_signers()` | — | List signers |
| `get_threshold()` | — | Read threshold |
| `get_balance(token)` | — | Read contract's token balance |

---

## Storage Layout

| Key | Type | Lifetime |
|---|---|---|
| `Config` | Instance | Lives with the contract |
| `Balances(token)` | Instance | Lives with the contract |
| `ProposalCount` | Instance | Lives with the contract |
| `Proposal(id)` | Persistent | Independent TTL (~365 days); extended on every write |

---

## Security Notes

- **Reentrancy**: the token transfer in `execute` happens *after* the proposal is marked executed (checks-effects-interactions). Soroban's single-threaded execution model also prevents reentrant calls.
- **Integer overflow**: `overflow-checks = true` is set in the release profile, so overflow panics rather than wrapping.
- **Signer-set changes**: the signer set is frozen at `initialize`. There is no `add_signer` / `remove_signer`. If you need key rotation, deploy a new contract and migrate funds.
- **Proposal spam**: anyone who is a signer can create proposals. A malicious or compromised signer could flood the proposal list. The contract tracks all proposals by ID; consider monitoring and setting a practical upper limit on open proposals off-chain.
- **Timelock clock reset**: if approvals drop below threshold (via `revoke`), `threshold_reached_at` resets to `None`. This prevents a proposal from being executable immediately after re-reaching threshold if the timelock had already elapsed.

---

## License

MIT
