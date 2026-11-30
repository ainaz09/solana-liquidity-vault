//! Raydium CLMM calls from the vault (weeks 12-13).
//!
//! The vault never signs with a private key: it calls Raydium through `invoke_signed`,
//! and the config PDA is the signer for the accounts it controls.
//!
//! Account order and flags come from docs/week11-raydium-clmm-notes.md.
//! UNVERIFIED items are marked; check them on devnet before relying on them.

use anchor_lang::prelude::*;
use anchor_lang::solana_program::{
    hash::hash,
    instruction::{AccountMeta, Instruction},
    program::invoke_signed,
};

use crate::VaultError;

/// UNVERIFIED (notes item 1): two sources disagree on the devnet CLMM program id.
/// Replace with the id confirmed on devnet before deploying.
pub const RAYDIUM_CLMM_DEVNET_ID: &str = "DRayAUgENGQBKVaX8owNhgzkEDyoHTGVEGHVJT1E9pfH";

/// Anchor instruction discriminator: first 8 bytes of sha256("global:<name>").
pub fn discriminator(name: &str) -> [u8; 8] {
    let h = hash(format!("global:{name}").as_bytes()).to_bytes();
    let mut out = [0u8; 8];
    out.copy_from_slice(&h[..8]);
    out
}

/// Builds and runs one Raydium CLMM instruction.
///
/// `accounts` must be in the order Raydium expects; `flags` gives (writable, signer) for each.
/// The config PDA is marked as signer by `signer_seeds` (invoke_signed), not by the caller.
pub fn invoke_clmm<'info>(
    clmm_program: &AccountInfo<'info>,
    name: &str,
    args: Vec<u8>,
    accounts: &[AccountInfo<'info>],
    flags: &[(bool, bool)],
    signer_seeds: &[&[&[u8]]],
) -> Result<()> {
    require!(accounts.len() == flags.len(), VaultError::RaydiumAccountsMismatch);

    let mut data = discriminator(name).to_vec();
    data.extend_from_slice(&args);

    let metas: Vec<AccountMeta> = accounts
        .iter()
        .zip(flags.iter())
        .map(|(a, (writable, signer))| AccountMeta {
            pubkey: *a.key,
            is_writable: *writable,
            is_signer: *signer,
        })
        .collect();

    let ix = Instruction {
        program_id: *clmm_program.key,
        accounts: metas,
        data,
    };

    let mut infos: Vec<AccountInfo<'info>> = accounts.to_vec();
    infos.push(clmm_program.clone());
    invoke_signed(&ix, &infos, signer_seeds)?;
    Ok(())
}

/// swap_v2 args: amount, other_amount_threshold (the slippage limit: minimum output when
/// is_base_input = true), sqrt_price_limit_x64, is_base_input.
#[derive(AnchorSerialize)]
pub struct SwapArgs {
    pub amount: u64,
    pub other_amount_threshold: u64,
    pub sqrt_price_limit_x64: u128,
    pub is_base_input: bool,
}

/// open_position_v2 args, in source order. `with_metadata` is spelled `with_matedata` in the source.
#[derive(AnchorSerialize, AnchorDeserialize)]
pub struct OpenPositionArgs {
    pub tick_lower_index: i32,
    pub tick_upper_index: i32,
    pub tick_array_lower_start_index: i32,
    pub tick_array_upper_start_index: i32,
    pub liquidity: u128,
    pub amount_0_max: u64,
    pub amount_1_max: u64,
    pub with_metadata: bool,
    pub base_flag: Option<bool>,
}

/// decrease_liquidity_v2 args. Week 13 collects fees with liquidity = 0 (docs item 16, UNVERIFIED).
#[derive(AnchorSerialize)]
pub struct DecreaseArgs {
    pub liquidity: u128,
    pub amount_0_min: u64,
    pub amount_1_min: u64,
}

pub fn serialize_args<T: AnchorSerialize>(args: &T) -> Result<Vec<u8>> {
    args.try_to_vec()
        .map_err(|_| error!(VaultError::RaydiumBadArgs))
}

pub fn clmm_program_id() -> Pubkey {
    RAYDIUM_CLMM_DEVNET_ID
        .parse()
        .expect("constant program id is valid base58")
}

/// SPL token accounts store the owner at bytes 32..64. Refuse accounts the vault does not own,
/// so a call can only move the vault's own token accounts.
pub fn require_vault_owned(account: &AccountInfo, config: &Pubkey) -> Result<()> {
    let data = account.try_borrow_data()?;
    require!(data.len() >= 64, VaultError::WrongOwner);
    require!(&data[32..64] == config.as_ref(), VaultError::WrongOwner);
    Ok(())
}

/// Flags (writable, signer) for swap_v2, in the order from the notes (section 2).
/// Index 0 is the payer: the config PDA, which signs for the vault.
pub const SWAP_FLAGS: [(bool, bool); 13] = [
    (false, true),  // 1 payer (config PDA)
    (false, false), // 2 amm_config
    (true, false),  // 3 pool_state
    (true, false),  // 4 input_token_account (vault)
    (true, false),  // 5 output_token_account (vault)
    (true, false),  // 6 input_vault
    (true, false),  // 7 output_vault
    (true, false),  // 8 observation_state
    (false, false), // 9 token_program
    (false, false), // 10 token_program_2022
    (false, false), // 11 memo_program
    (false, false), // 12 input_vault_mint
    (false, false), // 13 output_vault_mint
];

/// Flags for open_position_v2 (22 accounts, notes section 3).
/// Index 0 is the admin payer (signs the outer transaction). Index 2 is the new position NFT mint,
/// which the client generates and signs; the vault only forwards that signature.
pub const OPEN_FLAGS: [(bool, bool); 22] = [
    (true, true),   // 1 payer (admin)
    (false, false), // 2 position_nft_owner (config PDA, read only)
    (true, true),   // 3 position_nft_mint (client signs at creation)
    (true, false),  // 4 position_nft_account
    (true, false),  // 5 metadata_account
    (true, false),  // 6 pool_state
    (true, false),  // 7 protocol_position
    (true, false),  // 8 tick_array_lower
    (true, false),  // 9 tick_array_upper
    (true, false),  // 10 personal_position (UNVERIFIED seeds, notes item 9)
    (true, false),  // 11 token_account_0
    (true, false),  // 12 token_account_1
    (true, false),  // 13 token_vault_0
    (true, false),  // 14 token_vault_1
    (false, false), // 15 rent
    (false, false), // 16 system_program
    (false, false), // 17 token_program
    (false, false), // 18 associated_token_program
    (false, false), // 19 metadata_program
    (false, false), // 20 token_program_2022
    (false, false), // 21 vault_0_mint
    (false, false), // 22 vault_1_mint
];

/// Flags for decrease_liquidity_v2 (16 accounts, notes section 4).
/// Index 0 is nft_owner: the config PDA, which owns the position NFT.
pub const DECREASE_FLAGS: [(bool, bool); 16] = [
    (false, true),  // 1 nft_owner (config PDA)
    (false, false), // 2 nft_account
    (true, false),  // 3 personal_position
    (true, false),  // 4 pool_state
    (true, false),  // 5 protocol_position
    (true, false),  // 6 token_vault_0
    (true, false),  // 7 token_vault_1
    (true, false),  // 8 tick_array_lower
    (true, false),  // 9 tick_array_upper
    (true, false),  // 10 recipient_token_account_0 (vault)
    (true, false),  // 11 recipient_token_account_1 (vault)
    (false, false), // 12 token_program
    (false, false), // 13 token_program_2022
    (false, false), // 14 memo_program
    (false, false), // 15 vault_0_mint
    (false, false), // 16 vault_1_mint
];

/// Flags for close_position (6 accounts, notes section 5).
pub const CLOSE_FLAGS: [(bool, bool); 6] = [
    (true, true),   // 1 nft_owner (config PDA; receives the closed account's lamports)
    (true, false),  // 2 position_nft_mint
    (true, false),  // 3 position_nft_account
    (true, false),  // 4 personal_position
    (false, false), // 5 system_program
    (false, false), // 6 token_program
];
