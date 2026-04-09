use anchor_lang::prelude::*;
use anchor_spl::token::{self, Token, TokenAccount, Transfer};
use crate::state::*;
use crate::errors::VaultError;

/// Admin resolves a market with YES (2), NO (3), or VOID (4).
/// Calculates protocol fee, sets winning pool, and transfers fee to treasury.
pub fn handler(ctx: Context<ResolveMarket>, outcome: u8) -> Result<()> {
    let config = &ctx.accounts.vault_config;
    require!(!config.paused, VaultError::VaultPaused);
    
    let market = &mut ctx.accounts.market;
    require!(
        market.status == MarketStatus::Open || market.status == MarketStatus::Closed,
        VaultError::MarketNotResolvable
    );
    
    let total_pool = market.yes_pool.checked_add(market.no_pool).ok_or(VaultError::MathOverflow)?;
    
    if outcome == 4 || total_pool == 0 || market.yes_pool == 0 || market.no_pool == 0 {
        // Void market — no fees taken, full refund
        market.status = MarketStatus::Void;
        market.net_pool = total_pool;
        market.winning_pool = total_pool;
        market.fee_sent = 0;
    } else {
        // Normal resolution
        require!(outcome == 2 || outcome == 3, VaultError::InvalidOutcome);
        
        // Calculate fee
        let fee_bps = match market.fee_type {
            FeeType::Standard => STANDARD_FEE_BPS,
            FeeType::Jackpot => JACKPOT_FEE_BPS,
        };
        
        let fee_amount = (total_pool as u128)
            .checked_mul(fee_bps as u128)
            .unwrap()
            .checked_div(BPS_BASE as u128)
            .unwrap() as u64;
            
        market.status = if outcome == 2 { MarketStatus::ResolvedYes } else { MarketStatus::ResolvedNo };
        market.net_pool = total_pool.checked_sub(fee_amount).ok_or(VaultError::MathOverflow)?;
        market.winning_pool = if outcome == 2 { market.yes_pool } else { market.no_pool };
        market.fee_sent = fee_amount;
        
        // Transfer fee to treasury
        if fee_amount > 0 {
            let config_bump = ctx.accounts.vault_config.bump;
            let seeds = &[VAULT_CONFIG_SEED, &[config_bump]];
            let signer_seeds = &[&seeds[..]];
            
            let transfer_ctx = CpiContext::new_with_signer(
                ctx.accounts.token_program.to_account_info(),
                Transfer {
                    from: ctx.accounts.vault_token_account.to_account_info(),
                    to: ctx.accounts.treasury_token_account.to_account_info(),
                    authority: ctx.accounts.vault_config.to_account_info(),
                },
                signer_seeds,
            );
            token::transfer(transfer_ctx, fee_amount)?;
        }
    }
    
    market.resolved_at = Clock::get()?.unix_timestamp;
    
    msg!(
        "Market {} resolved. Status: {:?}, Net Pool: {}",
        market.market_id,
        market.status,
        market.net_pool
    );
    Ok(())
}

#[derive(Accounts)]
pub struct ResolveMarket<'info> {
    #[account(mut)]
    pub admin: Signer<'info>,
    
    #[account(
        seeds = [VAULT_CONFIG_SEED],
        bump = vault_config.bump,
        constraint = vault_config.admin == admin.key() @ VaultError::Unauthorized,
    )]
    pub vault_config: Account<'info, VaultConfig>,
    
    #[account(
        mut,
        seeds = [MARKET_SEED, &market.market_id.to_le_bytes()],
        bump = market.bump,
    )]
    pub market: Account<'info, MarketSettlement>,
    
    #[account(
        mut,
        constraint = vault_token_account.key() == vault_config.vault_token_account,
    )]
    pub vault_token_account: Account<'info, TokenAccount>,
    
    #[account(
        mut,
        constraint = treasury_token_account.owner == vault_config.treasury,
        constraint = treasury_token_account.mint == vault_config.usdc_mint,
    )]
    pub treasury_token_account: Account<'info, TokenAccount>,
    
    pub token_program: Program<'info, Token>,
}
