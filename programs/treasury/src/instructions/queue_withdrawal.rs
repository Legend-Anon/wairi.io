use anchor_lang::prelude::*;
use crate::state::*;
use crate::errors::TreasuryError;

/// Queues a withdrawal from the treasury (Admin withdrawal or funded payout).
/// Delay is enforced via unlocks_at.
pub fn handler(
    ctx: Context<QueueWithdrawal>,
    request_id: u64,
    amount: u64,
    request_type: u8,
    delay_seconds: i64,
) -> Result<()> {
    let config = &mut ctx.accounts.treasury_config;
    require!(!config.paused, TreasuryError::TreasuryPaused);
    require!(amount > 0, TreasuryError::ZeroWithdrawal);
    
    let is_admin = ctx.accounts.authority.key() == config.admin;
    // Let's assume for now admin queues both. The actual verification is done off-chain and the admin signs it.
    require!(is_admin, TreasuryError::Unauthorized); 
    
    let withdrawal_type = match request_type {
        0 => WithdrawalType::AdminWithdrawal,
        1 => WithdrawalType::FundedPayout,
        _ => return Err(TreasuryError::InvalidWithdrawalType.into()),
    };
    
    let clock = Clock::get()?;
    
    let withdrawal = &mut ctx.accounts.withdrawal_request;
    withdrawal.request_id = request_id;
    withdrawal.recipient = ctx.accounts.recipient.key();
    withdrawal.amount = amount;
    withdrawal.created_at = clock.unix_timestamp;
    withdrawal.unlocks_at = clock.unix_timestamp.checked_add(delay_seconds).unwrap();
    withdrawal.executed = false;
    withdrawal.cancelled = false;
    withdrawal.request_type = withdrawal_type;
    withdrawal.bump = ctx.bumps.withdrawal_request;
    
    config.withdrawal_count = config.withdrawal_count.checked_add(1).unwrap();
    
    msg!(
        "Queued withdrawal {} of amount {} for {}, unlocks at {}",
        request_id,
        amount,
        withdrawal.recipient,
        withdrawal.unlocks_at
    );
    Ok(())
}

#[derive(Accounts)]
#[instruction(request_id: u64)]
pub struct QueueWithdrawal<'info> {
    #[account(mut)]
    pub authority: Signer<'info>,
    
    /// CHECK: The recipient address
    pub recipient: AccountInfo<'info>,
    
    #[account(
        mut,
        seeds = [TREASURY_CONFIG_SEED],
        bump = treasury_config.bump,
    )]
    pub treasury_config: Account<'info, TreasuryConfig>,
    
    #[account(
        init,
        payer = authority,
        space = 8 + WithdrawalRequest::INIT_SPACE,
        seeds = [WITHDRAWAL_SEED, &request_id.to_le_bytes()],
        bump,
    )]
    pub withdrawal_request: Account<'info, WithdrawalRequest>,
    
    pub system_program: Program<'info, System>,
}
