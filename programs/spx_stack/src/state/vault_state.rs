use anchor_lang::prelude::*;

#[account]
#[derive(Default)]
pub struct VaultState {
    pub authority: Pubkey,
    pub builder_wallet: Pubkey,
    pub total_positions: u64,
    pub total_profiles: u64,
    pub total_volume: u64,
    pub is_paused: bool,
    pub bump: u8,
}

impl VaultState {
    pub const LEN: usize = 8   // discriminator
        + 32   // authority
        + 32   // builder_wallet
        + 8    // total_positions
        + 8    // total_profiles
        + 8    // total_volume
        + 1    // is_paused
        + 1;   // bump

    pub const OG_THRESHOLD: u64 = 1_500;
}
