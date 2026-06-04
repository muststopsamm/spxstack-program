use anchor_lang::prelude::*;

#[account]
#[derive(Default)]
pub struct BurnVault {
    pub total_spx_burned: u64,
    pub total_usdc_spent: u64,
    pub burn_count: u64,
    pub last_burn: i64,
    pub next_burn: i64,
    pub pending_usdc: u64,
    pub bump: u8,
}

impl BurnVault {
    pub const LEN: usize = 8   // discriminator
        + 8    // total_spx_burned
        + 8    // total_usdc_spent
        + 8    // burn_count
        + 8    // last_burn
        + 8    // next_burn
        + 8    // pending_usdc
        + 1;   // bump

    pub const BURN_INTERVAL: i64 = 30 * 24 * 60 * 60; // 30 days in seconds
}
