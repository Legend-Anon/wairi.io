pub mod state;
pub mod instructions;
pub mod errors;

use anchor_lang::prelude::*;
use instructions::*;

declare_id!("GwJwtRmxT3j7B91DfUzKmVQXK6EtWn7LKG33KqRYGZdk");

#[program]
pub mod user_profile {
    use super::*;

    pub fn initialize(ctx: Context<Initialize>) -> Result<()> {
        instructions::initialize::handler(ctx)
    }

    pub fn create_profile(ctx: Context<CreateProfile>) -> Result<()> {
        instructions::create_profile::handler(ctx)
    }

    pub fn update_xp(ctx: Context<UpdateXp>, xp_to_add: u64) -> Result<()> {
        instructions::update_xp::handler(ctx, xp_to_add)
    }

    pub fn update_streak(ctx: Context<UpdateStreak>, is_win: bool) -> Result<()> {
        instructions::update_streak::handler(ctx, is_win)
    }

    pub fn claim_free_challenge(ctx: Context<ClaimFreeChallenge>) -> Result<()> {
        instructions::claim_free_challenge::handler(ctx)
    }

    pub fn purchase_challenge(ctx: Context<PurchaseChallenge>, tier_index: u8) -> Result<()> {
        instructions::purchase_challenge::handler(ctx, tier_index)
    }

    pub fn update_funding_status(ctx: Context<UpdateFundingStatus>, new_status: u8, profit_or_loss: i64) -> Result<()> {
        instructions::update_funding_status::handler(ctx, new_status, profit_or_loss)
    }

    pub fn settle_funded_profit(ctx: Context<SettleFundedProfit>) -> Result<()> {
        instructions::settle_funded_profit::handler(ctx)
    }
}
