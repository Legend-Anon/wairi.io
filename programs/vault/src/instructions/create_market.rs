use anchor_lang::prelude::*;
use crate::state::*;
use crate::errors::VaultError;

/// Admin creates a new prediction market.
pub fn handler(
    ctx: Context<CreateMarket>,
    market_id: u64,
    question_hash: [u8; 32],
    external_id: [u8; 32],
    closing_time: i64,
    fee_type: u8,
) -> Result<()> {
    let config = &ctx.accounts.vault_config;
    require!(!config.paused, VaultError::VaultPaused);
    require!(config.admin == ctx.accounts.admin.key(), VaultError::Unauthorized);
    
    let clock = Clock::get()?;
    require!(closing_time > clock.unix_timestamp, VaultError::ClosingTimeInPast);
    
    let ft = match fee_type {
        0 => FeeType::Standard,
        1 => FeeType::Jackpot,
        _ => return Err(VaultError::InvalidFeeType.into()),
    };
    
    let market = &mut ctx.accounts.market;
    market.market_id = market_id;
    market.status = MarketStatus::Open;
    market.fee_type = ft;
    market.question_hash = question_hash;
    market.external_id = external_id;
    market.closing_time = closing_time;
    market.yes_pool = 0;
    market.no_pool = 0;
    market.net_pool = 0;
    market.winning_pool = 0;
    market.fee_sent = 0;
    market.created_at = clock.unix_timestamp;
    market.resolved_at = 0;
    market.bump = ctx.bumps.market;
    
    msg!("Market {} created. Closes at {}", market_id, closing_time);
    Ok(())
}

#[derive(Accounts)]
#[instruction(market_id: u64)]
pub struct CreateMarket<'info> {
    #[account(mut)]
    pub admin: Signer<'info>,
    
    #[account(
        seeds = [VAULT_CONFIG_SEED],
        bump = vault_config.bump,
        constraint = vault_config.admin == admin.key() @ VaultError::Unauthorized,
    )]
    pub vault_config: Account<'info, VaultConfig>,
    
    #[account(
        init,
        payer = admin,
        space = 8 + MarketSettlement::INIT_SPACE,
        seeds = [MARKET_SEED, &market_id.to_le_bytes()],
        bump,
    )]
    pub market: Account<'info, MarketSettlement>,
    
    pub system_program: Program<'info, System>,
}
