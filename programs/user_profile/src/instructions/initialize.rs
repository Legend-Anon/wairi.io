use anchor_lang::prelude::*;
use crate::state::*;

pub fn handler(ctx: Context<Initialize>) -> Result<()> {
    let config = &mut ctx.accounts.profile_config;
    config.admin = ctx.accounts.admin.key();
    config.vault_program = Pubkey::default(); // Admin can update this later
    config.config_bump = ctx.bumps.profile_config;
    
    msg!("UserProfile Config initialized");
    Ok(())
}

#[derive(Accounts)]
pub struct Initialize<'info> {
    #[account(mut)]
    pub admin: Signer<'info>,
    
    #[account(
        init,
        payer = admin,
        space = 8 + ProfileConfig::INIT_SPACE,
        seeds = [PROFILE_CONFIG_SEED],
        bump,
    )]
    pub profile_config: Account<'info, ProfileConfig>,
    
    pub system_program: Program<'info, System>,
}
