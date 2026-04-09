use anchor_lang::prelude::*;

// ─── Treasury Config ─────────────────────────────────────────────────────────

#[account]
#[derive(InitSpace)]
pub struct TreasuryConfig {
    pub admin: Pubkey,
    pub usdc_mint: Pubkey,
    pub treasury_token_account: Pubkey,
    pub vault_program: Pubkey,       // Vault program that sends fees
    pub user_profile_program: Pubkey,// User config program for funded triggers
    pub rescue_address: Pubkey,      // Emergency drain target
    pub total_fees_collected: u64,
    pub total_referral_paid: u64,
    pub total_funded_paid: u64,
    pub withdrawal_count: u64,
    pub paused: bool,
    pub bump: u8,
}

// ─── Fee Accounting ──────────────────────────────────────────────────────────

#[account]
#[derive(InitSpace)]
pub struct FeeAccounting {
    pub standard_fees: u64,      // 2% market fees
    pub jackpot_fees: u64,       // 5% market fees
    pub challenge_fees: u64,     // Paid challenges
    pub profit_shares: u64,      // 20% cut from funded payouts
    pub tournament_fees: u64,
    pub bump: u8,
}

// ─── Referral Account ────────────────────────────────────────────────────────

#[account]
#[derive(InitSpace)]
pub struct ReferralAccount {
    pub owner: Pubkey,
    pub referrer: Pubkey,
    pub second_tier_referrer: Pubkey,
    pub total_referred_users: u32,
    pub total_referred_volume: u64,
    pub unclaimed_commission: u64,
    pub total_claimed: u64,
    pub bump: u8,
}

// ─── Withdrawal Types ────────────────────────────────────────────────────────

#[derive(AnchorSerialize, AnchorDeserialize, Clone, Copy, PartialEq, Eq, InitSpace)]
#[repr(u8)]
pub enum WithdrawalType {
    AdminWithdrawal = 0,
    FundedPayout = 1,
}

#[account]
#[derive(InitSpace)]
pub struct WithdrawalRequest {
    pub request_id: u64,
    pub recipient: Pubkey,
    pub amount: u64,
    pub created_at: i64,
    pub unlocks_at: i64,
    pub executed: bool,
    pub cancelled: bool,
    pub request_type: WithdrawalType,
    pub bump: u8,
}

// ─── Constants ───────────────────────────────────────────────────────────────

pub const TREASURY_CONFIG_SEED: &[u8] = b"treasury_config";
pub const FEE_ACCOUNTING_SEED: &[u8] = b"fee_accounting";
pub const REFERRAL_SEED: &[u8] = b"referral";
pub const WITHDRAWAL_SEED: &[u8] = b"withdrawal";

pub const TIER_1_REFERRAL_BPS: u64 = 1000; // 10%
pub const TIER_2_REFERRAL_BPS: u64 = 500;  // 5%
pub const BPS_BASE: u64 = 10_000;
