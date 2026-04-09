use anchor_lang::prelude::*;
use crate::state::*;
use crate::errors::VaultError;

/// User claims payout for a resolved market.
/// Calculates proportional winnings from net_pool and un-locks the user's balance.
pub fn handler(ctx: Context<ClaimPayout>) -> Result<()> {
    let market = &ctx.accounts.market;
    require!(
        market.status == MarketStatus::ResolvedYes || 
        market.status == MarketStatus::ResolvedNo || 
        market.status == MarketStatus::Void,
        VaultError::NotResolved
    );
    
    let position = &mut ctx.accounts.position;
    require!(!position.claimed, VaultError::AlreadyClaimed);
    
    let total_user_deposit = position.yes_amount.checked_add(position.no_amount).ok_or(VaultError::MathOverflow)?;
    let mut payout_amount: u64 = 0;
    
    if market.status == MarketStatus::Void {
        // Void: 100% refund of initial deposit
        payout_amount = total_user_deposit;
    } else {
        // Resolved: proportional share of net_pool
        let user_winning_amount = if market.status == MarketStatus::ResolvedYes {
            position.yes_amount
        } else {
            position.no_amount
        };
        
        if user_winning_amount > 0 {
            // (user_winning_amount / winning_pool) * net_pool
            payout_amount = (user_winning_amount as u128)
                .checked_mul(market.net_pool as u128)
                .unwrap()
                .checked_div(market.winning_pool as u128)
                .unwrap() as u64;
        }
    }
    
    require!(payout_amount > 0, VaultError::ZeroPayout);
    position.claimed = true;
    
    // Un-lock the original deposit from locked balance and add payout to available balance
    let balance = &mut ctx.accounts.user_balance;
    balance.locked_in_markets = balance.locked_in_markets.checked_sub(total_user_deposit).unwrap_or(0);
    balance.available = balance.available.checked_add(payout_amount).ok_or(VaultError::MathOverflow)?;
    
    if market.status != MarketStatus::Void {
        let profit = payout_amount.checked_sub(total_user_deposit).unwrap_or(0);
        balance.total_winnings = balance.total_winnings.checked_add(profit).ok_or(VaultError::MathOverflow)?;
    }
    
    // Update global stats
    let config = &mut ctx.accounts.vault_config;
    if market.status != MarketStatus::Void {
        config.total_winnings_paid = config.total_winnings_paid.checked_add(payout_amount).ok_or(VaultError::MathOverflow)?;
    }
    
    msg!(
        "Claimed {} payout for market {}. Total deposit was {}",
        payout_amount,
        market.market_id,
        total_user_deposit
    );
    Ok(())
}

#[derive(Accounts)]
pub struct ClaimPayout<'info> {
    #[account(mut)]
    pub user: Signer<'info>,
    
    #[account(
        mut,
        seeds = [VAULT_CONFIG_SEED],
        bump = vault_config.bump,
    )]
    pub vault_config: Account<'info, VaultConfig>,
    
    #[account(
        seeds = [MARKET_SEED, &market.market_id.to_le_bytes()],
        bump = market.bump,
    )]
    pub market: Account<'info, MarketSettlement>,
    
    #[account(
        mut,
        seeds = [USER_BALANCE_SEED, user.key().as_ref()],
        bump = user_balance.bump,
        constraint = user_balance.owner == user.key(),
    )]
    pub user_balance: Account<'info, UserBalance>,
    
    #[account(
        mut,
        seeds = [POSITION_SEED, &market.market_id.to_le_bytes(), user.key().as_ref()],
        bump = position.bump,
        constraint = position.owner == user.key() @ VaultError::NoPosition,
    )]
    pub position: Account<'info, UserPosition>,
}
