# Remittance Stablecoin (Token-2022)

An Anchor program for a remittance stablecoin built on Token-2022 extensions.
Built for the Turbin3 Builders Cohort Q4 2026, Week 4 assignment (Token-22 / CTs).

Program ID: `JrHqYrAkCGgaRK8mKxgXmHdC3e3kNkWAxNXKUDHG9gj`

## How it works

A single config PDA (`seeds = ["stablecoin_config", mint]`) is the mint authority,
freeze authority, transfer-fee authority, close authority, permanent delegate and
confidential-transfer authority. The program signs for it, so all privileged
actions go through program instructions. The config also stores the role keys
(issuer, KYC authority, seizure authority, CT authority).

## Instructions

| Instruction | What it does |
|---|---|
| `create_mint_v1` | Mint with TransferFeeConfig, MetadataPointer (pointing at the mint itself), DefaultAccountState (frozen) and MintCloseAuthority. Account size comes from `ExtensionType::try_calculate_account_len`, and all extensions are initialized before `InitializeMint2`. |
| `create_mint_v2` | Re-issue of the mint with everything in v1 plus PermanentDelegate, ConfidentialTransferMint (manual approval) and ConfidentialTransferFeeConfig. |
| `mint_to` | Mints tokens to a token account. |
| `transfer_with_fee` | `transfer_checked_with_fee`, with the fee from `calculate_epoch_fee(current_epoch, amount)`. |
| `thaw_kyc_account` | KYC path: the freeze authority thaws a single account. |
| `update_default_state` | Changes the mint-level default account state (separate from thawing one account). |
| `seize_public_funds` | The permanent delegate moves public balances (v2 mint only). |
| `approve_confidential_account` | Approves a token account for confidential transfers (manual policy). |

Mint and token-account state is read only through `StateWithExtensions`
(see the helpers in `instructions.rs`).

## Project structure

```
remittance_stablecoin/
├── Anchor.toml                  # Anchor config (program id, test script)
├── Cargo.toml                   # Rust workspace
├── Cargo.lock
├── rust-toolchain.toml          # pinned Rust version
└── programs/
    └── remittance_stablecoin/
        ├── Cargo.toml           # program dependencies
        ├── src/
        │   ├── lib.rs           # program entrypoint: lists all instructions
        │   ├── state.rs         # StablecoinConfig account (roles, flags, bump)
        │   ├── error.rs         # custom error codes
        │   ├── instructions.rs  # module list + StateWithExtensions helpers (Task 3)
        │   └── instructions/
        │       ├── create_mint.rs        # create_mint_v1 / v2 (Tasks 1 and 5)
        │       ├── mint_and_transfer.rs  # mint_to, transfer_with_fee, seize_public_funds (Tasks 2 and 5)
        │       ├── kyc.rs                # thaw_kyc_account, update_default_state (Task 4)
        │       └── confidential.rs       # approve_confidential_account (Task 5)
        └── tests/               # LiteSVM tests (to be added)
```

## Task status

| Task | Status |
|---|---|
| 1. Mint with stacked extensions | Done |
| 2. Transfer with fee | Done |
| 3. Read state via `StateWithExtensions` | Done |
| 4. KYC unfreeze | Done |
| 5. Re-issue with PermanentDelegate + confidential transfers (manual approval) | Done (program side) |
| 6. Full confidential lifecycle (configure, deposit, apply pending, transfer, withdraw) | Not done yet |
| Tests | Not written yet |
| Extension challenge | Not started |

## The gap (Task 5)

The permanent delegate can only move **public** balances. A confidential balance
is encrypted under the account owner's ElGamal key, and the delegate does not
have that key, so it cannot decrypt or move those funds. The issuer's only
tool against a confidential balance is freezing the account. The optional
auditor key lets a regulator see transfer amounts, but it does not show
resting balances. So the seizure authority reaches public funds only.

## Build

```
anchor build
```

## Next steps

- Tests (LiteSVM) for Tasks 1 to 5
- Task 6: the confidential lifecycle, with the zero-knowledge proofs generated client-side