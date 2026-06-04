use anchor_lang::prelude::*;
use anchor_spl::token::{Token, TokenAccount, Mint};
use crate::state::{VaultState, BurnVault};

pub fn handler(ctx: Context<Initialize>) -> Result<()> {
    let clock = Clock::get()?;

    let vs = &mut ctx.accounts.vault_state;
    vs.authority = ctx.accounts.authority.key();
    vs.builder_wallet = ctx.accounts.builder_wallet.key();
    vs.total_positions = 0;
    vs.total_profiles = 0;
    vs.total_volume = 0;
    vs.is_paused = false;
    vs.bump = ctx.bumps.vault_state;

    let bv = &mut ctx.accounts.burn_vault;
    bv.total_spx_burned = 0;
    bv.total_usdc_spent = 0;
    bv.burn_count = 0;
    bv.last_burn = 0;
    bv.next_burn = clock.unix_timestamp
        .checked_add(BurnVault::BURN_INTERVAL)
        .unwrap_or(i64::MAX);
    bv.pending_usdc = 0;
    bv.bump = ctx.bumps.burn_vault;

    Ok(())
}

#[derive(Accounts)]
pub struct Initialize<'info> {
    #[account(mut)]
    pub authority: Signer<'info>,

    /// CHECK: stored as builder_wallet for fee routing; validated off-chain
    pub builder_wallet: UncheckedAccount<'info>,

    #[account(
        init,
        payer = authority,
        space = VaultState::LEN,
        seeds = [b"vault_state"],
        bump
    )]
    pub vault_state: Account<'info, VaultState>,

    #[account(
        init,
        payer = authority,
        space = BurnVault::LEN,
        seeds = [b"burn_vault"],
        bump
    )]
    pub burn_vault: Account<'info, BurnVault>,

    /// USDC token account owned by burn_vault PDA — accumulates protocol burn fees
    #[account(
        init,
        payer = authority,
        token::mint = usdc_mint,
        token::authority = burn_vault,
        seeds = [b"burn_usdc"],
        bump
    )]
    pub burn_vault_usdc_account: Account<'info, TokenAccount>,

    /// SPX token account owned by burn_vault PDA — receives Jupiter output before burning
    #[account(
        init,
        payer = authority,
        token::mint = spx_mint,
        token::authority = burn_vault,
        seeds = [b"burn_spx"],
        bump
    )]
    pub burn_vault_spx_account: Account<'info, TokenAccount>,

    pub usdc_mint: Account<'info, Mint>,
    pub spx_mint: Account<'info, Mint>,

    pub token_program: Program<'info, Token>,
    pub system_program: Program<'info, System>,
    pub rent: Sysvar<'info, Rent>,
}
