use anchor_lang::prelude::*;
use crate::state::*;
use crate::errors::TreasuryError;

/// Admin pauses or unpauses the treasury operations.
pub fn handler(ctx: Context<SetPaused>, paused: bool) -> Result<()> {
    let config = &mut ctx.accounts.treasury_config;
    config.paused = paused;
    
    msg!("Treasury paused state set to: {}", paused);
    Ok(())
}

#[derive(Accounts)]
pub struct SetPaused<'info> {
    #[account(mut)]
    pub admin: Signer<'info>,
    
    #[account(
        mut,
        seeds = [TREASURY_CONFIG_SEED],
        bump = treasury_config.bump,
        constraint = treasury_config.admin == admin.key() @ TreasuryError::Unauthorized,
    )]
    pub treasury_config: Account<'info, TreasuryConfig>,
}
