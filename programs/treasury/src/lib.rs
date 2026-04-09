pub mod state;
pub mod instructions;
pub mod errors;

use anchor_lang::prelude::*;
use instructions::*;

declare_id!("BJF1L7WniQJ2zA2xNrNUdnyzCWtQd3w8zEknYHD5wzi");

#[program]
pub mod treasury {
    use super::*;

    /// Initializes the Treasury with USDC mint and rescue address.
    pub fn initialize(ctx: Context<Initialize>, rescue_address: Pubkey) -> Result<()> {
        instructions::initialize::handler(ctx, rescue_address)
    }

    /// Record fees collected from other programs (Vault).
    pub fn record_fee(ctx: Context<RecordFee>, amount: u64, fee_type: u8) -> Result<()> {
        instructions::record_fee::handler(ctx, amount, fee_type)
    }

    /// Register a user's referral configuration.
    pub fn register_referral(
        ctx: Context<RegisterReferral>,
        referrer: Pubkey,
        second_tier_referrer: Pubkey,
    ) -> Result<()> {
        instructions::register_referral::handler(ctx, referrer, second_tier_referrer)
    }

    /// Distribute commission to referrers based on collected fees.
    pub fn distribute_commission(
        ctx: Context<DistributeCommission>,
        market_fee_amount: u64,
    ) -> Result<()> {
        instructions::distribute_commission::handler(ctx, market_fee_amount)
    }

    /// Let a user claim their referral commission.
    pub fn claim_referral(ctx: Context<ClaimReferral>) -> Result<()> {
        instructions::claim_referral::handler(ctx)
    }

    /// Queue an admin or funded payout withdrawal.
    pub fn queue_withdrawal(
        ctx: Context<QueueWithdrawal>,
        request_id: u64,
        amount: u64,
        request_type: u8,
        delay_seconds: i64,
    ) -> Result<()> {
        instructions::queue_withdrawal::handler(ctx, request_id, amount, request_type, delay_seconds)
    }

    /// Execute a timelocked withdrawal.
    pub fn execute_withdrawal(ctx: Context<ExecuteWithdrawal>) -> Result<()> {
        instructions::execute_withdrawal::handler(ctx)
    }

    /// Cancel a queued withdrawal.
    pub fn cancel_withdrawal(ctx: Context<CancelWithdrawal>) -> Result<()> {
        instructions::cancel_withdrawal::handler(ctx)
    }

    /// Pause or unpause the treasury operations.
    pub fn set_paused(ctx: Context<SetPaused>, paused: bool) -> Result<()> {
        instructions::set_paused::handler(ctx, paused)
    }

    /// Drain treasury to rescue address in an emergency.
    pub fn emergency_drain(ctx: Context<EmergencyDrain>) -> Result<()> {
        instructions::emergency_drain::handler(ctx)
    }
}
