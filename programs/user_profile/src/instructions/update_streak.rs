use anchor_lang::prelude::*;
use crate::state::*;
use crate::errors::ProfileError;

/// Backend calls this when a market resolves.
pub fn handler(ctx: Context<UpdateStreak>, is_win: bool) -> Result<()> {
    let profile = &mut ctx.accounts.user_profile;
    
    profile.total_trades = profile.total_trades.checked_add(1).unwrap();
    
    if is_win {
        profile.winning_trades = profile.winning_trades.checked_add(1).unwrap();
        profile.current_streak = profile.current_streak.checked_add(1).unwrap();
        
        if profile.current_streak > profile.longest_streak {
            profile.longest_streak = profile.current_streak;
        }
    } else {
        profile.current_streak = 0;
    }
    
    // Update multiplier based on streak
    // 3 wins = 1.5x, 5 wins = 2x, 10 wins = 3x
    if profile.current_streak >= 10 {
        profile.xp_multiplier_bps = 30000; // 3x
    } else if profile.current_streak >= 5 {
        profile.xp_multiplier_bps = 20000; // 2x
    } else if profile.current_streak >= 3 {
        profile.xp_multiplier_bps = 15000; // 1.5x
    } else {
        profile.xp_multiplier_bps = 10000; // 1x
    }
    
    msg!(
        "Streak updated: {} wins. Multiplier: {} bps",
        profile.current_streak,
        profile.xp_multiplier_bps
    );
    Ok(())
}

#[derive(Accounts)]
pub struct UpdateStreak<'info> {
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
