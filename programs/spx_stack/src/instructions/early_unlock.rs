use anchor_lang::prelude::*;
use anchor_spl::token::{self, Token, TokenAccount, Mint, Transfer, Burn};
use crate::state::{DiamondVault, BurnVault};
use crate::errors::SpxError;

pub fn handler(ctx: Context<EarlyUnlock>) -> Result<()> {
    let clock = Clock::get()?;
    let dv = &ctx.accounts.diamond_vault;

    require!(dv.is_locked, SpxError::NotLocked);
    // Enforce early: if unlock_date has passed, user should call unlock_spx instead
    require!(clock.unix_timestamp < dv.unlock_date, SpxError::UnlockDatePassed);

    let spx_amount = dv.spx_amount;
    let penalty_bps = dv.penalty_bps as u64;
    let owner = dv.owner;
    let bump = dv.bump;

    let penalty = spx_amount
        .checked_mul(penalty_bps)
        .ok_or(SpxError::Overflow)?
        .checked_div(10_000)
        .ok_or(SpxError::Overflow)?;
    let net_amount = spx_amount.checked_sub(penalty).ok_or(SpxError::Overflow)?;

    let seeds: &[&[u8]] = &[b"diamond_vault", owner.as_ref(), &[bump]];
    let signer = &[seeds];

    // Return net SPX to owner
    if net_amount > 0 {
        let cpi = CpiContext::new_with_signer(
            ctx.accounts.token_program.to_account_info(),
            Transfer {
                from: ctx.accounts.diamond_vault_spx_account.to_account_info(),
                to: ctx.accounts.owner_spx_account.to_account_info(),
                authority: ctx.accounts.diamond_vault.to_account_info(),
            },
            signer,
        );
        token::transfer(cpi, net_amount)?;
    }

    // Burn penalty SPX directly — permanently reduces supply
    if penalty > 0 {
        let burn_cpi = CpiContext::new_with_signer(
            ctx.accounts.token_program.to_account_info(),
            Burn {
                mint: ctx.accounts.spx_mint.to_account_info(),
                from: ctx.accounts.diamond_vault_spx_account.to_account_info(),
                authority: ctx.accounts.diamond_vault.to_account_info(),
            },
            signer,
        );
        token::burn(burn_cpi, penalty)?;

        let bv = &mut ctx.accounts.burn_vault;
        bv.total_spx_burned = bv.total_spx_burned.checked_add(penalty).ok_or(SpxError::Overflow)?;
        bv.burn_count = bv.burn_count.checked_add(1).ok_or(SpxError::Overflow)?;
    }

    let dv = &mut ctx.accounts.diamond_vault;
    dv.spx_amount = 0;
    dv.is_locked = false;

    emit!(EarlyUnlockEvent {
        owner,
        net_received: net_amount,
        penalty_burned: penalty,
    });

    Ok(())
}

#[event]
pub struct EarlyUnlockEvent {
    pub owner: Pubkey,
    pub net_received: u64,
    pub penalty_burned: u64,
}

#[derive(Accounts)]
pub struct EarlyUnlock<'info> {
    #[account(mut)]
    pub owner: Signer<'info>,

    #[account(
        mut,
        seeds = [b"diamond_vault", owner.key().as_ref()],
        bump = diamond_vault.bump,
        has_one = owner @ SpxError::Unauthorized,
    )]
    pub diamond_vault: Account<'info, DiamondVault>,

    #[account(
        mut,
        seeds = [b"diamond_spx", owner.key().as_ref()],
        bump,
    )]
    pub diamond_vault_spx_account: Account<'info, TokenAccount>,

    #[account(
        mut,
        constraint = owner_spx_account.owner == owner.key(),
    )]
    pub owner_spx_account: Account<'info, TokenAccount>,

    /// SPX6900 mint — required by token::burn
    #[account(mut)]
    pub spx_mint: Account<'info, Mint>,

    #[account(
        mut,
        seeds = [b"burn_vault"],
        bump = burn_vault.bump,
    )]
    pub burn_vault: Account<'info, BurnVault>,

    pub token_program: Program<'info, Token>,
}
