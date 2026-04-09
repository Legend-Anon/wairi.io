use anchor_lang::prelude::*;
use crate::state::*;
use crate::errors::ProfileError;

/// Called by Backend/Vault after a user deposits or completes a task.
pub fn handler(ctx: Context<UpdateXp>, xp_to_add: u64) -> Result<()> {
    let profile = &mut ctx.accounts.user_profile;
    
    // Apply streak multiplier (bps base = 10000)
    let final_xp = (xp_to_add as u128)
        .checked_mul(profile.xp_multiplier_bps as u128)
        .unwrap()
        .checked_div(10000)
        .unwrap_or(0) as u64;
        
    profile.xp_points = profile.xp_points.checked_add(final_xp).ok_or(ProfileError::MathOverflow)?;
    
    // Evaluate level up based on thresholds
    // Level 0: 0 XP       Max: $10
    // Level 1: 500 XP     Max: $50
    // Level 2: 2,000 XP   Max: $250
    // Level 3: 10,000 XP  Max: $1,000
    // Level 4: 50,000 XP  Max: $5,000
    if profile.xp_points >= 50_000 {
        profile.xp_level = 4;
        profile.max_position_size = 5_000_000_000;
    } else if profile.xp_points >= 10_000 {
        profile.xp_level = 3;
        profile.max_position_size = 1_000_000_000;
    } else if profile.xp_points >= 2_000 {
        profile.xp_level = 2;
        profile.max_position_size = 250_000_000;
    } else if profile.xp_points >= 500 {
        profile.xp_level = 1;
        profile.max_position_size = 50_000_000;
    }
    
    // Record activation deposit if this is called on a deposit
    // Assuming backend passes the exact amount deposited into the activation_deposit field if trust_level == 0
    if profile.trust_level == 0 && xp_to_add > 0 {
        profile.activation_deposit = profile.activation_deposit.checked_add(xp_to_add).unwrap_or(profile.activation_deposit);
        if profile.activation_deposit >= 5_000_000 {
            profile.trust_level = 1; // Unlocks free challenge
        }
    }
    
    msg!("Added {} XP. New level: {}", final_xp, profile.xp_level);
    Ok(())
}

#[derive(Accounts)]
pub struct UpdateXp<'info> {
    pub authority: Signer<'info>, // Backend or Vault crank
    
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
