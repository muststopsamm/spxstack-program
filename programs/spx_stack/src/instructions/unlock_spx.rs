use anchor_lang::prelude::*;
use anchor_spl::token::{self, Token, TokenAccount, Transfer};
use crate::state::DiamondVault;
use crate::errors::SpxError;

pub fn handler(ctx: Context<UnlockSpx>) -> Result<()> {
    let clock = Clock::get()?;
    let dv = &ctx.accounts.diamond_vault;

    require!(dv.is_locked, SpxError::NotLocked);
    require!(clock.unix_timestamp >= dv.unlock_date, SpxError::StillLocked);

    let spx_amount = dv.spx_amount;
    let owner = dv.owner;
    let bump = dv.bump;

    let seeds: &[&[u8]] = &[b"diamond_vault", owner.as_ref(), &[bump]];
    let signer = &[seeds];

    let cpi = CpiContext::new_with_signer(
        ctx.accounts.token_program.to_account_info(),
        Transfer {
            from: ctx.accounts.diamond_vault_spx_account.to_account_info(),
            to: ctx.accounts.owner_spx_account.to_account_info(),
            authority: ctx.accounts.diamond_vault.to_account_info(),
        },
        signer,
    );
    token::transfer(cpi, spx_amount)?;

    let dv = &mut ctx.accounts.diamond_vault;
    dv.spx_amount = 0;
    dv.is_locked = false;

    emit!(SpxUnlocked {
        owner,
        spx_amount,
    });

    Ok(())
}

#[event]
pub struct SpxUnlocked {
    pub owner: Pubkey,
    pub spx_amount: u64,
}

#[derive(Accounts)]
pub struct UnlockSpx<'info> {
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

    pub token_program: Program<'info, Token>,
}
