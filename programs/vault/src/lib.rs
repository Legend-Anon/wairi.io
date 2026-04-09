pub mod state;
pub mod instructions;
pub mod errors;

use anchor_lang::prelude::*;
use instructions::*;

declare_id!("D6dYTxG661RM7UQrrEcfnJwLWjdEpiQFcKHAmL9mU4y9");

#[program]
pub mod vault {
    use super::*;

    /// Initialize the vault with USDC mint and treasury addresses.
    pub fn initialize(
        ctx: Context<Initialize>,
        treasury: Pubkey,
    ) -> Result<()> {
        instructions::initialize::handler(ctx, treasury)
    }

    /// User deposits USDC into the vault.
    pub fn deposit(ctx: Context<Deposit>, amount: u64) -> Result<()> {
        instructions::deposit::handler(ctx, amount)
    }

    /// User withdraws available USDC from the vault.
    pub fn withdraw(ctx: Context<Withdraw>, amount: u64) -> Result<()> {
        instructions::withdraw::handler(ctx, amount)
    }

    /// Admin creates a new prediction market.
    pub fn create_market(
        ctx: Context<CreateMarket>,
        market_id: u64,
        question_hash: [u8; 32],
        external_id: [u8; 32],
        closing_time: i64,
        fee_type: u8,
    ) -> Result<()> {
        instructions::create_market::handler(
            ctx, market_id, question_hash, external_id, closing_time, fee_type,
        )
    }

    /// Backend enters a position on behalf of a user (delegated authority).
    pub fn enter_position(
        ctx: Context<EnterPosition>,
        market_id: u64,
        is_yes: bool,
        amount: u64,
    ) -> Result<()> {
        instructions::enter_position::handler(ctx, market_id, is_yes, amount)
    }

    /// Admin closes a market to new positions.
    pub fn close_market(ctx: Context<CloseMarket>) -> Result<()> {
        instructions::close_market::handler(ctx)
    }

    /// Admin resolves a market with YES/NO/VOID outcome.
    pub fn resolve_market(ctx: Context<ResolveMarket>, outcome: u8) -> Result<()> {
        instructions::resolve_market::handler(ctx, outcome)
    }

    /// User claims payout (winnings or void refund) after resolution.
    pub fn claim_payout(ctx: Context<ClaimPayout>) -> Result<()> {
        instructions::claim_payout::handler(ctx)
    }

    /// Admin pauses/unpauses the vault.
    pub fn set_paused(ctx: Context<SetPaused>, paused: bool) -> Result<()> {
        instructions::set_paused::handler(ctx, paused)
    }
}
