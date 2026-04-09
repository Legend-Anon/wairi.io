use anchor_lang::prelude::*;
use crate::state::*;

/// Creates a new on-chain UserProfile PDA. This is permissionless.
pub fn handler(ctx: Context<CreateProfile>) -> Result<()> {
    let profile = &mut ctx.accounts.user_profile;
    profile.owner = ctx.accounts.user.key();
    profile.xp_points = 0;
    profile.xp_level = 0; // Bronze
    profile.max_position_size = 10_000_000; // $10 max to start
    
    profile.current_streak = 0;
    profile.longest_streak = 0;
    profile.xp_multiplier_bps = 10000; // 1.0x
    
    profile.total_trades = 0;
    profile.winning_trades = 0;
    profile.total_volume = 0;
    profile.total_profit = 0;
    
    profile.activation_deposit = 0;
    profile.free_payout_claimed = 0;
    profile.free_payout_cap = Default::default();
    profile.total_real_volume = 0;
    profile.trust_level = 0;
    
    profile.funded_status = FundedStatus::Inactive;
    profile.funded_tier = Default::default();
    profile.reference_capital = Default::default();
    profile.current_equity = Default::default();
    profile.peak_equity = Default::default();
    profile.daily_starting_equity = Default::default();
    profile.daily_loss = Default::default();
    profile.total_profit_settled = 0;
    profile.funded_started_at = 0;
    profile.funded_passed_at = 0;
    
    profile.joined_at = Clock::get()?.unix_timestamp;
    profile.last_trade_at = 0;
    
    profile.bump = ctx.bumps.user_profile;
    
    msg!("Created UserProfile for {}", profile.owner);
    Ok(())
}

#[derive(Accounts)]
pub struct CreateProfile<'info> {
    #[account(mut)]
    pub user: Signer<'info>,
    
    #[account(
        init,
        payer = user,
        space = 8 + UserProfile::INIT_SPACE,
        seeds = [USER_PROFILE_SEED, user.key().as_ref()],
        bump,
    )]
    pub user_profile: Account<'info, UserProfile>,
    
    pub system_program: Program<'info, System>,
}
