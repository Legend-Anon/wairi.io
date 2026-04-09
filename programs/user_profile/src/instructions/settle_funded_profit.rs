use anchor_lang::prelude::*;
use crate::state::*;
use crate::errors::ProfileError;

/// Called by the backend to settle profit and queue it in the treasury.
pub fn handler(ctx: Context<SettleFundedProfit>) -> Result<()> {
    let profile = &mut ctx.accounts.user_profile;
    require!(profile.funded_status == FundedStatus::Funded, ProfileError::FundedInactive);
    
    let profit = profile.current_equity.checked_sub(profile.reference_capital).unwrap_or(0);
    require!(profit > 0, ProfileError::MathOverflow);
    
    // For free accounts, evaluate payout cap
    let mut payout_amount = profit;
    if profile.free_payout_cap > 0 {
        let remaining_allowance = profile.free_payout_cap.checked_sub(profile.free_payout_claimed).unwrap_or(0);
        if payout_amount > remaining_allowance {
            payout_amount = remaining_allowance;
        }
    }
    
    profile.free_payout_claimed = profile.free_payout_claimed.checked_add(payout_amount).unwrap();
    profile.total_profit_settled = profile.total_profit_settled.checked_add(payout_amount).unwrap();
    
    // Reset account balance to reference capital
    profile.current_equity = profile.reference_capital;
    profile.peak_equity = profile.reference_capital;
    profile.daily_starting_equity = profile.reference_capital;
    profile.daily_loss = 0;
    
    // We assume the treasury queue_withdrawal instruction will be called directly by the backend 
    // after this transaction succeeds, distributing 80% to user and 20% to treasury.
    // In a monolithic program, this would be a CPI. But to avoid circular dependencies, 
    // the backend will sequentially execute `settle_funded_profit` then `queue_withdrawal` in the same TX.
    
    msg!("Settled {} profit for funded account {}", payout_amount, profile.owner);
    Ok(())
}

#[derive(Accounts)]
pub struct SettleFundedProfit<'info> {
    pub authority: Signer<'info>, // Backend
    
    #[account(
        seeds = [PROFILE_CONFIG_SEED],
        bump = profile_config.config_bump,
        constraint = profile_config.admin == authority.key() @ ProfileError::Unauthorized,
    )]
    pub profile_config: Account<'info, ProfileConfig>,
    
    #[account(
        mut,
        seeds = [USER_PROFILE_SEED, user_profile.owner.as_ref()],
        bump = user_profile.bump,
    )]
    pub user_profile: Account<'info, UserProfile>,
}
