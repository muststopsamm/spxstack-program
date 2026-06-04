use anchor_lang::prelude::*;

#[account]
pub struct UserProfile {
    pub wallet: Pubkey,
    pub username: [u8; 32],
    pub username_len: u8,
    pub twitter_handle: [u8; 16],
    pub twitter_handle_len: u8,
    pub twitter_verified: bool,
    pub is_og: bool,
    pub conviction_score: u32,
    pub total_burned_contribution: u64,
    pub created_at: i64,
    pub bump: u8,
}

impl UserProfile {
    pub const LEN: usize = 8   // discriminator
        + 32   // wallet
        + 32   // username [u8; 32]
        + 1    // username_len
        + 16   // twitter_handle [u8; 16]
        + 1    // twitter_handle_len
        + 1    // twitter_verified
        + 1    // is_og
        + 4    // conviction_score
        + 8    // total_burned_contribution
        + 8    // created_at
        + 1;   // bump

    pub fn username_str(&self) -> &str {
        let len = self.username_len as usize;
        std::str::from_utf8(&self.username[..len]).unwrap_or("")
    }
}

/// PDA that reserves a username globally. Seeded by [b"username", username_bytes].
/// Existence proves the username is taken; wallet field points to owner.
#[account]
pub struct UsernameRegistry {
    pub wallet: Pubkey,
    pub bump: u8,
}

impl UsernameRegistry {
    pub const LEN: usize = 8 + 32 + 1; // 41 bytes
}
