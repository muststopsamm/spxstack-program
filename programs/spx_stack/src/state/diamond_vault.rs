use anchor_lang::prelude::*;

#[account]
#[derive(Default)]
pub struct DiamondVault {
    pub owner: Pubkey,
    pub spx_amount: u64,
    pub unlock_date: i64,
    pub penalty_bps: u16,
    pub locked_at: i64,
    pub is_locked: bool,
    pub bump: u8,
}

impl DiamondVault {
    pub const LEN: usize = 8   // discriminator
        + 32   // owner
        + 8    // spx_amount
        + 8    // unlock_date
        + 2    // penalty_bps
        + 8    // locked_at
        + 1    // is_locked
        + 1;   // bump
}
