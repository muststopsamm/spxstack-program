use anchor_lang::prelude::*;
use anchor_spl::token::{self, Token, TokenAccount, Transfer};
use crate::state::{VaultState, BurnVault};
use crate::errors::SpxError;

pub fn handler(ctx: Context<TipCreator>, amount: u64) -> Result<()> {
    require!(amount > 0, SpxError::InvalidAmount);
    require!(
        ctx.accounts.creator.key() != ctx.accounts.tipper.key(),
        SpxError::CannotTipYourself
    );

    // 1% to builder wallet
    let builder_fee = amount
        .checked_mul(100)
        .ok_or(SpxError::Overflow)?
        .checked_div(10_000)
        .ok_or(SpxError::Overflow)?;

    // 1% to burn vault
    let burn_fee = amount
        .checked_mul(100)
        .ok_or(SpxError::Overflow)?
        .checked_div(10_000)
        .ok_or(SpxError::Overflow)?;

    // 98% to creator
    let creator_amount = amount
        .checked_sub(builder_fee)
        .ok_or(SpxError::Overflow)?
        .checked_sub(burn_fee)
        .ok_or(SpxError::Overflow)?;

    // Transfer 98% to creator
    token::transfer(
        CpiContext::new(
            ctx.accounts.token_program.to_account_info(),
            Transfer {
                from: ctx.accounts.tipper_spx_account.to_account_info(),
                to: ctx.accounts.creator_spx_account.to_account_info(),
                authority: ctx.accounts.tipper.to_account_info(),
            },
        ),
        creator_amount,
    )?;

    // Transfer 1% to builder wallet
    if builder_fee > 0 {
        token::transfer(
            CpiContext::new(
                ctx.accounts.token_program.to_account_info(),
                Transfer {
                    from: ctx.accounts.tipper_spx_account.to_account_info(),
                    to: ctx.accounts.builder_spx_account.to_account_info(),
                    authority: ctx.accounts.tipper.to_account_info(),
                },
            ),
            builder_fee,
        )?;
    }

    // Transfer 1% to burn vault SPX accumulator
    if burn_fee > 0 {
        token::transfer(
            CpiContext::new(
                ctx.accounts.token_program.to_account_info(),
                Transfer {
                    from: ctx.accounts.tipper_spx_account.to_account_info(),
                    to: ctx.accounts.burn_vault_spx_account.to_account_info(),
                    authority: ctx.accounts.tipper.to_account_info(),
                },
            ),
            burn_fee,
        )?;
    }

    let clock = Clock::get()?;
    emit!(TipSent {
        from: ctx.accounts.tipper.key(),
        to: ctx.accounts.creator.key(),
        amount,
        creator_amount,
        builder_fee,
        burn_fee,
        timestamp: clock.unix_timestamp,
    });

    Ok(())
}

#[event]
pub struct TipSent {
    pub from: Pubkey,
    pub to: Pubkey,
    pub amount: u64,
    pub creator_amount: u64,
    pub builder_fee: u64,
    pub burn_fee: u64,
    pub timestamp: i64,
}

#[derive(Accounts)]
pub struct TipCreator<'info> {
    #[account(mut)]
    pub tipper: Signer<'info>,

    /// CHECK: creator wallet — just a destination, no validation needed
    pub creator: AccountInfo<'info>,

    #[account(
        seeds = [b"vault_state"],
        bump = vault_state.bump,
    )]
    pub vault_state: Account<'info, VaultState>,

    #[account(
        mut,
        seeds = [b"burn_vault"],
        bump = burn_vault.bump,
    )]
    pub burn_vault: Account<'info, BurnVault>,

    /// Tipper's SPX token account
    #[account(
        mut,
        constraint = tipper_spx_account.owner == tipper.key() @ SpxError::Unauthorized,
    )]
    pub tipper_spx_account: Account<'info, TokenAccount>,

    /// Creator's SPX token account
    #[account(
        mut,
        constraint = creator_spx_account.owner == creator.key() @ SpxError::Unauthorized,
    )]
    pub creator_spx_account: Account<'info, TokenAccount>,

    /// Builder wallet SPX token account
    #[account(
        mut,
        constraint = builder_spx_account.owner == vault_state.builder_wallet @ SpxError::Unauthorized,
    )]
    pub builder_spx_account: Account<'info, TokenAccount>,

    /// Burn vault SPX accumulator (burn_spx PDA)
    #[account(
        mut,
        seeds = [b"burn_spx"],
        bump,
    )]
    pub burn_vault_spx_account: Account<'info, TokenAccount>,

    pub token_program: Program<'info, Token>,
}
