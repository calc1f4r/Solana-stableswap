use anchor_lang::prelude::*;
use crate::state::{StableswapPool, FactoryConfig};
use crate::errors::{ErrorCode, FactoryConfigError};

#[derive(Accounts)]
pub struct UpdateStableswapFees<'info> {
    #[account(mut)]
    pub admin: Signer<'info>,
    #[account(has_one = admin @ FactoryConfigError::InvalidAdmin)]
    pub factory_config: Account<'info, FactoryConfig>,

    #[account(mut)]
    pub stableswap_pool: Account<'info, StableswapPool>,

    pub system_program: Program<'info, System>,
}

pub fn update_stableswap_fees_handler(ctx: Context<UpdateStableswapFees>, fee: u128, fee_denominator: u128) -> Result<()> {
    let stableswap_pool = &mut ctx.accounts.stableswap_pool;
    let factory_config = &mut ctx.accounts.factory_config;
    require!(fee <= factory_config.max_fee as u128, ErrorCode::FeeExceedsMaxFee);
    stableswap_pool.fee = fee;
    stableswap_pool.fee_denominator = fee_denominator;
    Ok(())
}