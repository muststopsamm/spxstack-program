use anchor_lang::prelude::*;

pub mod errors;
pub mod instructions;
pub mod state;
pub mod utils;

use instructions::*;
use state::LimitMode;

declare_id!("9snUrYJDic1nY3ZVRLZQ8j9Qi5ZVq5V27qzxZB1jE9aZ");

#[program]
pub mod spx_stack {
    use super::*;

    /// Initialize protocol — creates VaultState, BurnVault, and their token accounts.
    /// Called once by the deployer.
    pub fn initialize(ctx: Context<Initialize>) -> Result<()> {
        instructions::initialize::handler(ctx)
    }

    /// Create a user profile with unique username (3-32 chars, alphanumeric+underscore).
    /// First 1,500 profiles receive the OG badge.
    pub fn create_profile(
        ctx: Context<CreateProfile>,
        username: String,
        twitter_handle: String,
    ) -> Result<()> {
        instructions::create_profile::handler(ctx, username, twitter_handle)
    }

    /// Open a new DCA position. One per wallet. Min $10 / max $10,000 per buy; min 1hr interval.
    pub fn create_position(
        ctx: Context<CreatePosition>,
        amount_per_buy: u64,
        interval_seconds: i64,
        slippage_bps: u16,
        limit_order_enabled: bool,
        limit_price_usd: u64,
        limit_expiry: i64,
        limit_mode: LimitMode,
    ) -> Result<()> {
        instructions::create_position::handler(
            ctx,
            amount_per_buy,
            interval_seconds,
            slippage_bps,
            limit_order_enabled,
            limit_price_usd,
            limit_expiry,
            limit_mode,
        )
    }

    /// Deposit USDC into the vault token account for a position.
    pub fn deposit(ctx: Context<Deposit>, amount: u64) -> Result<()> {
        instructions::deposit::handler(ctx, amount)
    }

    /// Update amount_per_buy, interval, or slippage on an existing position.
    pub fn edit_position(
        ctx: Context<EditPosition>,
        amount_per_buy: u64,
        interval_seconds: i64,
        slippage_bps: u16,
    ) -> Result<()> {
        instructions::edit_position::handler(ctx, amount_per_buy, interval_seconds, slippage_bps)
    }

    /// Enable or update a limit order on the position.
    pub fn set_limit_order(
        ctx: Context<SetLimitOrder>,
        enabled: bool,
        price_usd: u64,
        expiry: i64,
        mode: LimitMode,
    ) -> Result<()> {
        instructions::set_limit_order::handler(ctx, enabled, price_usd, expiry, mode)
    }

    /// Add a sniper price level (up to 5). Triggered when oracle price ≤ level price.
    pub fn add_sniper_level(
        ctx: Context<AddSniperLevel>,
        price_usd: u64,
        amount: u64,
    ) -> Result<()> {
        instructions::add_sniper_level::handler(ctx, price_usd, amount)
    }

    /// Remove a sniper level by index (shifts remaining levels down).
    pub fn remove_sniper_level(ctx: Context<RemoveSniperLevel>, index: u8) -> Result<()> {
        instructions::remove_sniper_level::handler(ctx, index)
    }

    /// Pause DCA execution without withdrawing funds.
    pub fn pause_position(ctx: Context<PausePosition>) -> Result<()> {
        instructions::pause_position::handler(ctx)
    }

    /// Resume a paused position.
    pub fn resume_position(ctx: Context<ResumePosition>) -> Result<()> {
        instructions::resume_position::handler(ctx)
    }

    /// Cancel position and return all remaining USDC to the owner.
    pub fn cancel_position(ctx: Context<CancelPosition>) -> Result<()> {
        instructions::cancel_position::handler(ctx)
    }

    /// Execute a scheduled DCA swap. Called by the authorized crank.
    /// Fees split between builder_wallet and burn_vault based on conviction tier.
    /// SPX lands directly in position.recipient — never stored in vault.
    pub fn execute_swap(ctx: Context<ExecuteSwap>) -> Result<()> {
        instructions::execute_swap::handler(ctx)
    }

    /// Execute a sniper buy when oracle price hits a configured price target.
    pub fn execute_sniper(ctx: Context<ExecuteSniper>, level_index: u8) -> Result<()> {
        instructions::execute_sniper::handler(ctx, level_index)
    }

    /// Permissionless monthly burn: swap all pending USDC for SPX and burn it.
    /// Available to anyone after the 30-day interval. Permanently reduces SPX supply.
    pub fn execute_monthly_burn(ctx: Context<ExecuteMonthlyBurn>) -> Result<()> {
        instructions::execute_monthly_burn::handler(ctx)
    }

    /// Emergency withdraw — ALWAYS available to the position owner.
    /// Cannot be blocked by pause, program state, or authority. Returns all USDC.
    pub fn emergency_withdraw(ctx: Context<EmergencyWithdraw>) -> Result<()> {
        instructions::emergency_withdraw::handler(ctx)
    }

    /// Tip a creator with SPX. 98% to creator, 1% to builder, 1% burned.
    pub fn tip_creator(ctx: Context<TipCreator>, amount: u64) -> Result<()> {
        instructions::tip_creator::handler(ctx, amount)
    }

    /// Record SPX received after off-chain Jupiter swap. Called by crank.
    pub fn update_spx_received(ctx: Context<UpdateSpxReceived>, spx_amount: u64) -> Result<()> {
        instructions::update_spx_received::handler(ctx, spx_amount)
    }

    /// Return USDC to user's vault when Jupiter swap fails. Called by crank.
    /// Restores total_deposited so emergency_withdraw can reclaim the funds.
    pub fn refund_swap(ctx: Context<RefundSwap>, amount: u64) -> Result<()> {
        instructions::refund_swap::handler(ctx, amount)
    }
}
