use anchor_lang::prelude::*;
use crate::state::Position;

pub fn handler(ctx: Context<UpdateSpxReceived>, spx_amount: u64) -> Result<()> {
    let pos = &mut ctx.accounts.position;
    pos.total_spx_received = pos
        .total_spx_received
        .checked_add(spx_amount)
        .ok_or(crate::errors::SpxError::Overflow)?;
    Ok(())
}

#[derive(Accounts)]
pub struct UpdateSpxReceived<'info> {
    pub crank: Signer<'info>,

    #[account(
        mut,
        seeds = [b"position", position.owner.as_ref()],
        bump = position.bump,
    )]
    pub position: Account<'info, Position>,
}
