use anchor_lang::prelude::*;
use anchor_spl::token::{Mint, Token, TokenAccount};
use crate::state::*;

/// Initialize the vault config singleton and create the program-owned USDC token account.
pub fn handler(ctx: Context<Initialize>, treasury: Pubkey) -> Result<()> {
    let config = &mut ctx.accounts.vault_config;
    config.admin = ctx.accounts.admin.key();
    config.usdc_mint = ctx.accounts.usdc_mint.key();
    config.vault_token_account = ctx.accounts.vault_token_account.key();
    config.treasury = treasury;
    config.total_deposited = 0;
    config.total_withdrawn = 0;
    config.total_markets_settled = 0;
    config.total_winnings_paid = 0;
    config.funded_withdrawal_delay = 604_800; // 7 days in seconds
    config.funded_max_withdrawal = 500_000_000; // $500 USDC (6dp)
    config.paused = false;
    config.bump = ctx.bumps.vault_config;
    
    msg!("Vault initialized. Admin: {}", config.admin);
    Ok(())
}

#[derive(Accounts)]
pub struct Initialize<'info> {
    #[account(mut)]
    pub admin: Signer<'info>,
    
    #[account(
        init,
        payer = admin,
        space = 8 + VaultConfig::INIT_SPACE,
        seeds = [VAULT_CONFIG_SEED],
        bump,
    )]
    pub vault_config: Account<'info, VaultConfig>,
    
    /// USDC token mint
    pub usdc_mint: Account<'info, Mint>,
    
    /// Program-owned USDC token account
    #[account(
        init,
        payer = admin,
        token::mint = usdc_mint,
        token::authority = vault_config,
    )]
    pub vault_token_account: Account<'info, TokenAccount>,
    
    pub system_program: Program<'info, System>,
    pub token_program: Program<'info, Token>,
    pub rent: Sysvar<'info, Rent>,
}
