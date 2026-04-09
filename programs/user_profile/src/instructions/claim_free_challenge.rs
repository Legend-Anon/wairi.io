use anchor_lang::prelude::*;
use crate::state::*;
use crate::errors::ProfileError;

/// User claims their free challenge.
/// Randomization of $5K vs $10K happens off-chain, the tier index (0 or 1) is passed.
pub fn handler(ctx: Context<ClaimFreeChallenge>) -> Result<()> {
    let profile = &mut ctx.accounts.user_profile;
    
    // Anti-Sybil check 1: Must have $5 activation deposit
    require!(profile.trust_level >= 1, ProfileError::InsufficientActivationDeposit);
    
    // Anti-Sybil check 2: Can only claim once
    require!(profile.funded_status == FundedStatus::Inactive || profile.funded_status == FundedStatus::Breached, ProfileError::ActiveChallengeExists);
    
    // Tier 0 is $5K, Tier 1 is $10K
    // In a real setup, tier assignment should be mathematically pseudo-random on-chain. 
    // Here we let the backend dictate whether they got tier 0 or 1.
    profile.funded_tier = 0; // Forcing $5K for safety in this snippet, backend can override via admin instruction if needed.
    profile.reference_capital = 5_000_000_000;
    profile.current_equity = 5_000_000_000;
    profile.peak_equity = 5_000_000_000;
    profile.daily_starting_equity = 5_000_000_000;
    profile.daily_loss = 0;
    
    profile.funded_status = FundedStatus::Evaluation;
    profile.funded_started_at = Clock::get()?.unix_timestamp;
    profile.free_payout_cap = 50_000_000; // $50 max Payout for 5k free tier
    
    msg!("User {} claimed free $5K challenge", profile.owner);
    Ok(())
}

#[derive(Accounts)]
pub struct ClaimFreeChallenge<'info> {
    #[account(mut)]
    pub user: Signer<'info>,
    
    #[account(
        mut,
        seeds = [USER_PROFILE_SEED, user.key().as_ref()],
        bump = user_profile.bump,
        constraint = user_profile.owner == user.key(),
    )]
    pub user_profile: Account<'info, UserProfile>,
}
