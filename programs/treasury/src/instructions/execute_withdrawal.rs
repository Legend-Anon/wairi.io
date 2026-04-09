use anchor_lang::prelude::*;
use anchor_spl::token::{self, Token, TokenAccount, Transfer};
use crate::state::*;
use crate::errors::TreasuryError;

/// Executes a queued withdrawal if timelock has expired.
pub fn handler(ctx: Context<ExecuteWithdrawal>) -> Result<()> {
    let config = &mut ctx.accounts.treasury_config;
    require!(!config.paused, TreasuryError::TreasuryPaused);
    
    let withdrawal = &mut ctx.accounts.withdrawal_request;
    require!(!withdrawal.executed, TreasuryError::AlreadyExecuted);
    require!(!withdrawal.cancelled, TreasuryError::Cancelled);
    
    let clock = Clock::get()?;
    require!(clock.unix_timestamp >= withdrawal.unlocks_at, TreasuryError::TimelockNotExpired);
    
    require!(withdrawal.recipient == ctx.accounts.recipient_token_account.owner, TreasuryError::Unauthorized);
    
    withdrawal.executed = true;
    
    if withdrawal.request_type == WithdrawalType::FundedPayout {
        config.total_funded_paid = config.total_funded_paid.checked_add(withdrawal.amount).unwrap();
    }
    
    let config_bump = config.bump;
    let seeds = &[TREASURY_CONFIG_SEED, &[config_bump]];
    let signer_seeds = &[&seeds[..]];
    
    let transfer_ctx = CpiContext::new_with_signer(
        ctx.accounts.token_program.to_account_info(),
        Transfer {
            from: ctx.accounts.treasury_token_account.to_account_info(),
            to: ctx.accounts.recipient_token_account.to_account_info(),
            authority: ctx.accounts.treasury_config.to_account_info(),
        },
        signer_seeds,
    );
    token::transfer(transfer_ctx, withdrawal.amount)?;
    
    msg!(
        "Executed withdrawal {} of amount {} to {}",
        withdrawal.request_id,
        withdrawal.amount,
        withdrawal.recipient
    );
    Ok(())
}

#[derive(Accounts)]
pub struct ExecuteWithdrawal<'info> {
    // Admin or crank executes
    pub authority: Signer<'info>,
    
    #[account(
        mut,
        seeds = [TREASURY_CONFIG_SEED],
        bump = treasury_config.bump,
    )]
    pub treasury_config: Account<'info, TreasuryConfig>,
    
    #[account(
        mut,
        seeds = [WITHDRAWAL_SEED, &withdrawal_request.request_id.to_le_bytes()],
        bump = withdrawal_request.bump,
    )]
    pub withdrawal_request: Account<'info, WithdrawalRequest>,
    
    #[account(
        mut,
        constraint = treasury_token_account.key() == treasury_config.treasury_token_account,
    )]
    pub treasury_token_account: Account<'info, TokenAccount>,
    
    #[account(
        mut,
        constraint = recipient_token_account.owner == withdrawal_request.recipient,
        constraint = recipient_token_account.mint == treasury_config.usdc_mint,
    )]
    pub recipient_token_account: Account<'info, TokenAccount>,
    
    pub token_program: Program<'info, Token>,
}
