# Liquidity Vault (Solana course, weeks 8-15)

A vault program: users deposit tokens, receive share tokens (their part of the pool), and later withdraw. The vault admin deploys pooled liquidity to a Raydium CLMM pool (weeks 11-13).

## Week 8: account layout

| Account | Seeds | Owner | Purpose |
|---|---|---|---|
| `Config` | `["config", admin]` | program | Settings: admin, deposit mint, share mint, vault token account, total shares |
| `share_mint` | `["share_mint", config]` | Token program, mint authority = `Config` PDA | Share token: receipt for a user's part of the pool |
| `vault_token` | `["vault", config]` | Token program, owner = `Config` PDA | Holds the deposited tokens |
| `UserPosition` | `["position", config, user]` | program | Per-user card: owner and share balance |

PDAs have no private key. Only this program can sign for them, so no admin or other user can take tokens out of the vault directly.

## Instructions

- `initialize_vault`: creates `Config`, `share_mint`, `vault_token`.
- `open_position`: creates the user's `UserPosition`. Its address is derived from (config, user), so it can be found without a list of users.
- `withdraw(shares)` (week 10): the user burns `shares` share tokens (user signs). The program returns `shares * total_assets / total_shares` tokens from the vault. The vault transfer is signed by the config PDA with `invoke_signed` semantics (Anchor `new_with_signer`), so you can see the CPI in the transaction's inner instructions.
- `deposit(amount)` (week 9): the user transfers `amount` tokens into `vault_token`, and the program mints share tokens to the user.

### Share price (week 9)

```
first deposit:  shares = amount
later:          shares = amount * total_shares / total_assets
```

`total_assets` is the vault's token balance before the deposit. A user who arrives after earnings were added gets fewer shares per token, so they cannot take a share of past earnings.

## Build and deploy (devnet)

```bash
anchor build
anchor keys sync          # replaces the placeholder program id
anchor deploy --provider.cluster devnet
```

## Status

- Weeks 8-10 written, not yet built or deployed. Devnet deployment and Explorer links will be added once it is built on a machine with Solana CLI and Anchor installed.

## Week 11: Raydium CLMM notes

Reference for the CLMM pool and its accounts: `docs/week11-raydium-clmm-notes.md`. It lists which facts were confirmed in source and which are still unverified (section 7). Open items must be checked on devnet before weeks 12-13 code is written against them, in particular the devnet program id, the PDA for the position, and the reward accounts.
