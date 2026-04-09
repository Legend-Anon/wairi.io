use anchor_lang::prelude::*;
use anchor_spl::token::{self, Token, TokenAccount, Transfer};
use crate::state::*;
use crate::errors::VaultError;

/// User withdraws available USDC balance back to their wallet.
pub fn handler(ctx: Context<Withdraw>, amount: u64) -> Result<()> {
    require!(amount > 0, VaultError::ZeroWithdrawal);
    
    let balance = &mut ctx.accounts.user_balance;
    require!(balance.available >= amount, VaultError::InsufficientBalance);
    
    // Deduct from available balance
    balance.available = balance.available.checked_sub(amount).ok_or(VaultError::MathOverflow)?;
    
    // Transfer USDC from vault → user using PDA signer seeds
    let config = &ctx.accounts.vault_config;
    let seeds = &[VAULT_CONFIG_SEED, &[config.bump]];
    let signer_seeds = &[&seeds[..]];
    
    let transfer_ctx = CpiContext::new_with_signer(
        ctx.accounts.token_program.to_account_info(),
        Transfer {
            from: ctx.accounts.vault_token_account.to_account_info(),
            to: ctx.accounts.user_token_account.to_account_info(),
            authority: ctx.accounts.vault_config.to_account_info(),
        },
        signer_seeds,
    );
    token::transfer(transfer_ctx, amount)?;
    
    // Update global stats
    let config = &mut ctx.accounts.vault_config;
    config.total_withdrawn = config.total_withdrawn.checked_add(amount).ok_or(VaultError::MathOverflow)?;
    
    msg!("Withdrawn {} USDC for user {}", amount, ctx.accounts.user.key());
    Ok(())
}

#[derive(Accounts)]
pub struct Withdraw<'info> {
    #[account(mut)]
    pub user: Signer<'info>,
    
    #[account(
        mut,
        seeds = [VAULT_CONFIG_SEED],
        bump = vault_config.bump,
    )]
    pub vault_config: Account<'info, VaultConfig>,
    
    #[account(
        mut,
        seeds = [USER_BALANCE_SEED, user.key().as_ref()],
        bump = user_balance.bump,
        constraint = user_balance.owner == user.key(),
    )]
    pub user_balance: Account<'info, UserBalance>,
    
    /// User's USDC token account (destination)
    #[account(
        mut,
        constraint = user_token_account.owner == user.key(),
        constraint = user_token_account.mint == vault_config.usdc_mint,
    )]
    pub user_token_account: Account<'info, TokenAccount>,
    
    /// Vault's USDC token account (source)
    #[account(
        mut,
        constraint = vault_token_account.key() == vault_config.vault_token_account,
    )]
    pub vault_token_account: Account<'info, TokenAccount>,
    
    pub token_program: Program<'info, Token>,
}
