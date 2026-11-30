use anchor_lang::prelude::*;
use anchor_spl::associated_token::AssociatedToken;
use anchor_spl::token::{self, Mint, MintTo, Token, TokenAccount, Transfer};

declare_id!("Stake11111111111111111111111111111111111111");

/// Share price rule (course week 9):
///   first deposit: shares = amount
///   later:         shares = amount * total_shares / total_assets
/// where total_assets = tokens currently held by the vault.
/// This keeps every share equal to the same fraction of the pool, so late depositors
/// cannot take a share of earnings that were earned before they arrived.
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

    /// Creates the user's card. The address is derived from (config, user).
    pub fn open_position(ctx: Context<OpenPosition>) -> Result<()> {
        let position = &mut ctx.accounts.position;
        position.owner = ctx.accounts.user.key();
        position.config = ctx.accounts.config.key();
        position.shares = 0;
        position.bump = ctx.bumps.position;
        Ok(())
    }

    /// Deposit: the user moves tokens into the vault and receives share tokens.
    pub fn deposit(ctx: Context<Deposit>, amount: u64) -> Result<()> {
        require!(amount > 0, VaultError::ZeroAmount);

        let total_shares = ctx.accounts.config.total_shares;
        // Balance before this deposit: this is the "total assets" the new shares are priced against.
        let total_assets = ctx.accounts.vault_token.amount;

        let shares: u64 = if total_shares == 0 || total_assets == 0 {
            amount
        } else {
            let s = (amount as u128)
                .checked_mul(total_shares as u128)
                .ok_or(VaultError::MathOverflow)?
                .checked_div(total_assets as u128)
                .ok_or(VaultError::MathOverflow)?;
            u64::try_from(s).map_err(|_| VaultError::MathOverflow)?
        };
        require!(shares > 0, VaultError::ZeroShares);

        // 1) Tokens: user -> vault. The user signs, so this is a plain transfer.
        token::transfer(
            CpiContext::new(
                ctx.accounts.token_program.to_account_info(),
                Transfer {
                    from: ctx.accounts.user_deposit_token.to_account_info(),
                    to: ctx.accounts.vault_token.to_account_info(),
                    authority: ctx.accounts.user.to_account_info(),
                },
            ),
            amount,
        )?;

        // 2) Shares: the program mints to the user. The config PDA signs as mint authority.
        let admin_key = ctx.accounts.config.admin;
        let bump = ctx.accounts.config.bump;
        let signer_seeds: &[&[&[u8]]] = &[&[b"config", admin_key.as_ref(), &[bump]]];
        token::mint_to(
            CpiContext::new_with_signer(
                ctx.accounts.token_program.to_account_info(),
                MintTo {
                    mint: ctx.accounts.share_mint.to_account_info(),
                    to: ctx.accounts.user_share_token.to_account_info(),
                    authority: ctx.accounts.config.to_account_info(),
                },
                signer_seeds,
            ),
            shares,
        )?;

        // 3) Bookkeeping: totals in Config and the user's card.
        let config = &mut ctx.accounts.config;
        config.total_shares = config
            .total_shares
            .checked_add(shares)
            .ok_or(VaultError::MathOverflow)?;

        let position = &mut ctx.accounts.position;
        position.shares = position
            .shares
            .checked_add(shares)
            .ok_or(VaultError::MathOverflow)?;

        msg!("deposited {} tokens, minted {} shares", amount, shares);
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
    /// Total share tokens issued.
    pub total_shares: u64,
    pub bump: u8,
}

#[account]
#[derive(InitSpace)]
pub struct UserPosition {
    pub owner: Pubkey,
    pub config: Pubkey,
    /// Share tokens this user owns.
    pub shares: u64,
    pub bump: u8,
}

#[error_code]
pub enum VaultError {
    #[msg("amount must be greater than zero")]
    ZeroAmount,
    #[msg("deposit too small: it would mint zero shares")]
    ZeroShares,
    #[msg("arithmetic overflow")]
    MathOverflow,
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

    /// Share token: mint authority is the config PDA, so only the program can mint.
    #[account(
        init,
        payer = admin,
        mint::decimals = deposit_mint.decimals,
        mint::authority = config,
        seeds = [b"share_mint", config.key().as_ref()],
        bump
    )]
    pub share_mint: Account<'info, Mint>,

    /// Token storage: owner is the config PDA, so only the program can move tokens out.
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

#[derive(Accounts)]
pub struct Deposit<'info> {
    #[account(mut)]
    pub user: Signer<'info>,

    #[account(
        mut,
        seeds = [b"config", config.admin.as_ref()],
        bump = config.bump,
    )]
    pub config: Account<'info, Config>,

    #[account(mut, address = config.share_mint)]
    pub share_mint: Account<'info, Mint>,

    #[account(
        mut,
        address = config.vault_token,
    )]
    pub vault_token: Account<'info, TokenAccount>,

    /// The user's token account for the deposit mint.
    #[account(
        mut,
        token::mint = config.deposit_mint,
        token::authority = user,
    )]
    pub user_deposit_token: Account<'info, TokenAccount>,

    /// The user's share token account (created if missing).
    #[account(
        init_if_needed,
        payer = user,
        associated_token::mint = share_mint,
        associated_token::authority = user,
    )]
    pub user_share_token: Account<'info, TokenAccount>,

    #[account(
        mut,
        seeds = [b"position", config.key().as_ref(), user.key().as_ref()],
        bump = position.bump,
    )]
    pub position: Account<'info, UserPosition>,

    pub token_program: Program<'info, Token>,
    pub associated_token_program: Program<'info, AssociatedToken>,
    pub system_program: Program<'info, System>,
}
