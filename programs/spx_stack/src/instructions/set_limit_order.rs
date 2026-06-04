use anchor_lang::prelude::*;
use crate::state::{Position, LimitMode};
use crate::errors::SpxError;

pub fn handler(
    ctx: Context<SetLimitOrder>,
    enabled: bool,
    price_usd: u64,
    expiry: i64,
    mode: LimitMode,
) -> Result<()> {
    let pos = &mut ctx.accounts.position;
    require!(pos.is_active, SpxError::PositionInactive);

    pos.limit_order_enabled = enabled;
    pos.limit_price_usd = price_usd;
    pos.limit_expiry = expiry;
    pos.limit_mode = mode;

    Ok(())
}

#[derive(Accounts)]
pub struct SetLimitOrder<'info> {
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
