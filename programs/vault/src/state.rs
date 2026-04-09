use anchor_lang::prelude::*;

// ─── Vault Config (Singleton) ────────────────────────────────────────────────

#[account]
#[derive(InitSpace)]
pub struct VaultConfig {
    /// Admin authority — can create/resolve markets, pause vault
    pub admin: Pubkey,
    /// USDC SPL token mint address
    pub usdc_mint: Pubkey,
    /// Program-owned USDC token account (ATA)
    pub vault_token_account: Pubkey,
    /// Treasury program/address for fee forwarding
    pub treasury: Pubkey,
    /// Cumulative USDC deposited by all users
    pub total_deposited: u64,
    /// Cumulative USDC withdrawn by all users
    pub total_withdrawn: u64,
    /// Number of markets settled
    pub total_markets_settled: u64,
    /// Total USDC paid out to winning traders
    pub total_winnings_paid: u64,
    /// Funded account withdrawal delay (7 days = 604800)
    pub funded_withdrawal_delay: i64,
    /// Max funded withdrawal per request ($500 = 500_000_000)
    pub funded_max_withdrawal: u64,
    /// Emergency pause flag
    pub paused: bool,
    /// Bump seed for PDA derivation
    pub bump: u8,
}

// ─── User Balance ────────────────────────────────────────────────────────────

#[account]
#[derive(InitSpace)]
pub struct UserBalance {
    /// Wallet address of the user
    pub owner: Pubkey,
    /// Total USDC deposited (lifetime)
    pub deposited: u64,
    /// Currently available balance (not locked in markets)
    pub available: u64,
    /// Currently locked in active market positions
    pub locked_in_markets: u64,
    /// Lifetime winnings earned
    pub total_winnings: u64,
    /// Bump seed
    pub bump: u8,
}

// ─── Market Settlement ───────────────────────────────────────────────────────

#[derive(AnchorSerialize, AnchorDeserialize, Clone, Copy, PartialEq, Eq, InitSpace, Debug)]
#[repr(u8)]
pub enum MarketStatus {
    Open = 0,
    Closed = 1,
    ResolvedYes = 2,
    ResolvedNo = 3,
    Void = 4,
}

#[derive(AnchorSerialize, AnchorDeserialize, Clone, Copy, PartialEq, Eq, InitSpace, Debug)]
#[repr(u8)]
pub enum FeeType {
    /// 2% of total pool
    Standard = 0,
    /// 5% of total pool
    Jackpot = 1,
}

#[account]
#[derive(InitSpace)]
pub struct MarketSettlement {
    /// Unique market identifier
    pub market_id: u64,
    /// Current status of the market
    pub status: MarketStatus,
    /// Fee type: Standard (2%) or Jackpot (5%)
    pub fee_type: FeeType,
    /// Keccak256 hash of the question string
    pub question_hash: [u8; 32],
    /// External oracle / odds-API reference key
    pub external_id: [u8; 32],
    /// Unix timestamp after which no new positions accepted
    pub closing_time: i64,
    /// Gross USDC deposited on YES side
    pub yes_pool: u64,
    /// Gross USDC deposited on NO side
    pub no_pool: u64,
    /// Total pool minus protocol fee (set at resolution)
    pub net_pool: u64,
    /// Pool size of the winning side
    pub winning_pool: u64,
    /// USDC forwarded to treasury as fee
    pub fee_sent: u64,
    /// Timestamp when market was created
    pub created_at: i64,
    /// Timestamp when market was resolved
    pub resolved_at: i64,
    /// Bump seed
    pub bump: u8,
}

// ─── User Position ───────────────────────────────────────────────────────────

#[account]
#[derive(InitSpace)]
pub struct UserPosition {
    /// Market this position belongs to
    pub market_id: u64,
    /// Owner wallet address
    pub owner: Pubkey,
    /// USDC deposited on YES side
    pub yes_amount: u64,
    /// USDC deposited on NO side
    pub no_amount: u64,
    /// Whether winnings have been claimed
    pub claimed: bool,
    /// Bump seed
    pub bump: u8,
}

// ─── Constants ───────────────────────────────────────────────────────────────

pub const STANDARD_FEE_BPS: u64 = 200;   // 2%
pub const JACKPOT_FEE_BPS: u64 = 500;    // 5%
pub const BPS_BASE: u64 = 10_000;
pub const MIN_POSITION: u64 = 1_000_000; // $1.00 USDC (6 decimals)

pub const VAULT_CONFIG_SEED: &[u8] = b"vault_config";
pub const USER_BALANCE_SEED: &[u8] = b"balance";
pub const MARKET_SEED: &[u8] = b"market";
pub const POSITION_SEED: &[u8] = b"position";
