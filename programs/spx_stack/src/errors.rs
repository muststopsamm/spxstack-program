use anchor_lang::prelude::*;

#[error_code]
pub enum SpxError {
    #[msg("Position is not active")]
    PositionInactive,

    #[msg("Position is paused — resume before executing")]
    PositionPaused,

    #[msg("Too early to execute — next execution time not reached")]
    TooEarly,

    #[msg("Insufficient deposited balance for this buy")]
    InsufficientFunds,

    #[msg("Interval must be at least 1 hour (3600 seconds)")]
    InvalidInterval,

    #[msg("Amount per buy must be between $10 and $10,000 USDC")]
    InvalidAmount,

    #[msg("Slippage bps must be between 1 and 500 (max 5%)")]
    InvalidSlippage,

    #[msg("Arithmetic overflow")]
    Overflow,

    #[msg("Oracle price is stale or unavailable")]
    OracleStale,

    #[msg("Pyth price confidence too wide — price unreliable")]
    OracleConfidenceTooWide,

    #[msg("Unauthorized — signer is not the account owner")]
    Unauthorized,

    #[msg("Jupiter swap returned zero output")]
    SwapOutputZero,

    #[msg("Username must be at least 3 characters")]
    UsernameTooShort,

    #[msg("Username too long — maximum 32 characters")]
    UsernameTooLong,

    #[msg("Username contains invalid characters — alphanumeric and underscore only")]
    UsernameInvalidChars,

    #[msg("Username is reserved or blocklisted")]
    UsernameBlocklisted,

    #[msg("Username already taken")]
    UsernameTaken,

    #[msg("Maximum 5 sniper levels allowed")]
    MaxSniperLevels,

    #[msg("Invalid sniper level index")]
    InvalidSniperIndex,

    #[msg("Sniper price target not reached")]
    SniperPriceNotReached,

    #[msg("Program is globally paused by authority")]
    ProgramPaused,

    #[msg("Monthly burn not ready — 30-day interval not yet reached")]
    BurnNotReady,

    #[msg("No USDC pending for burn")]
    NoPendingBurn,

    #[msg("SPX still locked — unlock date not reached")]
    StillLocked,

    #[msg("Diamond vault is not locked")]
    NotLocked,

    #[msg("Already locked — close existing lock first")]
    AlreadyLocked,

    #[msg("Unlock date must be in the future")]
    InvalidUnlockDate,

    #[msg("Twitter handle too long — maximum 15 characters")]
    TwitterHandleTooLong,

    #[msg("Unlock date already passed — use unlock_spx instead")]
    UnlockDatePassed,

    #[msg("Invalid Jupiter program — only Jupiter V6 is accepted")]
    InvalidJupiterProgram,

    #[msg("Cannot tip yourself")]
    CannotTipYourself,
}
