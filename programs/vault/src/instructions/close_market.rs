use anchor_lang::prelude::*;
use crate::state::*;
use crate::errors::VaultError;

/// Close a market to new positions.
/// Admin can close early; anyone can close after closing_time.
pub fn handler(ctx: Context<CloseMarket>) -> Result<()> {
    let market = &mut ctx.accounts.market;
    require!(market.status == MarketStatus::Open, VaultError::MarketNotOpen);
    
    let clock = Clock::get()?;
    let is_admin = ctx.accounts.authority.key() == ctx.accounts.vault_config.admin;
    
    if !is_admin {
        require!(clock.unix_timestamp >= market.closing_time, VaultError::MarketNotOpen);
    }
    
    market.status = MarketStatus::Closed;
    msg!("Market {} closed", market.market_id);
    Ok(())
}

#[derive(Accounts)]
pub struct CloseMarket<'info> {
    pub authority: Signer<'info>,
    
    #[account(
        seeds = [VAULT_CONFIG_SEED],
        bump = vault_config.bump,
    )]
    pub vault_config: Account<'info, VaultConfig>,
    
    #[account(
        mut,
        seeds = [MARKET_SEED, &market.market_id.to_le_bytes()],
        bump = market.bump,
    )]
    pub market: Account<'info, MarketSettlement>,
}
