use anchor_lang::prelude::*;
use crate::state::Position;
use crate::errors::SpxError;

pub fn handler(
    ctx: Context<EditPosition>,
    amount_per_buy: u64,
    interval_seconds: i64,
    slippage_bps: u16,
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

    let pos = &mut ctx.accounts.position;
    require!(pos.is_active, SpxError::PositionInactive);

    pos.amount_per_buy = amount_per_buy;
    pos.interval_seconds = interval_seconds;
    pos.slippage_bps = slippage_bps;
    pos.next_execution = Clock::get()?.unix_timestamp;

    Ok(())
}

#[derive(Accounts)]
pub struct EditPosition<'info> {
    #[account(mut)]
    pub owner: Signer<'info>,

    #[account(
        mut,
        seeds = [b"position", owner.key().as_ref()],
        bump = position.bump,
        has_one = owner @ SpxError::Unauthorized,
    )]
    pub position: Account<'info, Position>,
}
