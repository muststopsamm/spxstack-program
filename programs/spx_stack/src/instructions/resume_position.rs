use anchor_lang::prelude::*;
use crate::state::Position;
use crate::errors::SpxError;

pub fn handler(ctx: Context<ResumePosition>) -> Result<()> {
    let pos = &mut ctx.accounts.position;
    require!(pos.is_active, SpxError::PositionInactive);
    pos.is_paused = false;
    Ok(())
}

#[derive(Accounts)]
pub struct ResumePosition<'info> {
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
