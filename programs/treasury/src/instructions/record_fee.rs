use anchor_lang::prelude::*;
use crate::state::*;
use crate::errors::TreasuryError;

/// Called via CPI by the Vault program to record fees that were transferred.
pub fn handler(ctx: Context<RecordFee>, amount: u64, fee_type: u8) -> Result<()> {
    let config = &mut ctx.accounts.treasury_config;
    require!(!config.paused, TreasuryError::TreasuryPaused);
    
    config.total_fees_collected = config.total_fees_collected.checked_add(amount).ok_or(TreasuryError::MathOverflow)?;
    
    let fees = &mut ctx.accounts.fee_accounting;
    
    // Fee types mapping:
    // 0 = Standard, 1 = Jackpot, 2 = Challenge, 3 = ProfitShare, 4 = Tournament
    match fee_type {
        0 => fees.standard_fees = fees.standard_fees.checked_add(amount).ok_or(TreasuryError::MathOverflow)?,
        1 => fees.jackpot_fees = fees.jackpot_fees.checked_add(amount).ok_or(TreasuryError::MathOverflow)?,
        2 => fees.challenge_fees = fees.challenge_fees.checked_add(amount).ok_or(TreasuryError::MathOverflow)?,
        3 => fees.profit_shares = fees.profit_shares.checked_add(amount).ok_or(TreasuryError::MathOverflow)?,
        4 => fees.tournament_fees = fees.tournament_fees.checked_add(amount).ok_or(TreasuryError::MathOverflow)?,
        _ => return Err(TreasuryError::InvalidFeeType.into()),
    }
    
    msg!("Recorded fee: {} of type {}", amount, fee_type);
    Ok(())
}

#[derive(Accounts)]
pub struct RecordFee<'info> {
    // Expected to be a CPI caller, usually the Vault or UserProfile program
    pub authority: Signer<'info>,
    
    #[account(
        mut,
        seeds = [TREASURY_CONFIG_SEED],
        bump = treasury_config.bump,
    )]
    pub treasury_config: Account<'info, TreasuryConfig>,
    
    #[account(
        mut,
        seeds = [FEE_ACCOUNTING_SEED],
        bump = fee_accounting.bump,
    )]
    pub fee_accounting: Account<'info, FeeAccounting>,
}
