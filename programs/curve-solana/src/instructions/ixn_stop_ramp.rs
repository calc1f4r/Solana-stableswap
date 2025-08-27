use anchor_lang::prelude::*;
use crate::state::{StableswapPool, FactoryConfig};
use crate::errors::FactoryConfigError;

#[derive(Accounts)]
pub struct StopRamp<'info> {
    #[account(mut)]
    pub admin: Signer<'info>,
    #[account(has_one = admin @ FactoryConfigError::InvalidAdmin)]
    pub factory_config: Account<'info, FactoryConfig>,
    #[account(mut)]
    pub stableswap_pool: Account<'info, StableswapPool>,
}

pub fn stop_ramp_handler(ctx: Context<StopRamp>) -> Result<()> {
    let stableswap_pool = &mut ctx.accounts.stableswap_pool;

    let clock=Clock::get()?;
    let current_time=clock.unix_timestamp as u64;

    let current_a=stableswap_pool.a()?;

    stableswap_pool.initial_a=current_a;
    stableswap_pool.future_a=current_a;
    stableswap_pool.initial_a_time=current_time;
    stableswap_pool.future_a_time=current_time;

    Ok(())
}