use anchor_lang::prelude::*;
use anchor_spl::token::{self, Token, TokenAccount, Transfer};
use crate::state::*;
use crate::errors::VaultError;

/// User deposits USDC into the vault, increasing their available balance.
pub fn handler(ctx: Context<Deposit>, amount: u64) -> Result<()> {
    let config = &ctx.accounts.vault_config;
    require!(!config.paused, VaultError::VaultPaused);
    require!(amount > 0, VaultError::ZeroDeposit);
    
    // Transfer USDC from user → vault
    let transfer_ctx = CpiContext::new(
        ctx.accounts.token_program.to_account_info(),
        Transfer {
            from: ctx.accounts.user_token_account.to_account_info(),
            to: ctx.accounts.vault_token_account.to_account_info(),
            authority: ctx.accounts.user.to_account_info(),
        },
    );
    token::transfer(transfer_ctx, amount)?;
    
    // Update user balance
    let balance = &mut ctx.accounts.user_balance;
    balance.owner = ctx.accounts.user.key();
    balance.deposited = balance.deposited.checked_add(amount).ok_or(VaultError::MathOverflow)?;
    balance.available = balance.available.checked_add(amount).ok_or(VaultError::MathOverflow)?;
    balance.bump = ctx.bumps.user_balance;
    
    // Update global stats
    let config = &mut ctx.accounts.vault_config;
    config.total_deposited = config.total_deposited.checked_add(amount).ok_or(VaultError::MathOverflow)?;
    
    msg!("Deposited {} USDC for user {}", amount, ctx.accounts.user.key());
    Ok(())
}

#[derive(Accounts)]
pub struct Deposit<'info> {
    #[account(mut)]
    pub user: Signer<'info>,
    
    #[account(
        mut,
        seeds = [VAULT_CONFIG_SEED],
        bump = vault_config.bump,
    )]
    pub vault_config: Account<'info, VaultConfig>,
    
    #[account(
        init_if_needed,
        payer = user,
        space = 8 + UserBalance::INIT_SPACE,
        seeds = [USER_BALANCE_SEED, user.key().as_ref()],
        bump,
    )]
    pub user_balance: Account<'info, UserBalance>,
    
    /// User's USDC token account (source)
    #[account(
        mut,
        constraint = user_token_account.owner == user.key(),
        constraint = user_token_account.mint == vault_config.usdc_mint,
    )]
    pub user_token_account: Account<'info, TokenAccount>,
    
    /// Vault's USDC token account (destination)
    #[account(
        mut,
        constraint = vault_token_account.key() == vault_config.vault_token_account,
    )]
    pub vault_token_account: Account<'info, TokenAccount>,
    
    pub token_program: Program<'info, Token>,
    pub system_program: Program<'info, System>,
}
