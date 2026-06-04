use anchor_lang::prelude::*;
use crate::errors::SpxError;

/// Jupiter V6 aggregator program ID — the only program we will CPI into for swaps
const JUPITER_V6_BYTES: [u8; 32] = [
    0x09, 0x5b, 0x99, 0x3d, 0x4e, 0xf4, 0x8e, 0xbf,
    0xa7, 0xc6, 0xb6, 0xd7, 0xc2, 0xa0, 0x27, 0x8f,
    0x44, 0xc3, 0xe6, 0x5c, 0x7c, 0x91, 0x1e, 0x01,
    0x5f, 0x63, 0x32, 0x7e, 0xc1, 0x41, 0x53, 0xc0,
];

// Fee bps expressed per 100_000 to support 0.075% without floating point
const BURN_PER_100K: u64 = 75;
const BPS_DENOM: u64 = 100_000;

fn builder_per_100k(conviction_score: u32) -> u64 {
    match conviction_score {
        0..=499     => 175, // 0.175% → total fee 0.25%
        500..=1499  => 125, // 0.125% → total fee 0.20%
        1500..=2999 => 75,  // 0.075% → total fee 0.15%
        3000..=4999 => 25,  // 0.025% → total fee 0.10%
        _           => 0,   // 0%     → total fee 0.075% (pure burn)
    }
}

/// Returns (builder_fee, burn_fee, swap_amount) — all checked arithmetic.
pub fn calculate_fees(amount: u64, conviction_score: u32) -> Result<(u64, u64, u64)> {
    let burn_fee = amount
        .checked_mul(BURN_PER_100K)
        .ok_or(SpxError::Overflow)?
        .checked_div(BPS_DENOM)
        .ok_or(SpxError::Overflow)?;
    let builder_fee = amount
        .checked_mul(builder_per_100k(conviction_score))
        .ok_or(SpxError::Overflow)?
        .checked_div(BPS_DENOM)
        .ok_or(SpxError::Overflow)?;
    let swap_amount = amount
        .checked_sub(burn_fee)
        .ok_or(SpxError::Overflow)?
        .checked_sub(builder_fee)
        .ok_or(SpxError::Overflow)?;
    Ok((builder_fee, burn_fee, swap_amount))
}

// ── Pyth oracle ───────────────────────────────────────────────────────────────
const MAX_PRICE_AGE_SECS: u64 = 60;
const MAX_CONF_BPS: u64 = 500; // 5% of price

/// Read Pyth V2 aggregate price feed. Returns price normalized to micro-USD (6 decimals).
/// Rejects if stale (>60s) or confidence interval >5% of price.
pub fn get_pyth_price(feed: &AccountInfo, current_ts: u64) -> Result<u64> {
    let data = feed.try_borrow_data()?;
    if data.len() < 240 {
        return Err(SpxError::OracleStale.into());
    }

    // Pyth V2 PriceFeed binary offsets (aggregate slot):
    // offset  20: exponent (i32)
    // offset 208: agg.price (i64)
    // offset 216: agg.conf  (u64)
    // offset 224: agg.publish_time (i64)
    let exponent = i32::from_le_bytes(data[20..24].try_into().unwrap_or([0u8; 4]));
    let raw_price = i64::from_le_bytes(data[208..216].try_into().unwrap_or([0u8; 8]));
    let confidence = u64::from_le_bytes(data[216..224].try_into().unwrap_or([0u8; 8]));
    let publish_time = i64::from_le_bytes(data[224..232].try_into().unwrap_or([0u8; 8])) as u64;

    require!(raw_price > 0, SpxError::OracleStale);
    require!(
        current_ts.saturating_sub(publish_time) <= MAX_PRICE_AGE_SECS,
        SpxError::OracleStale
    );

    let price_u64 = raw_price as u64;
    let conf_ratio = confidence
        .checked_mul(10_000)
        .unwrap_or(u64::MAX)
        .checked_div(price_u64)
        .unwrap_or(u64::MAX);
    require!(conf_ratio <= MAX_CONF_BPS, SpxError::OracleConfidenceTooWide);

    // Normalize to 6-decimal micro-USD
    let normalized = if exponent >= -6 {
        price_u64
            .checked_mul(10u64.pow((exponent + 6).unsigned_abs()))
            .unwrap_or(0)
    } else {
        price_u64
            .checked_div(10u64.pow((-exponent - 6) as u32))
            .unwrap_or(0)
    };

    Ok(normalized)
}

/// Generic Jupiter V6 CPI invocation.
/// remaining_accounts[0] = Jupiter program
/// remaining_accounts[1..] = swap accounts
/// remaining_accounts.last() = account whose data holds the serialized Jupiter ix
/// Empty remaining_accounts = test/dev mode (no-op).
pub fn invoke_jupiter<'info>(
    remaining: &[AccountInfo<'info>],
    signer_seeds: &[&[&[u8]]],
) -> Result<()> {
    use anchor_lang::solana_program::program::invoke_signed;

    if remaining.is_empty() {
        return Ok(());
    }

    let jupiter_program = &remaining[0];

    // Verify we are only ever calling the real Jupiter V6 program
    require!(
        jupiter_program.key.to_bytes() == JUPITER_V6_BYTES,
        SpxError::InvalidJupiterProgram
    );
    let swap_accounts: Vec<anchor_lang::solana_program::instruction::AccountMeta> = remaining[1..]
        .iter()
        .map(|a| {
            if a.is_writable {
                anchor_lang::solana_program::instruction::AccountMeta::new(*a.key, a.is_signer)
            } else {
                anchor_lang::solana_program::instruction::AccountMeta::new_readonly(
                    *a.key,
                    a.is_signer,
                )
            }
        })
        .collect();

    let ix_data = remaining
        .last()
        .map(|a| a.data.borrow().to_vec())
        .unwrap_or_default();

    let ix = anchor_lang::solana_program::instruction::Instruction {
        program_id: *jupiter_program.key,
        accounts: swap_accounts,
        data: ix_data,
    };

    invoke_signed(&ix, &remaining[1..], signer_seeds)?;
    Ok(())
}
