use anchor_lang::prelude::*;
use crate::state::*;
use crate::errors::TreasuryError;

/// Cancels a queued withdrawal. Admin only.
pub fn handler(ctx: Context<CancelWithdrawal>) -> Result<()> {
    let withdrawal = &mut ctx.accounts.withdrawal_request;
    require!(!withdrawal.executed, TreasuryError::AlreadyExecuted);
    require!(!withdrawal.cancelled, TreasuryError::Cancelled);
    
    withdrawal.cancelled = true;
    
    msg!("Cancelled withdrawal {}", withdrawal.request_id);
    Ok(())
}

#[derive(Accounts)]
pub struct CancelWithdrawal<'info> {
    pub admin: Signer<'info>,
    
    #[account(
        seeds = [TREASURY_CONFIG_SEED],
        bump = treasury_config.bump,
        constraint = treasury_config.admin == admin.key() @ TreasuryError::Unauthorized,
    )]
    pub treasury_config: Account<'info, TreasuryConfig>,
    
    #[account(
        mut,
        seeds = [WITHDRAWAL_SEED, &withdrawal_request.request_id.to_le_bytes()],
        bump = withdrawal_request.bump,
    )]
    pub withdrawal_request: Account<'info, WithdrawalRequest>,
}
