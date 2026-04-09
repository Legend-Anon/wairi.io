use anchor_lang::prelude::*;
use crate::state::*;
use crate::errors::TreasuryError;

/// Links a user to their referrer. Called by backend/admin on signup.
pub fn handler(
    ctx: Context<RegisterReferral>,
    referrer: Pubkey,
    second_tier_referrer: Pubkey,
) -> Result<()> {
    require!(ctx.accounts.user.key() != referrer, TreasuryError::SelfReferral);
    
    let account = &mut ctx.accounts.referral_account;
    account.owner = ctx.accounts.user.key();
    account.referrer = referrer;
    account.second_tier_referrer = second_tier_referrer;
    account.bump = ctx.bumps.referral_account;
    
    msg!("User {} referred by {}", account.owner, account.referrer);
    Ok(())
}

#[derive(Accounts)]
pub struct RegisterReferral<'info> {
    #[account(mut)]
    pub admin: Signer<'info>, // Backend signer
    
    /// CHECK: Target user
    pub user: AccountInfo<'info>,
    
    #[account(
        init,
        payer = admin,
        space = 8 + ReferralAccount::INIT_SPACE,
        seeds = [REFERRAL_SEED, user.key().as_ref()],
        bump,
    )]
    pub referral_account: Account<'info, ReferralAccount>,
    
    pub system_program: Program<'info, System>,
}
