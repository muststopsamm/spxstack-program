use anchor_lang::prelude::*;
use anchor_spl::token::{self, Token, TokenAccount, Transfer};
use crate::state::{Position, VaultState, BurnVault, LimitMode, UserProfile};
use crate::errors::SpxError;
use crate::utils::{calculate_fees, get_pyth_price};

pub fn handler(ctx: Context<ExecuteSwap>) -> Result<()> {
    let clock = Clock::get()?;

    require!(!ctx.accounts.vault_state.is_paused, SpxError::ProgramPaused);

    // ── Validate position ────────────────────────────────────────────────────
    {
        let pos = &ctx.accounts.position;
        require!(pos.is_active, SpxError::PositionInactive);
        require!(!pos.is_paused, SpxError::PositionPaused);
        require!(clock.unix_timestamp >= pos.next_execution, SpxError::TooEarly);
        require!(pos.total_deposited >= pos.amount_per_buy, SpxError::InsufficientFunds);
    }

    // ── Limit order check ────────────────────────────────────────────────────
    {
        let pos = &ctx.accounts.position;
        if pos.limit_order_enabled {
            let limit_expired =
                pos.limit_expiry > 0 && clock.unix_timestamp > pos.limit_expiry;
            if !limit_expired {
                let oracle_price =
                    get_pyth_price(&ctx.accounts.pyth_price_feed, clock.unix_timestamp as u64)?;
                if oracle_price > pos.limit_price_usd {
                    match pos.limit_mode {
                        LimitMode::Skip => {
                            let pos = &mut ctx.accounts.position;
                            pos.next_execution = pos
                                .next_execution
                                .checked_add(pos.interval_seconds)
                                .ok_or(SpxError::Overflow)?;
                            pos.buys_skipped =
                                pos.buys_skipped.checked_add(1).ok_or(SpxError::Overflow)?;
                            emit!(BuySkipped {
                                owner: pos.owner,
                                current_price: oracle_price,
                                limit_price: pos.limit_price_usd,
                            });
                            return Ok(());
                        }
                        LimitMode::Queue => return Ok(()),
                    }
                }
            }
        }
    }

    // ── Fee calculation ──────────────────────────────────────────────────────
    // Conviction = total USDC spent in whole dollars (historical → applies to new buy)
    let conviction_score = (ctx.accounts.position.total_spent / 1_000_000) as u32;
    let amount_per_buy = ctx.accounts.position.amount_per_buy;
    let (builder_fee, burn_fee, swap_amount) = calculate_fees(amount_per_buy, conviction_score)?;
    let owner_key = ctx.accounts.position.owner;
    let pos_bump = ctx.accounts.position.bump;

    let seeds: &[&[u8]] = &[b"position", owner_key.as_ref(), &[pos_bump]];
    let signer = &[seeds];

    // ── Transfer builder fee ─────────────────────────────────────────────────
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

    // ── Transfer burn fee to burn vault ──────────────────────────────────────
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

    // ── Transfer swap amount to crank — Jupiter swap executed off-chain ─────
    if swap_amount > 0 {
        let cpi = CpiContext::new_with_signer(
            ctx.accounts.token_program.to_account_info(),
            Transfer {
                from: ctx.accounts.vault_token_account.to_account_info(),
                to: ctx.accounts.crank_usdc_account.to_account_info(),
                authority: ctx.accounts.position.to_account_info(),
            },
            signer,
        );
        token::transfer(cpi, swap_amount)?;
    }
    let spx_received: u64 = 0; // updated via update_spx_received after off-chain Jupiter swap

    // ── Update position state ────────────────────────────────────────────────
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

    // Streak: consecutive when last buy was within 2× the scheduled interval
    if pos.last_executed_at > 0
        && clock.unix_timestamp - pos.last_executed_at <= pos.interval_seconds * 2
    {
        pos.streak_weeks = pos.streak_weeks.checked_add(1).ok_or(SpxError::Overflow)?;
    } else {
        pos.streak_weeks = 1;
    }
    if pos.streak_weeks > pos.longest_streak {
        pos.longest_streak = pos.streak_weeks;
    }

    pos.last_executed_at = clock.unix_timestamp;
    pos.next_execution = pos
        .next_execution
        .checked_add(pos.interval_seconds)
        .ok_or(SpxError::Overflow)?;

    ctx.accounts.vault_state.total_volume = ctx
        .accounts
        .vault_state
        .total_volume
        .checked_add(amount_per_buy)
        .ok_or(SpxError::Overflow)?;

    // Persist conviction score to user profile so it survives position cancellation
    if let Some(profile) = &mut ctx.accounts.user_profile {
        let pts_earned = (amount_per_buy / 1_000_000) as u32;
        profile.conviction_score = profile.conviction_score
            .saturating_add(pts_earned)
            .min(10_000);
    }

    emit!(SwapExecuted {
        owner: pos.owner,
        recipient: pos.recipient,
        source_amount: amount_per_buy,
        builder_fee,
        burn_fee,
        spx_received,
        conviction_score,
        buys_executed: pos.buys_executed,
    });

    Ok(())
}

// ── Events ────────────────────────────────────────────────────────────────────

#[event]
pub struct SwapExecuted {
    pub owner: Pubkey,
    pub recipient: Pubkey,
    pub source_amount: u64,
    pub builder_fee: u64,
    pub burn_fee: u64,
    pub spx_received: u64,
    pub conviction_score: u32,
    pub buys_executed: u32,
}

#[event]
pub struct BuySkipped {
    pub owner: Pubkey,
    pub current_price: u64,
    pub limit_price: u64,
}

// ── Account context ───────────────────────────────────────────────────────────

#[derive(Accounts)]
pub struct ExecuteSwap<'info> {
    /// Authorized crank (Helius webhook keypair or protocol authority)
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

    /// Builder wallet ATA for USDC
    #[account(
        mut,
        constraint = builder_token_account.owner == vault_state.builder_wallet,
    )]
    pub builder_token_account: Account<'info, TokenAccount>,

    /// Protocol burn vault USDC accumulator
    #[account(
        mut,
        seeds = [b"burn_usdc"],
        bump,
    )]
    pub burn_vault_usdc_account: Account<'info, TokenAccount>,

    /// Crank's USDC ATA — receives swap_amount for off-chain Jupiter execution
    #[account(
        mut,
        constraint = crank_usdc_account.owner == crank.key(),
        constraint = crank_usdc_account.mint == vault_token_account.mint,
    )]
    pub crank_usdc_account: Account<'info, TokenAccount>,

    /// Recipient's SPX ATA — Jupiter swap sends SPX here directly off-chain
    #[account(
        mut,
        constraint = recipient_spx_account.owner == position.recipient,
    )]
    pub recipient_spx_account: Account<'info, TokenAccount>,

    /// CHECK: Pyth SPX6900/USD price feed — validated in utils::get_pyth_price
    pub pyth_price_feed: AccountInfo<'info>,

    /// Optional user profile — if present, conviction_score is incremented permanently
    #[account(
        mut,
        seeds = [b"user_profile", position.owner.as_ref()],
        bump,
    )]
    pub user_profile: Option<Account<'info, UserProfile>>,

    pub token_program: Program<'info, Token>,
}
