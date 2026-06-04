use anchor_lang::prelude::*;
use crate::state::{Position, SniperLevel};
use crate::errors::SpxError;

pub fn handler(ctx: Context<RemoveSniperLevel>, index: u8) -> Result<()> {
    let pos = &mut ctx.accounts.position;
    require!(pos.is_active, SpxError::PositionInactive);
    require!((index as usize) < (pos.sniper_count as usize), SpxError::InvalidSniperIndex);

    let count = pos.sniper_count as usize;
    // Shift elements after index down by one
    for i in (index as usize)..count.saturating_sub(1) {
        pos.sniper_levels[i] = pos.sniper_levels[i + 1].clone();
    }
    pos.sniper_levels[count - 1] = SniperLevel::default();
    pos.sniper_count -= 1;

    Ok(())
}

#[derive(Accounts)]
pub struct RemoveSniperLevel<'info> {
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
