use anchor_lang::prelude::*;
use crate::state::{VaultState, UserProfile, UsernameRegistry};
use crate::errors::SpxError;

const BLOCKLIST: &[&str] = &[
    "admin", "official", "team", "support", "staff", "moderator", "mod",
    "null", "undefined", "root", "sudo", "owner", "authority",
];

pub fn handler(
    ctx: Context<CreateProfile>,
    username: String,
    twitter_handle: String,
) -> Result<()> {
    let bytes = username.as_bytes();
    let len = bytes.len();

    require!(len >= 3, SpxError::UsernameTooShort);
    require!(len <= 32, SpxError::UsernameTooLong);
    require!(
        bytes.iter().all(|&b| b.is_ascii_alphanumeric() || b == b'_'),
        SpxError::UsernameInvalidChars
    );
    require!(
        !BLOCKLIST.contains(&username.to_lowercase().as_str()),
        SpxError::UsernameBlocklisted
    );

    let th_bytes = twitter_handle.as_bytes();
    require!(th_bytes.len() <= 15, SpxError::TwitterHandleTooLong);

    let clock = Clock::get()?;
    let vs = &mut ctx.accounts.vault_state;

    let is_og = vs.total_profiles < VaultState::OG_THRESHOLD;
    vs.total_profiles = vs.total_profiles.checked_add(1).ok_or(SpxError::Overflow)?;

    // Register username uniqueness PDA — init fails with AlreadyInUse if taken
    let reg = &mut ctx.accounts.username_registry;
    reg.wallet = ctx.accounts.wallet.key();
    reg.bump = ctx.bumps.username_registry;

    let profile = &mut ctx.accounts.user_profile;
    profile.wallet = ctx.accounts.wallet.key();
    profile.username_len = len as u8;
    profile.username[..len].copy_from_slice(bytes);

    let th_len = th_bytes.len();
    profile.twitter_handle_len = th_len as u8;
    if th_len > 0 {
        profile.twitter_handle[..th_len].copy_from_slice(th_bytes);
    }

    profile.twitter_verified = false;
    profile.is_og = is_og;
    profile.conviction_score = 0;
    profile.total_burned_contribution = 0;
    profile.created_at = clock.unix_timestamp;
    profile.bump = ctx.bumps.user_profile;

    Ok(())
}

#[derive(Accounts)]
#[instruction(username: String)]
pub struct CreateProfile<'info> {
    #[account(mut)]
    pub wallet: Signer<'info>,

    #[account(
        mut,
        seeds = [b"vault_state"],
        bump = vault_state.bump
    )]
    pub vault_state: Account<'info, VaultState>,

    #[account(
        init,
        payer = wallet,
        space = UserProfile::LEN,
        seeds = [b"user_profile", wallet.key().as_ref()],
        bump
    )]
    pub user_profile: Account<'info, UserProfile>,

    /// Uniqueness PDA — init fails automatically if username already exists
    #[account(
        init,
        payer = wallet,
        space = UsernameRegistry::LEN,
        seeds = [b"username", username.as_bytes()],
        bump
    )]
    pub username_registry: Account<'info, UsernameRegistry>,

    pub system_program: Program<'info, System>,
}
