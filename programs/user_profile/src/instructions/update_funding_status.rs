use anchor_lang::prelude::*;
use crate::state::*;
use crate::errors::ProfileError;

/// Called by the backend to update simulated equity after a trade resolves.
/// Evaluates 10% total DD and 5% daily DD. Auto-breaches if exceeded.
pub fn handler(ctx: Context<UpdateFundingStatus>, new_status: u8, profit_or_loss: i64) -> Result<()> {
    let profile = &mut ctx.accounts.user_profile;
    require!(
        profile.funded_status == FundedStatus::Evaluation || profile.funded_status == FundedStatus::Funded,
        ProfileError::FundedInactive
    );
    
    // Update equity
    if profit_or_loss >= 0 {
        profile.current_equity = profile.current_equity.checked_add(profit_or_loss as u64).unwrap();
        if profile.current_equity > profile.peak_equity {
            profile.peak_equity = profile.current_equity;
        }
    } else {
        let loss = profit_or_loss.abs() as u64;
        profile.current_equity = profile.current_equity.checked_sub(loss).unwrap_or(0);
        
        // Track daily loss
        if profile.current_equity < profile.daily_starting_equity {
            profile.daily_loss = profile.daily_starting_equity.checked_sub(profile.current_equity).unwrap();
        }
    }
    
    // Drawdown evaluation
    // 10% Max Total DD
    let max_dd_amount = (profile.reference_capital as u128 * 1000) / 10000;
    // 5% Max Daily DD
    let max_daily_dd_amount = (profile.reference_capital as u128 * 500) / 10000;
    
    let is_breached = if profile.current_equity as u128 <= (profile.reference_capital as u128 - max_dd_amount) {
        true
    } else if profile.daily_loss as u128 >= max_daily_dd_amount {
        true
    } else {
        false
    };
    
    if is_breached {
        profile.funded_status = FundedStatus::Breached;
        msg!("Account {} breached criteria. Equity: {}", profile.owner, profile.current_equity);
    } else {
        let status = match new_status {
            0 => FundedStatus::Inactive,
            1 => FundedStatus::Evaluation,
            2 => FundedStatus::Funded,
            3 => FundedStatus::Completed,
            4 => FundedStatus::Breached,
            _ => return Err(ProgramError::InvalidArgument.into()),
        };
        
        // If passing evaluation
        if profile.funded_status == FundedStatus::Evaluation && status == FundedStatus::Funded {
            profile.funded_passed_at = Clock::get()?.unix_timestamp;
            // Reset peak and daily values for funded stage
            profile.peak_equity = profile.reference_capital;
            profile.current_equity = profile.reference_capital;
            profile.daily_starting_equity = profile.reference_capital;
            profile.daily_loss = 0;
            msg!("Account {} passed evaluation!", profile.owner);
        }
        
        profile.funded_status = status;
    }
    
    Ok(())
}

#[derive(Accounts)]
pub struct UpdateFundingStatus<'info> {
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
