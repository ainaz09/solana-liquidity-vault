# Raydium CLMM reference for Anchor CPI (devnet)

Scope: Raydium concentrated liquidity (CLMM, "AMM v3" in source). Written for a student project that calls Raydium CLMM from an Anchor proxy program. No keys or secrets are included.

## Source notes and limits
- Read as raw source (raydium-cpi-example, branch master): `clmm-cpi/programs/clmm-cpi/src/lib.rs` and `src/instructions/proxy_initialize.rs`, `proxy_open_position.rs`, `proxy_swap.rs`, `proxy_decrease_liquidity.rs`, `proxy_close_position.rs`. `instructions/mod.rs` only re-exports these modules.
- Read as docs: raydium-cpi-example `README.md`; raydium-sdk-V2-demo `README.md` and `src/clmm/createPool.ts`; docs.raydium.io `products/clmm.md`, `products/clmm/instructions.md`, `products/clmm/accounts.md`, `reference/program-addresses.md`.
- Not reachable: GitHub tree pages (robots disallowed), `clmm-cpi/README.md` (404), demo `src/clmm/openPosition.ts` (404), `increase_liquidity` source (not fetched).
- The fetch tool returned summaries, not verbatim text. Where source and docs were both read, the account lists match. Re-check exact text against the repos before shipping.
- Tags: [SRC] CPI proxy source (summarized); [DOCS] docs.raydium.io (summarized); [README] CPI repo README; [DEMO] SDK demo repo. UNVERIFIED = not confirmed by a second source or by code. The full list is in section 7.

## 1) Program IDs
| Item | Value | Status |
|---|---|---|
| Mainnet CLMM program | `CAMMCzo5YL8w4VFF8KVHrK22GGUsp5VTaW7grrKgrWqK` | [DOCS] and [README] agree |
| Devnet CLMM program | CONFLICT: `DRayAUgENGQBKVaX8owNhgzkEDyoHTGVEGHVJT1E9pfH` [DOCS] vs `devi51mZmdwUJGU9hjN27vEz64Gps7uUefqxg27EAtH` [README] | UNVERIFIED (#1) |
| Devnet CLMM AmmConfig | `CQYbhr6amxUER4p5SC44C63R4qw4NFc9Z4Db9vF4tZwG` [README] | UNVERIFIED (#2) |
| Example proxy program | `8wGnAiSXYK31kdas6qNgfr8N3pzHoBEAaDK824qgYE81` [SRC lib.rs] | Only the example's own ID, not Raydium's. Your proxy gets its own ID on deploy. |

The CPI target is the `clmm_program` account, typed `Program<AmmV3>` in the proxy. Pass the Raydium CLMM program ID for your cluster there. Source calls the CPI crate `raydium_amm_v3`, with `cpi::<method>` and `CpiContext::new` (no signer seeds).

## 2) Swap: `swap_v2` [SRC proxy_swap.rs; DOCS agrees]
Args (in order): `amount: u64`, `other_amount_threshold: u64`, `sqrt_price_limit_x64: u128`, `is_base_input: bool`.

| # | Account | Flags | Constraint |
|---|---|---|---|
| 1 | payer | signer | |
| 2 | amm_config | read | equals `pool_state.amm_config` |
| 3 | pool_state | mut | |
| 4 | input_token_account | mut | |
| 5 | output_token_account | mut | |
| 6 | input_vault | mut | pool vault on the input side |
| 7 | output_vault | mut | pool vault on the output side |
| 8 | observation_state | mut | equals `pool_state.observation_key` |
| 9 | token_program | read | |
| 10 | token_program_2022 | read | |
| 11 | memo_program | read | equals `spl_memo::id()` |
| 12 | input_vault_mint | read | equals `input_vault.mint` |
| 13 | output_vault_mint | read | equals `output_vault.mint` |

Remaining accounts (optional, unchecked): `tick_array_bitmap_extension` if needed, then the tick arrays (mut) that cover the price walk [SRC, DOCS]. The swap proxy derives no PDAs.

## 3) Open position: `open_position_v2` [SRC proxy_open_position.rs; DOCS list matches, 22 accounts]
Args (in order): `tick_lower_index: i32`, `tick_upper_index: i32`, `tick_array_lower_start_index: i32`, `tick_array_upper_start_index: i32`, `liquidity: u128`, `amount_0_max: u64`, `amount_1_max: u64`, `with_metadata: bool` (source spells it `with_matedata`), `base_flag: Option<bool>`.

| # | Account | Flags | Notes |
|---|---|---|---|
| 1 | payer | mut, signer | pays rent |
| 2 | position_nft_owner | read | receives the position NFT |
| 3 | position_nft_mint | mut, signer | fresh keypair, signs at creation |
| 4 | position_nft_account | mut | created by CPI |
| 5 | metadata_account | mut | Metaplex metadata |
| 6 | pool_state | mut | |
| 7 | protocol_position | mut | PDA, see seeds below |
| 8 | tick_array_lower | mut | PDA, see seeds below |
| 9 | tick_array_upper | mut | PDA, see seeds below |
| 10 | personal_position | mut | PDA `["position", position_nft_mint]`, see UNVERIFIED (#9) |
| 11 | token_account_0 | mut | mint must equal `token_vault_0.mint` |
| 12 | token_account_1 | mut | mint must equal `token_vault_1.mint` |
| 13 | token_vault_0 | mut | equals `pool_state.token_vault_0` |
| 14 | token_vault_1 | mut | equals `pool_state.token_vault_1` |
| 15 | rent | read | sysvar |
| 16 | system_program | read | |
| 17 | token_program | read | |
| 18 | associated_token_program | read | |
| 19 | metadata_program | read | |
| 20 | token_program_2022 | read | |
| 21 | vault_0_mint | read | equals `token_vault_0.mint` |
| 22 | vault_1_mint | read | equals `token_vault_1.mint` |

Remaining accounts: forwarded unchanged [SRC]. [DOCS] says `tick_array_bitmap_extension` goes at `remaining_accounts[0]` when the range falls outside the inline bitmap (UNVERIFIED, #10).

PDA seeds (program = clmm_program unless noted):
- `protocol_position`: `[POSITION_SEED, pool_state, tick_lower_index.to_be_bytes(), tick_upper_index.to_be_bytes()]`
- `tick_array_lower` / `tick_array_upper`: `[TICK_ARRAY_SEED, pool_state, start_index.to_be_bytes()]` (i32, big-endian)
- `personal_position`: `[POSITION_SEED, position_nft_mint]`

## 4) Collect fees: `decrease_liquidity_v2` with `liquidity = 0` [SRC proxy_decrease_liquidity.rs for accounts and args; zero-liquidity meaning is DOCS only]
Args (in order): `liquidity: u128`, `amount_0_min: u64`, `amount_1_min: u64`.

| # | Account | Flags | Notes |
|---|---|---|---|
| 1 | nft_owner | signer | |
| 2 | nft_account | read | token account of the position NFT; mint = `personal_position.nft_mint` |
| 3 | personal_position | mut | `pool_id == pool_state` |
| 4 | pool_state | mut | |
| 5 | protocol_position | mut | PDA, same seeds as section 3 |
| 6 | token_vault_0 | mut | equals `pool_state.token_vault_0` |
| 7 | token_vault_1 | mut | equals `pool_state.token_vault_1` |
| 8 | tick_array_lower | mut | |
| 9 | tick_array_upper | mut | |
| 10 | recipient_token_account_0 | mut | mint = `token_vault_0.mint` |
| 11 | recipient_token_account_1 | mut | mint = `token_vault_1.mint` |
| 12 | token_program | read | |
| 13 | token_program_2022 | read | |
| 14 | memo_program | read | `spl_memo::id()` |
| 15 | vault_0_mint | read | |
| 16 | vault_1_mint | read | |

Remaining accounts: reward accounts, passed through unchecked [SRC]. [DOCS] describes three per active reward: reward vault (mut), recipient token account (mut), reward mint (UNVERIFIED, #14).

## 5) Close position: `close_position` [SRC proxy_close_position.rs; DOCS list matches]
No args.

| # | Account | Flags | Notes |
|---|---|---|---|
| 1 | nft_owner | mut, signer | receives closed-account lamports |
| 2 | position_nft_mint | mut | equals `personal_position.nft_mint` |
| 3 | position_nft_account | mut | associated token account of nft_owner; amount == 1 |
| 4 | personal_position | mut | PDA `[POSITION_SEED, position_nft_mint]`, `close = nft_owner` |
| 5 | system_program | read | |
| 6 | token_program | read | |

- Source has `metadata_account` and `token_program_2022` commented out. Do not add them unless a test shows Raydium needs them (UNVERIFIED, #15).
- [DOCS] says to append `personal_position.pool_id` to remaining accounts if the NFT account is frozen (UNVERIFIED, #15).
- [DOCS] says liquidity, owed fees, and owed rewards must all be zero first (UNVERIFIED, #15). Order: decrease to zero, collect (section 4), then close.

## 6) Create pool on devnet

### 6a. On-chain via CPI: `create_pool` [SRC proxy_initialize.rs; DOCS `CreatePool` list matches, 13 accounts]
Args (in order): `sqrt_price_x64: u128` (initial price; encoding UNVERIFIED, #7), `open_time: u64`.

| # | Account | Flags | Notes |
|---|---|---|---|
| 1 | pool_creator | mut, signer | |
| 2 | amm_config | read | must exist on the target cluster (see #2) |
| 3 | pool_state | mut | PDA `[POOL_SEED, amm_config, token_mint_0, token_mint_1]` |
| 4 | token_mint_0 | read | must be less than `token_mint_1` (constraint in source) |
| 5 | token_mint_1 | read | |
| 6 | token_vault_0 | mut | PDA `[POOL_VAULT_SEED, pool_state, token_mint_0]` |
| 7 | token_vault_1 | mut | PDA `[POOL_VAULT_SEED, pool_state, token_mint_1]` |
| 8 | observation_state | mut | no PDA in the proxy; source comment says create it off-chain first, then CLMM initializes it |
| 9 | tick_array_bitmap | mut | PDA `[POOL_TICK_ARRAY_BITMAP_SEED, pool_state]` |
| 10 | token_program_0 | read | program that owns mint 0 |
| 11 | token_program_1 | read | program that owns mint 1 |
| 12 | system_program | read | |
| 13 | rent | read | |

### 6b. Devnet pool via SDK script [DEMO createPool.ts; summarized]
1. `yarn install` in raydium-sdk-V2-demo [DEMO README].
2. Create a local `config.ts` from `config.ts.template` with your RPC URL and wallet path. Keep the wallet file outside the repo and never commit it.
3. Set the cluster to devnet in `config.ts`. The demo says to set the API host only when testing on devnet [DEMO README].
4. `const raydium = await initSdk({ loadToken: true })`.
5. `raydium.token.getTokenInfo(mint)` for both mints. The demo uses mainnet RAY and USDT mints, so replace them with your devnet test mints (UNVERIFIED, #4).
6. `const clmmConfigs = await raydium.api.getClmmConfigs()`. The demo uses `clmmConfigs[0]`; its `tick_spacing` and fee are UNVERIFIED (#3, #6). Devnet config endpoint per the demo: `api-v3-devnet.raydium.io/main/clmm-config` (UNVERIFIED, #3).
7. `raydium.clmm.createPool({ programId, mint1, mint2, ammConfig: {...cfg, id: new PublicKey(cfg.id), fundOwner: '', description: ''}, initialPrice: new Decimal(1), txVersion })`. The demo hard-codes `CLMM_PROGRAM_ID` (mainnet). For devnet, pass `DEVNET_PROGRAM_ID.CLMM_PROGRAM_ID` [DEMO].
8. `const { execute } = ...; const { txId } = await execute({ sendAndConfirm: true })`.
9. Devnet pools are not in the Raydium API. Use `getRpcPoolInfos` for lookups. New pools can take minutes to show up in the API [DEMO README].

### 6c. Devnet position
The demo's `openPosition.ts` was not reachable (UNVERIFIED, #5). For your own program, use section 3 (CPI), with tick indices aligned to the pool's tick spacing (UNVERIFIED, #6).

## 7) UNVERIFIED list (18 items)
1. Devnet CLMM program ID: [DOCS] `DRayAUgENGQBKVaX8owNhgzkEDyoHTGVEGHVJT1E9pfH` conflicts with [README] `devi51mZmdwUJGU9hjN27vEz64Gps7uUefqxg27EAtH`. Check which is an executable on devnet and which the SDK uses.
2. Devnet CLMM AmmConfig `CQYbhr6amxUER4p5SC44C63R4qw4NFc9Z4Db9vF4tZwG`: single source ([README]).
3. Devnet CLMM config API URL `api-v3-devnet.raydium.io/main/clmm-config`: single source ([DEMO] summary).
4. Devnet test-token creation script in the demo repo: not located, and the demo README does not list one.
5. Demo `src/clmm/openPosition.ts` contents and path: raw URL returned 404.
6. `tick_spacing` and fee for `getClmmConfigs()[0]` on devnet, and the tick alignment rule.
7. `sqrt_price_x64` encoding for initial price: the math page (`algorithms/clmm-math`) was not read.
8. Seed constant values (`POOL_SEED`, `POOL_VAULT_SEED`, `POSITION_SEED`, `TICK_ARRAY_SEED`, `POOL_TICK_ARRAY_BITMAP_SEED`): source uses the constants; literal strings "pool", "pool_vault", "position", "tick_array" come only from [DOCS].
9. `personal_position` PDA program in the open proxy: summary says it is derived under the proxy's own program ID (no `seeds::program`), but close and decrease constrain it under `clmm_program`. Likely a mismatch. Check before use.
10. Open position remaining accounts: `remaining_accounts[0]` = `tick_array_bitmap_extension` [DOCS only].
11. `AmmConfig` PDA seed byte encoding (`"amm_config"` plus u16 index): [DOCS] does not give the layout.
12. `ObservationState` seeds `["observation", pool]` and `tick_array_bitmap_extension` seeds `["pool_tick_array_bitmap_extension", pool]`: [DOCS] only.
13. `CreateCustomizablePoolV2` params, `seed_index` (u16, non-zero) and its account list: [DOCS] only, not in fetched source.
14. Reward remaining-account layout for decrease (three per reward): [DOCS] only.
15. Close preconditions (zero liquidity, owed fees, owed rewards), frozen-NFT remaining account, and whether `metadata_account` / `token_program_2022` are needed: [DOCS] or commented-out source only.
16. Decrease with `liquidity = 0` collects fees, and `DecreaseLiquidityV2` is the only fee and reward collection path: [DOCS] only.
17. `increase_liquidity_v2` args (`liquidity`, `amount_0_max`, `amount_1_max`, `base_flag`) and its 15-account list: [DOCS] only. `proxy_increase_liquidity.rs` was not fetched.
18. Build versions and devnet feature flag: solana-cli 1.17.0 and anchor-cli 0.29.0 [README summary]. The README gives a devnet build feature for the CPMM example only, none for CLMM.
