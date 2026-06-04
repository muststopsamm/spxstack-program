use anchor_lang::prelude::*;
use crate::state::{Position, SniperLevel};
use crate::errors::SpxError;

pub fn handler(ctx: Context<AddSniperLevel>, price_usd: u64, amount: u64) -> Result<()> {
    let pos = &mut ctx.accounts.position;
    require!(pos.is_active, SpxError::PositionInactive);
    require!(pos.sniper_count < Position::MAX_SNIPER_LEVELS, SpxError::MaxSniperLevels);

    let idx = pos.sniper_count as usize;
    pos.sniper_levels[idx] = SniperLevel {
        price_usd,
        amount,
        is_active: true,
    };
    pos.sniper_count = pos.sniper_count.checked_add(1).ok_or(SpxError::Overflow)?;

    Ok(())
}

#[derive(Accounts)]
pub struct AddSniperLevel<'info> {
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
