use anchor_lang::prelude::*;
use anchor_spl::token::{Mint, Token, TokenAccount};

declare_id!("Stake11111111111111111111111111111111111111");

/// Week 8: vault skeleton.
///
/// Accounts (all owned by this program):
/// - Config        PDA ["config", admin]          settings: admin, deposit mint, share mint, totals
/// - share_mint    PDA ["share_mint", config]     share token, minted only by the program (authority = config PDA)
/// - vault_token   PDA ["vault", config]          token account that physically holds deposits (authority = config PDA)
/// - UserPosition  PDA ["position", config, user] per-user card: how many shares the user holds
///
/// PDAs have no private key, so only this program can sign for them.
#[program]
pub mod liquidity_vault {
    use super::*;

    /// Creates the vault: settings, share mint and token storage.
    pub fn initialize_vault(ctx: Context<InitializeVault>) -> Result<()> {
        let config = &mut ctx.accounts.config;
        config.admin = ctx.accounts.admin.key();
        config.deposit_mint = ctx.accounts.deposit_mint.key();
        config.share_mint = ctx.accounts.share_mint.key();
        config.vault_token = ctx.accounts.vault_token.key();
        config.total_shares = 0;
        config.bump = ctx.bumps.config;

        msg!("vault created for admin {}", config.admin);
        Ok(())
    }

    /// Creates the user's card. The address is derived from (config, user),
    /// so the card can always be found without storing a list of users.
    pub fn open_position(ctx: Context<OpenPosition>) -> Result<()> {
        let position = &mut ctx.accounts.position;
        position.owner = ctx.accounts.user.key();
        position.config = ctx.accounts.config.key();
        position.shares = 0;
        position.bump = ctx.bumps.position;
        Ok(())
    }
}

#[account]
#[derive(InitSpace)]
pub struct Config {
    pub admin: Pubkey,
    pub deposit_mint: Pubkey,
    pub share_mint: Pubkey,
    pub vault_token: Pubkey,
    /// Total share tokens issued. Kept here so deposits and withdrawals do not need to scan anything.
    pub total_shares: u64,
    pub bump: u8,
}

#[account]
#[derive(InitSpace)]
pub struct UserPosition {
    pub owner: Pubkey,
    pub config: Pubkey,
    /// Share tokens this user owns (the user's share of the pool).
    pub shares: u64,
    pub bump: u8,
}

#[derive(Accounts)]
pub struct InitializeVault<'info> {
    #[account(mut)]
    pub admin: Signer<'info>,

    pub deposit_mint: Account<'info, Mint>,

    #[account(
        init,
        payer = admin,
        space = 8 + Config::INIT_SPACE,
        seeds = [b"config", admin.key().as_ref()],
        bump
    )]
    pub config: Account<'info, Config>,

    /// Share token: its mint authority is the config PDA, so only the program can mint it.
    #[account(
        init,
        payer = admin,
        mint::decimals = deposit_mint.decimals,
        mint::authority = config,
        seeds = [b"share_mint", config.key().as_ref()],
        bump
    )]
    pub share_mint: Account<'info, Mint>,

    /// Token storage: its owner is the config PDA, so only the program can move tokens out.
    #[account(
        init,
        payer = admin,
        token::mint = deposit_mint,
        token::authority = config,
        seeds = [b"vault", config.key().as_ref()],
        bump
    )]
    pub vault_token: Account<'info, TokenAccount>,

    pub token_program: Program<'info, Token>,
    pub system_program: Program<'info, System>,
}

#[derive(Accounts)]
pub struct OpenPosition<'info> {
    #[account(mut)]
    pub user: Signer<'info>,

    pub config: Account<'info, Config>,

    #[account(
        init,
        payer = user,
        space = 8 + UserPosition::INIT_SPACE,
        seeds = [b"position", config.key().as_ref(), user.key().as_ref()],
        bump
    )]
    pub position: Account<'info, UserPosition>,

    pub system_program: Program<'info, System>,
}
