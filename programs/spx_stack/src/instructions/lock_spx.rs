use anchor_lang::prelude::*;
use anchor_spl::token::{self, Token, TokenAccount, Mint, Transfer};
use crate::state::DiamondVault;
use crate::errors::SpxError;

pub fn handler(
    ctx: Context<LockSpx>,
    spx_amount: u64,
    unlock_date: i64,
    penalty_bps: u16,
) -> Result<()> {
    let clock = Clock::get()?;
    require!(spx_amount > 0, SpxError::InvalidAmount);
    require!(unlock_date > clock.unix_timestamp, SpxError::InvalidUnlockDate);
    require!(!ctx.accounts.diamond_vault.is_locked, SpxError::AlreadyLocked);

    let cpi = CpiContext::new(
        ctx.accounts.token_program.to_account_info(),
        Transfer {
            from: ctx.accounts.owner_spx_account.to_account_info(),
            to: ctx.accounts.diamond_vault_spx_account.to_account_info(),
            authority: ctx.accounts.owner.to_account_info(),
        },
    );
    token::transfer(cpi, spx_amount)?;

    let dv = &mut ctx.accounts.diamond_vault;
    dv.owner = ctx.accounts.owner.key();
    dv.spx_amount = spx_amount;
    dv.unlock_date = unlock_date;
    dv.penalty_bps = penalty_bps;
    dv.locked_at = clock.unix_timestamp;
    dv.is_locked = true;

    emit!(SpxLocked {
        owner: dv.owner,
        spx_amount,
        unlock_date,
        penalty_bps,
    });

    Ok(())
}

#[event]
pub struct SpxLocked {
    pub owner: Pubkey,
    pub spx_amount: u64,
    pub unlock_date: i64,
    pub penalty_bps: u16,
}

#[derive(Accounts)]
pub struct LockSpx<'info> {
    #[account(mut)]
    pub owner: Signer<'info>,

    #[account(
        init_if_needed,
        payer = owner,
        space = DiamondVault::LEN,
        seeds = [b"diamond_vault", owner.key().as_ref()],
        bump,
        // Prevent locking over an existing active lock
        constraint = !diamond_vault.is_locked @ SpxError::AlreadyLocked,
    )]
    pub diamond_vault: Account<'info, DiamondVault>,

    #[account(
        init_if_needed,
        payer = owner,
        token::mint = spx_mint,
        token::authority = diamond_vault,
        seeds = [b"diamond_spx", owner.key().as_ref()],
        bump
    )]
    pub diamond_vault_spx_account: Account<'info, TokenAccount>,

    #[account(
        mut,
        constraint = owner_spx_account.owner == owner.key(),
        constraint = owner_spx_account.mint == spx_mint.key(),
    )]
    pub owner_spx_account: Account<'info, TokenAccount>,

    pub spx_mint: Account<'info, Mint>,
    pub token_program: Program<'info, Token>,
    pub system_program: Program<'info, System>,
    pub rent: Sysvar<'info, Rent>,
}
