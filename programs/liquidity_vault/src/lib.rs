use anchor_lang::prelude::*;
use anchor_spl::associated_token::AssociatedToken;
use anchor_spl::token::{self, Burn, Mint, MintTo, Token, TokenAccount, Transfer};

pub mod raydium;

use raydium::{
    invoke_clmm, require_vault_owned, serialize_args, DecreaseArgs, OpenPositionArgs, SwapArgs,
    CLOSE_FLAGS, DECREASE_FLAGS, OPEN_FLAGS, SWAP_FLAGS,
};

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
        config.open_positions = 0;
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
        require!(ctx.accounts.config.open_positions == 0, VaultError::FundsDeployed);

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

    /// Withdraw (week 10): the user returns share tokens and receives their part of the vault.
    ///   assets = shares * total_assets / total_shares
    /// The share tokens are burned by the user (user signs). The tokens leave the vault
    /// by a Token-program transfer that the config PDA signs (CPI with PDA signature).
    pub fn withdraw(ctx: Context<Withdraw>, shares: u64) -> Result<()> {
        require!(shares > 0, VaultError::ZeroAmount);
        require!(ctx.accounts.config.open_positions == 0, VaultError::FundsDeployed);
        require!(
            ctx.accounts.position.shares >= shares,
            VaultError::InsufficientShares
        );

        let total_shares = ctx.accounts.config.total_shares;
        let total_assets = ctx.accounts.vault_token.amount;
        require!(total_shares > 0, VaultError::InsufficientShares);

        let assets_u128 = (shares as u128)
            .checked_mul(total_assets as u128)
            .ok_or(VaultError::MathOverflow)?
            .checked_div(total_shares as u128)
            .ok_or(VaultError::MathOverflow)?;
        let assets = u64::try_from(assets_u128).map_err(|_| VaultError::MathOverflow)?;
        require!(assets > 0, VaultError::ZeroAmount);

        // 1) Burn the user's share tokens. The user signs.
        token::burn(
            CpiContext::new(
                ctx.accounts.token_program.to_account_info(),
                Burn {
                    mint: ctx.accounts.share_mint.to_account_info(),
                    from: ctx.accounts.user_share_token.to_account_info(),
                    authority: ctx.accounts.user.to_account_info(),
                },
            ),
            shares,
        )?;

        // 2) Return tokens: vault -> user. The config PDA signs, because the vault is owned by it.
        let admin_key = ctx.accounts.config.admin;
        let bump = ctx.accounts.config.bump;
        let signer_seeds: &[&[&[u8]]] = &[&[b"config", admin_key.as_ref(), &[bump]]];
        token::transfer(
            CpiContext::new_with_signer(
                ctx.accounts.token_program.to_account_info(),
                Transfer {
                    from: ctx.accounts.vault_token.to_account_info(),
                    to: ctx.accounts.user_deposit_token.to_account_info(),
                    authority: ctx.accounts.config.to_account_info(),
                },
                signer_seeds,
            ),
            assets,
        )?;

        // 3) Bookkeeping.
        let config = &mut ctx.accounts.config;
        config.total_shares = config
            .total_shares
            .checked_sub(shares)
            .ok_or(VaultError::MathOverflow)?;
        let position = &mut ctx.accounts.position;
        position.shares = position
            .shares
            .checked_sub(shares)
            .ok_or(VaultError::MathOverflow)?;

        msg!("burned {} shares, returned {} tokens", shares, assets);
        Ok(())
    }

    /// Week 12: second token storage for the pool's other token (owned by the config PDA).
    pub fn create_second_vault(ctx: Context<CreateSecondVault>) -> Result<()> {
        msg!("second vault for mint {}", ctx.accounts.mint_b.key());
        Ok(())
    }

    /// Week 12: swap through Raydium CLMM. The vault is the swapper; the config PDA signs.
    /// `remaining_accounts` = the 13 swap_v2 accounts in order, then tick arrays.
    /// other_amount_threshold is the slippage limit: the minimum amount to receive.
    pub fn clmm_swap(
        ctx: Context<ClmmCall>,
        amount: u64,
        other_amount_threshold: u64,
        sqrt_price_limit_x64: u128,
        is_base_input: bool,
    ) -> Result<()> {
        require!(amount > 0, VaultError::ZeroAmount);
        let accounts = &ctx.remaining_accounts[..];
        require!(
            accounts.len() >= SWAP_FLAGS.len(),
            VaultError::RaydiumAccountsMissing
        );
        let config_key = ctx.accounts.config.key();
        require!(*accounts[0].key == config_key, VaultError::BadAccountOrder);
        // input (3) and output (4) token accounts must be the vault's own accounts
        require_vault_owned(&accounts[3], &config_key)?;
        require_vault_owned(&accounts[4], &config_key)?;

        let mut flags = SWAP_FLAGS.to_vec();
        flags.extend(std::iter::repeat((true, false)).take(accounts.len() - SWAP_FLAGS.len()));

        let (admin, bump) = (ctx.accounts.config.admin, ctx.accounts.config.bump);
        let seeds: &[&[&[u8]]] = &[&[b"config", admin.as_ref(), &[bump]]];
        let args = serialize_args(&SwapArgs {
            amount,
            other_amount_threshold,
            sqrt_price_limit_x64,
            is_base_input,
        })?;
        invoke_clmm(
            &ctx.accounts.raydium_clmm.to_account_info(),
            "swap_v2",
            args,
            accounts,
            &flags,
            seeds,
        )
    }

    /// Week 13: open a CLMM position in [tick_lower, tick_upper]. The admin pays; the position NFT
    /// is owned by the config PDA. `remaining_accounts` = the 22 accounts in order (notes section 3).
    pub fn clmm_open_position(ctx: Context<ClmmCall>, args: OpenPositionArgs) -> Result<()> {
        require!(args.liquidity > 0, VaultError::ZeroAmount);
        let accounts = &ctx.remaining_accounts[..];
        require!(
            accounts.len() == OPEN_FLAGS.len(),
            VaultError::RaydiumAccountsMissing
        );
        require!(*accounts[0].key == ctx.accounts.admin.key(), VaultError::BadAccountOrder);
        require!(*accounts[1].key == ctx.accounts.config.key(), VaultError::BadAccountOrder);

        let (admin, bump) = (ctx.accounts.config.admin, ctx.accounts.config.bump);
        let seeds: &[&[&[u8]]] = &[&[b"config", admin.as_ref(), &[bump]]];
        let data = serialize_args(&args)?;
        invoke_clmm(
            &ctx.accounts.raydium_clmm.to_account_info(),
            "open_position_v2",
            data,
            accounts,
            &OPEN_FLAGS,
            seeds,
        )?;

        let config = &mut ctx.accounts.config;
        config.open_positions = config
            .open_positions
            .checked_add(1)
            .ok_or(VaultError::MathOverflow)?;
        Ok(())
    }

    /// Week 13: collect fees. Calls decrease_liquidity_v2 with liquidity = 0 (notes item 16, UNVERIFIED).
    /// `remaining_accounts` = the 16 accounts in order (notes section 4), then reward accounts.
    pub fn clmm_collect_fees(
        ctx: Context<ClmmCall>,
        amount_0_min: u64,
        amount_1_min: u64,
    ) -> Result<()> {
        let accounts = &ctx.remaining_accounts[..];
        require!(
            accounts.len() >= DECREASE_FLAGS.len(),
            VaultError::RaydiumAccountsMissing
        );
        let config_key = ctx.accounts.config.key();
        require!(*accounts[0].key == config_key, VaultError::BadAccountOrder);
        require_vault_owned(&accounts[9], &config_key)?;
        require_vault_owned(&accounts[10], &config_key)?;

        let mut flags = DECREASE_FLAGS.to_vec();
        flags.extend(std::iter::repeat((true, false)).take(accounts.len() - DECREASE_FLAGS.len()));

        let (admin, bump) = (ctx.accounts.config.admin, ctx.accounts.config.bump);
        let seeds: &[&[&[u8]]] = &[&[b"config", admin.as_ref(), &[bump]]];
        let args = serialize_args(&DecreaseArgs {
            liquidity: 0,
            amount_0_min,
            amount_1_min,
        })?;
        invoke_clmm(
            &ctx.accounts.raydium_clmm.to_account_info(),
            "decrease_liquidity_v2",
            args,
            accounts,
            &flags,
            seeds,
        )
    }

    /// Week 13: close the position. Liquidity and owed fees must be zero first (collect, then close).
    /// `remaining_accounts` = the 6 accounts in order (notes section 5).
    pub fn clmm_close_position(ctx: Context<ClmmCall>) -> Result<()> {
        let accounts = &ctx.remaining_accounts[..];
        require!(
            accounts.len() == CLOSE_FLAGS.len(),
            VaultError::RaydiumAccountsMissing
        );
        require!(*accounts[0].key == ctx.accounts.config.key(), VaultError::BadAccountOrder);

        let (admin, bump) = (ctx.accounts.config.admin, ctx.accounts.config.bump);
        let seeds: &[&[&[u8]]] = &[&[b"config", admin.as_ref(), &[bump]]];
        invoke_clmm(
            &ctx.accounts.raydium_clmm.to_account_info(),
            "close_position",
            Vec::new(),
            accounts,
            &CLOSE_FLAGS,
            seeds,
        )?;

        let config = &mut ctx.accounts.config;
        config.open_positions = config
            .open_positions
            .checked_sub(1)
            .ok_or(VaultError::MathOverflow)?;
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
    /// Number of Raydium CLMM positions the vault holds. While above zero, funds are in a pool
    /// and the share price (vault token balance only) would be wrong, so deposits and withdrawals
    /// are paused.
    pub open_positions: u32,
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
    #[msg("not enough shares")]
    InsufficientShares,
    #[msg("Raydium account list has the wrong length")]
    RaydiumAccountsMismatch,
    #[msg("Raydium account list is missing")]
    RaydiumAccountsMissing,
    #[msg("could not serialize Raydium arguments")]
    RaydiumBadArgs,
    #[msg("account is not owned by the vault")]
    WrongOwner,
    #[msg("account is not in the expected position")]
    BadAccountOrder,
    #[msg("funds are in a CLMM position: close positions before deposit or withdraw")]
    FundsDeployed,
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

#[derive(Accounts)]
pub struct Withdraw<'info> {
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

    #[account(mut, address = config.vault_token)]
    pub vault_token: Account<'info, TokenAccount>,

    #[account(
        mut,
        token::mint = config.deposit_mint,
        token::authority = user,
    )]
    pub user_deposit_token: Account<'info, TokenAccount>,

    #[account(
        mut,
        token::mint = share_mint,
        token::authority = user,
    )]
    pub user_share_token: Account<'info, TokenAccount>,

    #[account(
        mut,
        seeds = [b"position", config.key().as_ref(), user.key().as_ref()],
        bump = position.bump,
    )]
    pub position: Account<'info, UserPosition>,

    pub token_program: Program<'info, Token>,
}

#[derive(Accounts)]
pub struct CreateSecondVault<'info> {
    #[account(mut)]
    pub admin: Signer<'info>,

    #[account(
        seeds = [b"config", admin.key().as_ref()],
        bump = config.bump,
        has_one = admin,
    )]
    pub config: Account<'info, Config>,

    pub mint_b: Account<'info, Mint>,

    #[account(
        init,
        payer = admin,
        token::mint = mint_b,
        token::authority = config,
        seeds = [b"vault_b", config.key().as_ref(), mint_b.key().as_ref()],
        bump
    )]
    pub vault_b: Account<'info, TokenAccount>,

    pub token_program: Program<'info, Token>,
    pub system_program: Program<'info, System>,
}

/// Admin-only context for Raydium calls. The Raydium accounts come in `remaining_accounts`.
#[derive(Accounts)]
pub struct ClmmCall<'info> {
    pub admin: Signer<'info>,

    #[account(
        mut,
        seeds = [b"config", admin.key().as_ref()],
        bump = config.bump,
        has_one = admin,
    )]
    pub config: Account<'info, Config>,

    /// CHECK: checked against the Raydium CLMM program id below.
    #[account(address = raydium::clmm_program_id())]
    pub raydium_clmm: UncheckedAccount<'info>,
}
