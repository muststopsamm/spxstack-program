use anchor_lang::prelude::*;
use anchor_spl::token::{Token, TokenAccount, Mint};
use crate::state::{Position, VaultState, LimitMode};
use crate::errors::SpxError;

pub fn handler(
    ctx: Context<CreatePosition>,
    amount_per_buy: u64,
    interval_seconds: i64,
    slippage_bps: u16,
    limit_order_enabled: bool,
    limit_price_usd: u64,
    limit_expiry: i64,
    limit_mode: LimitMode,
) -> Result<()> {
    require!(
        amount_per_buy >= Position::MIN_AMOUNT && amount_per_buy <= Position::MAX_AMOUNT,
        SpxError::InvalidAmount
    );
    require!(interval_seconds >= Position::MIN_INTERVAL, SpxError::InvalidInterval);
    require!(
        slippage_bps > 0 && slippage_bps <= Position::MAX_SLIPPAGE_BPS,
        SpxError::InvalidSlippage
    );

    let vs = &mut ctx.accounts.vault_state;
    require!(!vs.is_paused, SpxError::ProgramPaused);
    vs.total_positions = vs.total_positions.checked_add(1).ok_or(SpxError::Overflow)?;

    let clock = Clock::get()?;
    let pos = &mut ctx.accounts.position;
    pos.owner = ctx.accounts.owner.key();
    pos.recipient = ctx.accounts.owner.key(); // immutable after creation
    pos.source_mint = ctx.accounts.source_mint.key();
    pos.amount_per_buy = amount_per_buy;
    pos.interval_seconds = interval_seconds;
    pos.next_execution = clock.unix_timestamp;
    pos.total_deposited = 0;
    pos.total_spent = 0;
    pos.total_spx_received = 0;
    pos.buys_executed = 0;
    pos.buys_skipped = 0;
    pos.is_active = true;
    pos.is_paused = false;
    pos.slippage_bps = slippage_bps;
    pos.limit_order_enabled = limit_order_enabled;
    pos.limit_price_usd = limit_price_usd;
    pos.limit_expiry = limit_expiry;
    pos.limit_mode = limit_mode;
    pos.created_at = clock.unix_timestamp;
    pos.last_executed_at = 0;
    pos.streak_weeks = 0;
    pos.longest_streak = 0;
    pos.sniper_count = 0;
    pos.bump = ctx.bumps.position;

    emit!(PositionCreated {
        owner: pos.owner,
        recipient: pos.recipient,
        amount_per_buy,
        interval_seconds,
        created_at: pos.created_at,
    });

    Ok(())
}

#[event]
pub struct PositionCreated {
    pub owner: Pubkey,
    pub recipient: Pubkey,
    pub amount_per_buy: u64,
    pub interval_seconds: i64,
    pub created_at: i64,
}

#[derive(Accounts)]
pub struct CreatePosition<'info> {
    #[account(mut)]
    pub owner: Signer<'info>,

    #[account(
        mut,
        seeds = [b"vault_state"],
        bump = vault_state.bump
    )]
    pub vault_state: Account<'info, VaultState>,

    #[account(
        init_if_needed,
        payer = owner,
        space = Position::LEN,
        seeds = [b"position", owner.key().as_ref()],
        bump
    )]
    pub position: Account<'info, Position>,

    pub source_mint: Account<'info, Mint>,

    #[account(
        init_if_needed,
        payer = owner,
        token::mint = source_mint,
        token::authority = position,
        seeds = [b"vault_token", owner.key().as_ref()],
        bump
    )]
    pub vault_token_account: Account<'info, TokenAccount>,

    pub token_program: Program<'info, Token>,
    pub system_program: Program<'info, System>,
    pub rent: Sysvar<'info, Rent>,
}
