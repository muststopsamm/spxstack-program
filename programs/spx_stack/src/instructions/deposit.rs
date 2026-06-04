use anchor_lang::prelude::*;
use anchor_spl::token::{self, Token, TokenAccount, Transfer};
use crate::state::Position;
use crate::errors::SpxError;

pub fn handler(ctx: Context<Deposit>, amount: u64) -> Result<()> {
    require!(amount > 0, SpxError::InvalidAmount);
    let pos = &mut ctx.accounts.position;
    require!(pos.is_active, SpxError::PositionInactive);

    let cpi = CpiContext::new(
        ctx.accounts.token_program.to_account_info(),
        Transfer {
            from: ctx.accounts.user_token_account.to_account_info(),
            to: ctx.accounts.vault_token_account.to_account_info(),
            authority: ctx.accounts.owner.to_account_info(),
        },
    );
    token::transfer(cpi, amount)?;

    pos.total_deposited = pos.total_deposited.checked_add(amount).ok_or(SpxError::Overflow)?;

    emit!(Deposited {
        owner: pos.owner,
        amount,
        new_balance: pos.total_deposited,
    });

    Ok(())
}

#[event]
pub struct Deposited {
    pub owner: Pubkey,
    pub amount: u64,
    pub new_balance: u64,
}

#[derive(Accounts)]
pub struct Deposit<'info> {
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
        constraint = user_token_account.mint == position.source_mint,
        constraint = user_token_account.owner == owner.key(),
    )]
    pub user_token_account: Account<'info, TokenAccount>,

    pub token_program: Program<'info, Token>,
}
