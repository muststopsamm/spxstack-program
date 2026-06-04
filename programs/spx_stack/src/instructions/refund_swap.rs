use anchor_lang::prelude::*;
use anchor_spl::token::{self, Token, TokenAccount, Transfer};
use crate::state::{Position, VaultState};
use crate::errors::SpxError;

/// Called by the crank when a Jupiter swap fails after execute_swap already
/// moved USDC out of the user's vault. Returns the swap amount to the vault
/// so the user can emergency_withdraw, and resets next_execution so the
/// crank will retry on its next run.
pub fn handler(ctx: Context<RefundSwap>, amount: u64) -> Result<()> {
    require!(amount > 0, SpxError::InvalidAmount);

    // Transfer USDC from crank ATA back to user's vault
    let cpi = CpiContext::new(
        ctx.accounts.token_program.to_account_info(),
        Transfer {
            from: ctx.accounts.crank_usdc_account.to_account_info(),
            to: ctx.accounts.vault_token_account.to_account_info(),
            authority: ctx.accounts.crank.to_account_info(),
        },
    );
    token::transfer(cpi, amount)?;

    // Restore balance so emergency_withdraw can return it
    let pos = &mut ctx.accounts.position;
    pos.total_deposited = pos.total_deposited
        .checked_add(amount)
        .ok_or(SpxError::Overflow)?;

    // Reset timer so crank retries on next run
    pos.next_execution = Clock::get()?.unix_timestamp;

    emit!(SwapRefunded {
        owner: pos.owner,
        amount,
    });

    Ok(())
}

#[event]
pub struct SwapRefunded {
    pub owner: Pubkey,
    pub amount: u64,
}

#[derive(Accounts)]
pub struct RefundSwap<'info> {
    /// Must be the authorized crank / builder wallet
    #[account(
        constraint = (
            vault_state.builder_wallet == crank.key()
        ) @ SpxError::Unauthorized
    )]
    pub crank: Signer<'info>,

    #[account(seeds = [b"vault_state"], bump = vault_state.bump)]
    pub vault_state: Account<'info, VaultState>,

    #[account(
        mut,
        seeds = [b"position", position.owner.as_ref()],
        bump = position.bump,
    )]
    pub position: Account<'info, Position>,

    #[account(
        mut,
        seeds = [b"vault_token", position.owner.as_ref()],
        bump,
    )]
    pub vault_token_account: Account<'info, TokenAccount>,

    /// Crank's USDC ATA — source of the refund
    #[account(
        mut,
        constraint = crank_usdc_account.owner == crank.key(),
        constraint = crank_usdc_account.mint == vault_token_account.mint,
    )]
    pub crank_usdc_account: Account<'info, TokenAccount>,

    pub token_program: Program<'info, Token>,
}
