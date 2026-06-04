use anchor_lang::prelude::*;
use anchor_spl::token::{self, Token, TokenAccount, Mint, Burn};
use crate::state::BurnVault;
use crate::errors::SpxError;
use crate::utils::invoke_jupiter;

pub fn handler(ctx: Context<ExecuteMonthlyBurn>) -> Result<()> {
    let clock = Clock::get()?;
    let bv = &ctx.accounts.burn_vault;

    // Permissionless — anyone can call after 30-day interval
    require!(clock.unix_timestamp >= bv.next_burn, SpxError::BurnNotReady);
    require!(bv.pending_usdc > 0, SpxError::NoPendingBurn);

    let pending_usdc = bv.pending_usdc;
    let bv_bump = bv.bump;

    let seeds: &[&[u8]] = &[b"burn_vault", &[bv_bump]];
    let signer = &[seeds];

    // Snapshot SPX balance (should be 0 but safe to check)
    let spx_before = ctx.accounts.burn_vault_spx_account.amount;

    // Jupiter swap: pending_usdc USDC → SPX into burn_vault_spx_account
    invoke_jupiter(ctx.remaining_accounts, signer)?;

    // Reload to get actual SPX received
    ctx.accounts.burn_vault_spx_account.reload()?;
    let spx_bought = ctx
        .accounts
        .burn_vault_spx_account
        .amount
        .saturating_sub(spx_before);

    // Permanently burn all SPX received — supply is reduced forever
    if spx_bought > 0 {
        let burn_cpi = CpiContext::new_with_signer(
            ctx.accounts.token_program.to_account_info(),
            Burn {
                mint: ctx.accounts.spx_mint.to_account_info(),
                from: ctx.accounts.burn_vault_spx_account.to_account_info(),
                authority: ctx.accounts.burn_vault.to_account_info(),
            },
            signer,
        );
        token::burn(burn_cpi, spx_bought)?;
    }

    // Update burn vault state
    let bv = &mut ctx.accounts.burn_vault;
    bv.total_spx_burned = bv.total_spx_burned.checked_add(spx_bought).ok_or(SpxError::Overflow)?;
    bv.total_usdc_spent = bv
        .total_usdc_spent
        .checked_add(pending_usdc)
        .ok_or(SpxError::Overflow)?;
    bv.burn_count = bv.burn_count.checked_add(1).ok_or(SpxError::Overflow)?;
    bv.last_burn = clock.unix_timestamp;
    bv.next_burn = clock
        .unix_timestamp
        .checked_add(BurnVault::BURN_INTERVAL)
        .ok_or(SpxError::Overflow)?;
    bv.pending_usdc = 0;

    emit!(BurnExecuted {
        usdc_spent: pending_usdc,
        spx_burned: spx_bought,
        burn_count: bv.burn_count,
        timestamp: clock.unix_timestamp,
    });

    Ok(())
}

#[event]
pub struct BurnExecuted {
    pub usdc_spent: u64,
    pub spx_burned: u64,
    pub burn_count: u64,
    pub timestamp: i64,
}

#[derive(Accounts)]
pub struct ExecuteMonthlyBurn<'info> {
    /// Permissionless — any signer can trigger after the 30-day window
    pub caller: Signer<'info>,

    #[account(
        mut,
        seeds = [b"burn_vault"],
        bump = burn_vault.bump
    )]
    pub burn_vault: Account<'info, BurnVault>,

    /// Burn vault's USDC token account — source for Jupiter swap
    #[account(
        mut,
        seeds = [b"burn_usdc"],
        bump,
    )]
    pub burn_vault_usdc_account: Account<'info, TokenAccount>,

    /// Burn vault's SPX token account — receives swap output, immediately burned
    #[account(
        mut,
        seeds = [b"burn_spx"],
        bump,
    )]
    pub burn_vault_spx_account: Account<'info, TokenAccount>,

    /// SPX6900 token mint — required by token::burn to update supply
    #[account(mut)]
    pub spx_mint: Account<'info, Mint>,

    pub token_program: Program<'info, Token>,
}
