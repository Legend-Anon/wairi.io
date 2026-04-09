use anchor_lang::prelude::*;
use crate::state::*;
use crate::errors::ProfileError;

/// Admin/Backend handles the USDC payment, then updates the profile state here.
pub fn handler(ctx: Context<PurchaseChallenge>, tier_index: u8) -> Result<()> {
    let profile = &mut ctx.accounts.user_profile;
    require!(
        profile.funded_status == FundedStatus::Inactive || profile.funded_status == FundedStatus::Breached,
        ProfileError::ActiveChallengeExists
    );
    
    profile.funded_tier = tier_index;
    
    // Tier 2: $10K, Tier 3: $25K, Tier 4: $50K, Tier 5: $100K, Tier 6: $200K
    let capital = match tier_index {
        2 => 10_000_000_000,
        3 => 25_000_000_000,
        4 => 50_000_000_000,
        5 => 100_000_000_000,
        6 => 200_000_000_000,
        _ => return Err(ProgramError::InvalidArgument.into()),
    };
    
    profile.reference_capital = capital;
    profile.current_equity = capital;
    profile.peak_equity = capital;
    profile.daily_starting_equity = capital;
    profile.daily_loss = 0;
    
    profile.funded_status = FundedStatus::Evaluation;
    profile.funded_started_at = Clock::get()?.unix_timestamp;
    profile.free_payout_cap = 0; // Unlimited for paid tiers
    
    msg!("User {} started challenge tier {}", profile.owner, tier_index);
    Ok(())
}

#[derive(Accounts)]
pub struct PurchaseChallenge<'info> {
    pub authority: Signer<'info>, // Backend authority after confirming USDC payment
    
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
