use anchor_lang::prelude::*;
use anchor_spl::token::{self, Token, TokenAccount, Transfer};
use crate::state::{Position, VaultState, BurnVault};
use crate::errors::SpxError;
use crate::utils::{calculate_fees, get_pyth_price, invoke_jupiter};

pub fn handler(ctx: Context<ExecuteSniper>, level_index: u8) -> Result<()> {
    let clock = Clock::get()?;

    require!(!ctx.accounts.vault_state.is_paused, SpxError::ProgramPaused);

    {
        let pos = &ctx.accounts.position;
        require!(pos.is_active, SpxError::PositionInactive);
        require!(!pos.is_paused, SpxError::PositionPaused);
        require!((level_index as usize) < (pos.sniper_count as usize), SpxError::InvalidSniperIndex);
        require!(
            pos.sniper_levels[level_index as usize].is_active,
            SpxError::SniperPriceNotReached
        );
    }

    // Validate oracle price has reached the sniper level
    let oracle_price =
        get_pyth_price(&ctx.accounts.pyth_price_feed, clock.unix_timestamp as u64)?;

    let (amount_per_buy, level_price_usd) = {
        let pos = &ctx.accounts.position;
        let level = &pos.sniper_levels[level_index as usize];
        require!(oracle_price <= level.price_usd, SpxError::SniperPriceNotReached);
        let amount = if level.amount > 0 { level.amount } else { pos.amount_per_buy };
        require!(pos.total_deposited >= amount, SpxError::InsufficientFunds);
        (amount, level.price_usd)
    };

    let conviction_score = (ctx.accounts.position.total_spent / 1_000_000) as u32;
    let (builder_fee, burn_fee, swap_amount) = calculate_fees(amount_per_buy, conviction_score)?;
    let owner_key = ctx.accounts.position.owner;
    let pos_bump = ctx.accounts.position.bump;

    let seeds: &[&[u8]] = &[b"position", owner_key.as_ref(), &[pos_bump]];
    let signer = &[seeds];

    if builder_fee > 0 {
        let cpi = CpiContext::new_with_signer(
            ctx.accounts.token_program.to_account_info(),
            Transfer {
                from: ctx.accounts.vault_token_account.to_account_info(),
                to: ctx.accounts.builder_token_account.to_account_info(),
                authority: ctx.accounts.position.to_account_info(),
            },
            signer,
        );
        token::transfer(cpi, builder_fee)?;
    }

    if burn_fee > 0 {
        let cpi = CpiContext::new_with_signer(
            ctx.accounts.token_program.to_account_info(),
            Transfer {
                from: ctx.accounts.vault_token_account.to_account_info(),
                to: ctx.accounts.burn_vault_usdc_account.to_account_info(),
                authority: ctx.accounts.position.to_account_info(),
            },
            signer,
        );
        token::transfer(cpi, burn_fee)?;
        ctx.accounts.burn_vault.pending_usdc = ctx
            .accounts
            .burn_vault
            .pending_usdc
            .checked_add(burn_fee)
            .ok_or(SpxError::Overflow)?;
    }

    let spx_before = ctx.accounts.recipient_spx_account.amount;
    invoke_jupiter(ctx.remaining_accounts, signer)?;
    ctx.accounts.recipient_spx_account.reload()?;
    let spx_received = ctx
        .accounts
        .recipient_spx_account
        .amount
        .saturating_sub(spx_before);

    let pos = &mut ctx.accounts.position;
    pos.total_deposited = pos
        .total_deposited
        .checked_sub(amount_per_buy)
        .ok_or(SpxError::Overflow)?;
    pos.total_spent = pos.total_spent.checked_add(amount_per_buy).ok_or(SpxError::Overflow)?;
    pos.total_spx_received = pos
        .total_spx_received
        .checked_add(spx_received)
        .ok_or(SpxError::Overflow)?;
    pos.buys_executed = pos.buys_executed.checked_add(1).ok_or(SpxError::Overflow)?;
    // Sniper levels are one-shot — deactivate after trigger
    pos.sniper_levels[level_index as usize].is_active = false;

    ctx.accounts.vault_state.total_volume = ctx
        .accounts
        .vault_state
        .total_volume
        .checked_add(amount_per_buy)
        .ok_or(SpxError::Overflow)?;

    emit!(SniperExecuted {
        owner: pos.owner,
        recipient: pos.recipient,
        level_index,
        level_price_usd,
        oracle_price,
        amount_spent: amount_per_buy,
        spx_received,
    });

    Ok(())
}

#[event]
pub struct SniperExecuted {
    pub owner: Pubkey,
    pub recipient: Pubkey,
    pub level_index: u8,
    pub level_price_usd: u64,
    pub oracle_price: u64,
    pub amount_spent: u64,
    pub spx_received: u64,
}

#[derive(Accounts)]
pub struct ExecuteSniper<'info> {
    pub crank: Signer<'info>,

    #[account(
        mut,
        seeds = [b"vault_state"],
        bump = vault_state.bump
    )]
    pub vault_state: Account<'info, VaultState>,

    #[account(
        mut,
        seeds = [b"burn_vault"],
        bump = burn_vault.bump
    )]
    pub burn_vault: Account<'info, BurnVault>,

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

    #[account(
        mut,
        constraint = builder_token_account.owner == vault_state.builder_wallet,
    )]
    pub builder_token_account: Account<'info, TokenAccount>,

    #[account(
        mut,
        seeds = [b"burn_usdc"],
        bump,
    )]
    pub burn_vault_usdc_account: Account<'info, TokenAccount>,

    #[account(
        mut,
        constraint = recipient_spx_account.owner == position.recipient,
    )]
    pub recipient_spx_account: Account<'info, TokenAccount>,

    /// CHECK: Pyth SPX6900/USD price feed
    pub pyth_price_feed: AccountInfo<'info>,

    pub token_program: Program<'info, Token>,
}
