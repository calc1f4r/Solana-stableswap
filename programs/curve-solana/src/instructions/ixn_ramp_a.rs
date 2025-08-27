use anchor_lang::prelude::*;
use crate::state::{StableswapPool, FactoryConfig};
use crate::errors::FactoryConfigError;

#[derive(Accounts)]
pub struct RampA<'info> {
    #[account(mut)]
    pub admin: Signer<'info>,
    #[account(has_one = admin @ FactoryConfigError::InvalidAdmin)]
    pub factory_config: Account<'info, FactoryConfig>,
    #[account(mut)]
    pub stableswap_pool: Account<'info, StableswapPool>,
}

pub fn ramp_a_handler(ctx: Context<RampA>, future_a: u128, future_time: u64) -> Result<()> {
    let stableswap_pool = &mut ctx.accounts.stableswap_pool;
    let factory_config = &ctx.accounts.factory_config;
    let clock = Clock::get()?;
    let current_time = clock.unix_timestamp as u64;
    let max_a_change=factory_config.max_a_change as u128;
    let max_a=factory_config.max_a as u128;
    // Check if enough time has passed since the last ramp
    assert!(
        current_time >= stableswap_pool.initial_a_time + factory_config.min_ramp_time
    );

    // Check if the future time is far enough in the future
    assert!(
        future_time >= current_time + factory_config.min_ramp_time
    );

    let initial_a=stableswap_pool.a()?;    
    let future_a_p=future_a as u128*stableswap_pool.a_precision as u128;

    assert!(future_a > 0 && future_a < max_a);

    if future_a_p < initial_a {
        assert!(future_a_p * max_a_change >= initial_a);
    }
    else{
        assert!(future_a_p <= initial_a * max_a_change);
    }

    // Set the new ramp parameters
    stableswap_pool.initial_a = initial_a;
    stableswap_pool.future_a = future_a_p;
    stableswap_pool.initial_a_time = current_time;
    stableswap_pool.future_a_time = future_time;

    Ok(())
}