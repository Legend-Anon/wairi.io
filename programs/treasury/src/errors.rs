use anchor_lang::prelude::*;

#[error_code]
pub enum TreasuryError {
    #[msg("Treasury is currently paused")]
    TreasuryPaused,
    
    #[msg("Unauthorized access")]
    Unauthorized,
    
    #[msg("Math Overflow")]
    MathOverflow,
    
    #[msg("Invalid Fee Type")]
    InvalidFeeType,
    
    #[msg("Cannot refer yourself")]
    SelfReferral,
    
    #[msg("No commission to claim")]
    ZeroCommission,
    
    #[msg("Withdrawal request is not ready to execute yet")]
    TimelockNotExpired,
    
    #[msg("Withdrawal has already been executed")]
    AlreadyExecuted,
    
    #[msg("Withdrawal request has been cancelled")]
    Cancelled,
    
    #[msg("Withdrawal amount cannot be zero")]
    ZeroWithdrawal,
    
    #[msg("Insufficient treasury funds")]
    InsufficientFunds,
    
    #[msg("Invalid Withdrawal Type")]
    InvalidWithdrawalType,
}
