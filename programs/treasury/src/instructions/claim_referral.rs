use anchor_lang::prelude::*;
use anchor_spl::token::{self, Token, TokenAccount, Transfer};
use crate::state::*;
use crate::errors::TreasuryError;

/// claim collected referral commission.
pub fn handler(ctx: Context<ClaimReferral>) -> Result<()> {
    let config = &ctx.accounts.treasury_config;
    require!(!config.paused, TreasuryError::TreasuryPaused);
    
    let account = &mut ctx.accounts.referral_account;
    let amount = account.unclaimed_commission;
    require!(amount > 0, TreasuryError::ZeroCommission);
    
    account.unclaimed_commission = 0;
    account.total_claimed = account.total_claimed.checked_add(amount).unwrap();
    
    let config_bump = config.bump;
    let seeds = &[TREASURY_CONFIG_SEED, &[config_bump]];
    let signer_seeds = &[&seeds[..]];
    
    let transfer_ctx = CpiContext::new_with_signer(
        ctx.accounts.token_program.to_account_info(),
        Transfer {
            from: ctx.accounts.treasury_token_account.to_account_info(),
            to: ctx.accounts.user_token_account.to_account_info(),
            authority: ctx.accounts.treasury_config.to_account_info(),
        },
        signer_seeds,
    );
    token::transfer(transfer_ctx, amount)?;
    
    msg!("User {} claimed {} referral commission", account.owner, amount);
    Ok(())
}

#[derive(Accounts)]
pub struct ClaimReferral<'info> {
    #[account(mut)]
    pub user: Signer<'info>,
    
    #[account(
        seeds = [TREASURY_CONFIG_SEED],
        bump = treasury_config.bump,
    )]
    pub treasury_config: Account<'info, TreasuryConfig>,
    
    #[account(
        mut,
        seeds = [REFERRAL_SEED, user.key().as_ref()],
        bump = referral_account.bump,
        constraint = referral_account.owner == user.key(),
    )]
    pub referral_account: Account<'info, ReferralAccount>,
    
    #[account(
        mut,
        constraint = treasury_token_account.key() == treasury_config.treasury_token_account,
    )]
    pub treasury_token_account: Account<'info, TokenAccount>,
    
    #[account(
        mut,
        constraint = user_token_account.owner == user.key(),
        constraint = user_token_account.mint == treasury_config.usdc_mint,
    )]
    pub user_token_account: Account<'info, TokenAccount>,
    
    pub token_program: Program<'info, Token>,
}
