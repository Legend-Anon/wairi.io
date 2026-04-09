use anchor_lang::prelude::*;
use crate::state::*;
use crate::errors::VaultError;

/// Enter a YES or NO position for a user.
/// Called by the backend (admin/delegated authority) on behalf of the user.
/// User's available balance is locked into the market position.
pub fn handler(
    ctx: Context<EnterPosition>,
    _market_id: u64,
    is_yes: bool,
    amount: u64,
) -> Result<()> {
    let config = &ctx.accounts.vault_config;
    require!(!config.paused, VaultError::VaultPaused);
    require!(amount >= MIN_POSITION, VaultError::BelowMinPosition);
    
    let market = &mut ctx.accounts.market;
    require!(market.status == MarketStatus::Open, VaultError::MarketNotOpen);
    
    let clock = Clock::get()?;
    require!(clock.unix_timestamp < market.closing_time, VaultError::MarketClosed);
    
    // Lock user's available balance
    let balance = &mut ctx.accounts.user_balance;
    require!(balance.available >= amount, VaultError::InsufficientBalance);
    
    balance.available = balance.available.checked_sub(amount).ok_or(VaultError::MathOverflow)?;
    balance.locked_in_markets = balance.locked_in_markets.checked_add(amount).ok_or(VaultError::MathOverflow)?;
    
    // Update market pools
    if is_yes {
        market.yes_pool = market.yes_pool.checked_add(amount).ok_or(VaultError::MathOverflow)?;
    } else {
        market.no_pool = market.no_pool.checked_add(amount).ok_or(VaultError::MathOverflow)?;
    }
    
    // Update position
    let position = &mut ctx.accounts.position;
    position.market_id = market.market_id;
    position.owner = ctx.accounts.user.key();
    position.bump = ctx.bumps.position;
    
    if is_yes {
        position.yes_amount = position.yes_amount.checked_add(amount).ok_or(VaultError::MathOverflow)?;
    } else {
        position.no_amount = position.no_amount.checked_add(amount).ok_or(VaultError::MathOverflow)?;
    }
    
    msg!(
        "Position: user {} → {} ${} on market {}",
        ctx.accounts.user.key(),
        if is_yes { "YES" } else { "NO" },
        amount / 1_000_000,
        market.market_id,
    );
    Ok(())
}

#[derive(Accounts)]
#[instruction(market_id: u64)]
pub struct EnterPosition<'info> {
    /// The admin/backend authority entering on behalf of the user
    #[account(mut)]
    pub authority: Signer<'info>,
    
    /// CHECK: The user whose balance is being used (not a signer — delegated)
    pub user: AccountInfo<'info>,
    
    #[account(
        seeds = [VAULT_CONFIG_SEED],
        bump = vault_config.bump,
        constraint = vault_config.admin == authority.key() @ VaultError::Unauthorized,
    )]
    pub vault_config: Account<'info, VaultConfig>,
    
    #[account(
        mut,
        seeds = [MARKET_SEED, &market_id.to_le_bytes()],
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
        init_if_needed,
        payer = authority,
        space = 8 + UserPosition::INIT_SPACE,
        seeds = [POSITION_SEED, &market_id.to_le_bytes(), user.key().as_ref()],
        bump,
    )]
    pub position: Account<'info, UserPosition>,
    
    pub system_program: Program<'info, System>,
}
