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

- Weeks 8-13 written, not yet built or deployed. Devnet deployment and Explorer links will be added once it is built on a machine with Solana CLI and Anchor installed.

## Week 11: Raydium CLMM notes

Reference for the CLMM pool and its accounts: `docs/week11-raydium-clmm-notes.md`. It lists which facts were confirmed in source and which are still unverified (section 7). Open items must be checked on devnet before weeks 12-13 code is written against them, in particular the devnet program id, the PDA for the position, and the reward accounts.

## Week 12: swap through Raydium CLMM

- `create_second_vault`: a second token account for the pool's other token, PDA `["vault_b", config, mint_b]`, owned by the config PDA.
- `clmm_swap(amount, other_amount_threshold, sqrt_price_limit_x64, is_base_input)`: the vault swaps its own tokens through the CLMM pool. `other_amount_threshold` is the slippage limit: the minimum amount to receive. If the pool gives less, Raydium reverts the transaction.
- The 13 Raydium accounts and their flags are in `raydium.rs` (`SWAP_FLAGS`). The vault checks that its input and output accounts are owned by the config PDA.

## Week 13: CLMM position

- `clmm_open_position(args)`: opens a position in `[tick_lower_index, tick_upper_index]`. The position NFT is owned by the config PDA. The client generates the position NFT mint and signs its creation.
- `clmm_collect_fees(amount_0_min, amount_1_min)`: `decrease_liquidity_v2` with `liquidity = 0` collects fees.
- `clmm_close_position()`: closes the position. Collect fees first; liquidity and owed fees must be zero.

### Share accounting while funds are in a pool

- `Config.open_positions` counts open CLMM positions. `clmm_open_position` adds 1, `clmm_close_position` subtracts 1.
- `deposit` and `withdraw` fail with `FundsDeployed` while `open_positions > 0`. The share price uses only the tokens in `vault_token`, so it is correct only when the funds are not in a position.
- Admin CLMM instructions require the admin's signature (`has_one = admin`, `Signer`).
- Limitation: the second token (`vault_b`, from swaps) is not counted in `total_assets`. Swaps that leave tokens in `vault_b` make the share price wrong. Fixing this needs a price for the second token, which is not implemented.

Flags for all Raydium accounts: `programs/liquidity_vault/src/raydium.rs`.

### Open items before devnet (see `docs/week11-raydium-clmm-notes.md`, section 7)

- Devnet CLMM program id: two sources disagree (`RAYDIUM_CLMM_DEVNET_ID` in `raydium.rs`).
- Position PDA in `open_position_v2` (item 9): the source and the close/decrease instructions derive it differently.
- Reward remaining accounts for collect (item 14).

These items are not verified. Test on devnet before relying on them.

## Client (course template)

`client/` holds the course skeleton (TypeScript scripts: SPL token mint, transfers, burn, memo transfer). It is separate from the Anchor program. Its `.env` holds a devnet wallet key and must never be committed. The skeleton's `console.log` of the private key was removed.
