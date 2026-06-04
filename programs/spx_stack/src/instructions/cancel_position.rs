use anchor_lang::prelude::*;
use anchor_spl::token::{self, Token, TokenAccount, Transfer, CloseAccount};
use crate::state::Position;
use crate::errors::SpxError;

pub fn handler(ctx: Context<CancelPosition>) -> Result<()> {
    let remaining = ctx.accounts.vault_token_account.amount;
    let owner = ctx.accounts.position.owner;
    let bump = ctx.accounts.position.bump;

    let seeds = &[b"position" as &[u8], owner.as_ref(), &[bump]];
    let signer = &[&seeds[..]];

    // Return any remaining funds to owner
    if remaining > 0 {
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

    // Close vault token account — returns rent lamports to owner
    let close_cpi = CpiContext::new_with_signer(
        ctx.accounts.token_program.to_account_info(),
        CloseAccount {
            account: ctx.accounts.vault_token_account.to_account_info(),
            destination: ctx.accounts.owner.to_account_info(),
            authority: ctx.accounts.position.to_account_info(),
        },
        signer,
    );
    token::close_account(close_cpi)?;

    emit!(PositionCancelled {
        owner,
        funds_returned: remaining,
    });

    Ok(())
}

#[event]
pub struct PositionCancelled {
    pub owner: Pubkey,
    pub funds_returned: u64,
}

#[derive(Accounts)]
pub struct CancelPosition<'info> {
    #[account(mut)]
    pub owner: Signer<'info>,

    #[account(
        mut,
        seeds = [b"position", owner.key().as_ref()],
        bump = position.bump,
        has_one = owner @ SpxError::Unauthorized,
        close = owner,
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
    pub system_program: Program<'info, System>,
}
