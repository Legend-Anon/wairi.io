use anchor_lang::prelude::*;
use anchor_spl::token::{self, Token, TokenAccount, Transfer};
use crate::state::*;
use crate::errors::TreasuryError;

/// Drains treasury to rescue address in an emergency.
pub fn handler(ctx: Context<EmergencyDrain>) -> Result<()> {
    let config = &ctx.accounts.treasury_config;
    require!(config.paused, TreasuryError::Unauthorized); // Must be paused first
    
    let amount = ctx.accounts.treasury_token_account.amount;
    require!(amount > 0, TreasuryError::InsufficientFunds);
    
    let config_bump = config.bump;
    let seeds = &[TREASURY_CONFIG_SEED, &[config_bump]];
    let signer_seeds = &[&seeds[..]];
    
    let transfer_ctx = CpiContext::new_with_signer(
        ctx.accounts.token_program.to_account_info(),
        Transfer {
            from: ctx.accounts.treasury_token_account.to_account_info(),
            to: ctx.accounts.rescue_token_account.to_account_info(),
            authority: ctx.accounts.treasury_config.to_account_info(),
        },
        signer_seeds,
    );
    token::transfer(transfer_ctx, amount)?;
    
    msg!("Emergency drain executed. Sent {} USDC to rescue address", amount);
    Ok(())
}

#[derive(Accounts)]
pub struct EmergencyDrain<'info> {
    pub admin: Signer<'info>,
    
    #[account(
        seeds = [TREASURY_CONFIG_SEED],
        bump = treasury_config.bump,
        constraint = treasury_config.admin == admin.key() @ TreasuryError::Unauthorized,
    )]
    pub treasury_config: Account<'info, TreasuryConfig>,
    
    #[account(
        mut,
        constraint = treasury_token_account.key() == treasury_config.treasury_token_account,
    )]
    pub treasury_token_account: Account<'info, TokenAccount>,
    
    #[account(
        mut,
        constraint = rescue_token_account.owner == treasury_config.rescue_address,
        constraint = rescue_token_account.mint == treasury_config.usdc_mint,
    )]
    pub rescue_token_account: Account<'info, TokenAccount>,
    
    pub token_program: Program<'info, Token>,
}
