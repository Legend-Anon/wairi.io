use anchor_lang::prelude::*;
use crate::state::*;
use crate::errors::VaultError;

/// Admin pauses or unpauses the vault.
pub fn handler(ctx: Context<SetPaused>, paused: bool) -> Result<()> {
    let config = &mut ctx.accounts.vault_config;
    config.paused = paused;
    
    msg!("Vault paused state set to: {}", paused);
    Ok(())
}

#[derive(Accounts)]
pub struct SetPaused<'info> {
    #[account(mut)]
    pub admin: Signer<'info>,
    
    #[account(
        mut,
        seeds = [VAULT_CONFIG_SEED],
        bump = vault_config.bump,
        constraint = vault_config.admin == admin.key() @ VaultError::Unauthorized,
    )]
    pub vault_config: Account<'info, VaultConfig>,
}
