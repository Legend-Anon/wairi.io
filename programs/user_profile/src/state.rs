use anchor_lang::prelude::*;

#[account]
#[derive(InitSpace)]
pub struct ProfileConfig {
    pub admin: Pubkey,
    pub vault_program: Pubkey,
    pub config_bump: u8,
}

#[derive(AnchorSerialize, AnchorDeserialize, Clone, Copy, PartialEq, Eq, InitSpace)]
#[repr(u8)]
pub enum FundedStatus {
    Inactive = 0,
    Evaluation = 1,
    Funded = 2,
    Completed = 3,
    Breached = 4,
}

#[account]
#[derive(InitSpace)]
pub struct UserProfile {
    pub owner: Pubkey,
    
    // XP & Levels
    pub xp_points: u64,
    pub xp_level: u8,
    pub max_position_size: u64,
    
    // Streaks
    pub current_streak: u16,
    pub longest_streak: u16,
    pub xp_multiplier_bps: u16,
    
    // Stats
    pub total_trades: u32,
    pub winning_trades: u32,
    pub total_volume: u64,
    pub total_profit: i64,
    
    // Anti-Sybil Validation
    pub activation_deposit: u64,
    pub free_payout_claimed: u64,
    pub free_payout_cap: u64,
    pub total_real_volume: u64,
    pub trust_level: u8,
    
    // Funded Account
    pub funded_status: FundedStatus,
    pub funded_tier: u8,
    pub reference_capital: u64,
    pub current_equity: u64,
    pub peak_equity: u64,
    pub daily_starting_equity: u64,
    pub daily_loss: u64,
    pub total_profit_settled: u64,
    pub funded_started_at: i64,
    pub funded_passed_at: i64,
    
    // Dates
    pub joined_at: i64,
    pub last_trade_at: i64,
    
    pub bump: u8,
}

// ─── Constants ───────────────────────────────────────────────────────────────

pub const PROFILE_CONFIG_SEED: &[u8] = b"profile_config";
pub const USER_PROFILE_SEED: &[u8] = b"profile";
