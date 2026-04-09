use anchor_lang::prelude::*;
use anchor_spl::token::{Mint, Token, TokenAccount};
use crate::state::*;

/// Initialize the Treasury config and FeeAccounting PDA
pub fn handler(ctx: Context<Initialize>, rescue_address: Pubkey) -> Result<()> {
    let config = &mut ctx.accounts.treasury_config;
    config.admin = ctx.accounts.admin.key();
    config.usdc_mint = ctx.accounts.usdc_mint.key();
    config.treasury_token_account = ctx.accounts.treasury_token_account.key();
    config.rescue_address = rescue_address;
    config.paused = false;
    config.bump = ctx.bumps.treasury_config;
    
    // Set program authorities to placeholder initially
    config.vault_program = Pubkey::default();
    config.user_profile_program = Pubkey::default();
    
    let fees = &mut ctx.accounts.fee_accounting;
    fees.bump = ctx.bumps.fee_accounting;
    
    msg!("Treasury initialized. Admin: {}", config.admin);
    Ok(())
}

#[derive(Accounts)]
pub struct Initialize<'info> {
    #[account(mut)]
    pub admin: Signer<'info>,
    
    #[account(
        init,
        payer = admin,
        space = 8 + TreasuryConfig::INIT_SPACE,
        seeds = [TREASURY_CONFIG_SEED],
        bump,
    )]
    pub treasury_config: Account<'info, TreasuryConfig>,
    
    #[account(
        init,
        payer = admin,
        space = 8 + FeeAccounting::INIT_SPACE,
        seeds = [FEE_ACCOUNTING_SEED],
        bump,
    )]
    pub fee_accounting: Account<'info, FeeAccounting>,
    
    pub usdc_mint: Account<'info, Mint>,
    
    #[account(
        init,
        payer = admin,
        token::mint = usdc_mint,
        token::authority = treasury_config,
    )]
    pub treasury_token_account: Account<'info, TokenAccount>,
    
    pub system_program: Program<'info, System>,
    pub token_program: Program<'info, Token>,
}
