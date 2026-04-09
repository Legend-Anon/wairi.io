use anchor_lang::prelude::*;
use crate::state::*;
use crate::errors::TreasuryError;

/// Called by the backend to distribute commission mathematically out of collected fees.
pub fn handler(ctx: Context<DistributeCommission>, market_fee_amount: u64) -> Result<()> {
    let config = &mut ctx.accounts.treasury_config;
    require!(!config.paused, TreasuryError::TreasuryPaused);
    
    let mut total_distributed = 0;
    
    // Tier 1 (10%)
    if ctx.accounts.referrer.owner != Pubkey::default() {
        let t1_amount = (market_fee_amount as u128)
            .checked_mul(TIER_1_REFERRAL_BPS as u128)
            .unwrap()
            .checked_div(BPS_BASE as u128)
            .unwrap() as u64;
            
        let ref_acc = &mut ctx.accounts.referrer;
        ref_acc.unclaimed_commission = ref_acc.unclaimed_commission.checked_add(t1_amount).unwrap();
        ref_acc.total_referred_volume = ref_acc.total_referred_volume.checked_add(market_fee_amount).unwrap(); // simplifying "volume" to fee volume for tracking
        total_distributed += t1_amount;
    }
    
    // Tier 2 (2%)
    if let Some(t2_acc) = &mut ctx.accounts.second_tier_referrer {
        if t2_acc.owner != Pubkey::default() {
            let t2_amount = (market_fee_amount as u128)
                .checked_mul(TIER_2_REFERRAL_BPS as u128)
                .unwrap()
                .checked_div(BPS_BASE as u128)
                .unwrap() as u64;
                
            t2_acc.unclaimed_commission = t2_acc.unclaimed_commission.checked_add(t2_amount).unwrap();
            total_distributed += t2_amount;
        }
    }
    
    config.total_referral_paid = config.total_referral_paid.checked_add(total_distributed).unwrap();
    
    msg!("Distributed {} commission from {} fee", total_distributed, market_fee_amount);
    Ok(())
}

#[derive(Accounts)]
pub struct DistributeCommission<'info> {
    pub admin: Signer<'info>, // Backend or Vault crank
    
    #[account(
        mut,
        seeds = [TREASURY_CONFIG_SEED],
        bump = treasury_config.bump,
    )]
    pub treasury_config: Account<'info, TreasuryConfig>,
    
    #[account(
        mut,
        seeds = [REFERRAL_SEED, referrer.owner.as_ref()],
        bump = referrer.bump,
    )]
    pub referrer: Account<'info, ReferralAccount>,
    
    // Optional second tier
    #[account(
        mut,
        seeds = [REFERRAL_SEED, second_tier_referrer.owner.as_ref()],
        bump = second_tier_referrer.bump,
    )]
    pub second_tier_referrer: Option<Account<'info, ReferralAccount>>,
}
