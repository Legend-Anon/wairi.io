use anchor_lang::prelude::*;

#[error_code]
pub enum VaultError {
    #[msg("Vault is currently paused")]
    VaultPaused,
    
    #[msg("Unauthorized: only admin can perform this action")]
    Unauthorized,
    
    #[msg("Deposit amount must be greater than zero")]
    ZeroDeposit,
    
    #[msg("Insufficient available balance for withdrawal")]
    InsufficientBalance,
    
    #[msg("Withdrawal amount must be greater than zero")]
    ZeroWithdrawal,
    
    #[msg("Position amount below $1 minimum")]
    BelowMinPosition,
    
    #[msg("Market is not open for trading")]
    MarketNotOpen,
    
    #[msg("Market has passed its closing time")]
    MarketClosed,
    
    #[msg("Market has already been resolved")]
    AlreadyResolved,
    
    #[msg("Invalid outcome: must be YES (2), NO (3), or VOID (4)")]
    InvalidOutcome,
    
    #[msg("Market pool is empty — cannot resolve with YES/NO")]
    EmptyPool,
    
    #[msg("Market has not been resolved yet")]
    NotResolved,
    
    #[msg("Payout has already been claimed")]
    AlreadyClaimed,
    
    #[msg("No position found for this market")]
    NoPosition,
    
    #[msg("No winning position on the resolved side")]
    NoWinningPosition,
    
    #[msg("Calculated payout is zero")]
    ZeroPayout,
    
    #[msg("Invalid fee type: must be 0 (Standard) or 1 (Jackpot)")]
    InvalidFeeType,
    
    #[msg("Closing time must be in the future")]
    ClosingTimeInPast,
    
    #[msg("Arithmetic overflow in calculation")]
    MathOverflow,
    
    #[msg("Market is not in OPEN or CLOSED status")]
    MarketNotResolvable,
}
