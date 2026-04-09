use anchor_lang::prelude::*;

#[error_code]
pub enum ProfileError {
    #[msg("Unauthorized")]
    Unauthorized,
    
    #[msg("Profile already initialized")]
    AlreadyInitialized,
    
    #[msg("Insufficient Activation Deposit. User must deposit at least $5 to unlock free challenges.")]
    InsufficientActivationDeposit,
    
    #[msg("Free challenge already claimed")]
    FreeChallengeClaimed,
    
    #[msg("User is currently in an active challenge")]
    ActiveChallengeExists,
    
    #[msg("Funded account is inactive or breached")]
    FundedInactive,
    
    #[msg("Math Overflow")]
    MathOverflow,
}
