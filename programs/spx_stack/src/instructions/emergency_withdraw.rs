use anchor_lang::prelude::*;
use anchor_spl::token::{self, Token, TokenAccount, Transfer};
use crate::state::Position;
use crate::errors::SpxError;

/// Always available to the position owner — cannot be blocked by pause or program state.
pub fn handler(ctx: Context<EmergencyWithdraw>) -> Result<()> {
    let pos = &ctx.accounts.position;
    let owner = pos.owner;
    let bump = pos.bump;
    let remaining = ctx.accounts.vault_token_account.amount;

    if remaining > 0 {
        let seeds: &[&[u8]] = &[b"position", owner.as_ref(), &[bump]];
        let signer = &[seeds];
        let cpi = CpiContext::new_with_signer(
            ctx.accounts.token_program.to_account_info(),
            Transfer {
                from: ctx.accounts.vault_token_account.to_account_info(),
                to: ctx.accounts.owner_token_account.to_account_info(),
                authority: ctx.accounts.position.to_account_info(),
            },
            signer,
        );
        token::transfer(cpi, remaining)?;
    }

    let pos = &mut ctx.accounts.position;
    pos.is_active = false;
    pos.total_deposited = 0;

    emit!(EmergencyWithdrawn {
        owner,
        amount: remaining,
    });

    Ok(())
}

#[event]
pub struct EmergencyWithdrawn {
    pub owner: Pubkey,
    pub amount: u64,
}

#[derive(Accounts)]
pub struct EmergencyWithdraw<'info> {
    #[account(mut)]
    pub owner: Signer<'info>,

    #[account(
        mut,
        seeds = [b"position", owner.key().as_ref()],
        bump = position.bump,
        has_one = owner @ SpxError::Unauthorized,
    )]
    pub position: Account<'info, Position>,

    #[account(
        mut,
        seeds = [b"vault_token", owner.key().as_ref()],
        bump,
    )]
    pub vault_token_account: Account<'info, TokenAccount>,

    #[account(
        mut,
        constraint = owner_token_account.owner == owner.key(),
        constraint = owner_token_account.mint == position.source_mint,
    )]
    pub owner_token_account: Account<'info, TokenAccount>,

    pub token_program: Program<'info, Token>,
}
