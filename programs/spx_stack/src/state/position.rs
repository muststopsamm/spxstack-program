use anchor_lang::prelude::*;

#[derive(AnchorSerialize, AnchorDeserialize, Clone, PartialEq, Default)]
pub enum LimitMode {
    /// Advance the timer and skip this interval's buy
    #[default]
    Skip,
    /// Hold the timer; retry on the next crank execution
    Queue,
}

/// A single sniper price level — triggered when oracle price drops to or below price_usd.
#[derive(AnchorSerialize, AnchorDeserialize, Clone, Default)]
pub struct SniperLevel {
    /// Trigger price in micro-USD (6 decimals, same as Pyth normalized output)
    pub price_usd: u64,
    /// USDC to spend at this level; 0 = use position.amount_per_buy
    pub amount: u64,
    pub is_active: bool,
}

impl SniperLevel {
    pub const LEN: usize = 8 + 8 + 1; // 17 bytes
}

#[account]
pub struct Position {
    pub owner: Pubkey,
    /// SPX tokens land directly here after every swap — immutable after creation
    pub recipient: Pubkey,
    pub source_mint: Pubkey,
    pub amount_per_buy: u64,
    pub interval_seconds: i64,
    pub next_execution: i64,
    pub total_deposited: u64,
    pub total_spent: u64,
    pub total_spx_received: u64,
    pub buys_executed: u32,
    pub buys_skipped: u32,
    pub is_active: bool,
    pub is_paused: bool,
    pub slippage_bps: u16,
    pub limit_order_enabled: bool,
    pub limit_price_usd: u64,
    pub limit_expiry: i64,
    pub limit_mode: LimitMode,
    pub created_at: i64,
    pub last_executed_at: i64,
    pub streak_weeks: u32,
    pub longest_streak: u32,
    pub sniper_levels: [SniperLevel; 5],
    pub sniper_count: u8,
    pub bump: u8,
}

impl Position {
    pub const LEN: usize = 8    // discriminator
        + 32    // owner
        + 32    // recipient
        + 32    // source_mint
        + 8     // amount_per_buy
        + 8     // interval_seconds
        + 8     // next_execution
        + 8     // total_deposited
        + 8     // total_spent
        + 8     // total_spx_received
        + 4     // buys_executed
        + 4     // buys_skipped
        + 1     // is_active
        + 1     // is_paused
        + 2     // slippage_bps
        + 1     // limit_order_enabled
        + 8     // limit_price_usd
        + 8     // limit_expiry
        + 1     // limit_mode
        + 8     // created_at
        + 8     // last_executed_at
        + 4     // streak_weeks
        + 4     // longest_streak
        + (SniperLevel::LEN * 5)  // sniper_levels = 85
        + 1     // sniper_count
        + 1;    // bump

    pub const MIN_AMOUNT: u64 = 10_000_000;      // $10 USDC (6 decimals)
    pub const MAX_AMOUNT: u64 = 10_000_000_000;  // $10,000 USDC
    pub const MIN_INTERVAL: i64 = 3_600;         // 1 hour minimum
    pub const MAX_SLIPPAGE_BPS: u16 = 500;       // 5% maximum
    pub const MAX_SNIPER_LEVELS: u8 = 5;
    pub const WEEK_SECONDS: i64 = 7 * 24 * 60 * 60; // 604,800
}
