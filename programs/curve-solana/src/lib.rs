use anchor_lang::prelude::*;
pub mod instructions;
pub mod state;
pub mod errors;
pub mod constants;
pub mod utils;

use instructions::*;
use state::{FactoryConfigArgs, StableswapPoolArgs};

declare_id!("HkPmTgBtDw2D1iYuC8oxph7MS4YFyqxMRV9ndLFcYezt");

#[program]
pub mod curve_solana {
    use super::*;

    pub fn initialize_factory(ctx: Context<InitializeFactory>, args: FactoryConfigArgs) -> Result<()> {
        initialize_factory_handler(ctx, args)
    }

    pub fn update_factory_config(ctx: Context<UpdateFactoryConfig>, args: FactoryConfigArgs) -> Result<()> {
        update_factory_config_handler(ctx, args)
    }

    pub fn update_fee_receiver(ctx: Context<UpdateFeeReceiver>) -> Result<()> {
        update_fee_receiver_handler(ctx)
    }

    pub fn create_stableswap_pool(
        ctx: Context<CreateStableswapPool>,
        args: StableswapPoolArgs,
    ) -> Result<()> {
        create_stableswap_pool_handler(ctx, args)
    }

    pub fn ramp_a(ctx: Context<RampA>, future_a: u128, future_time: u64) -> Result<()> {
        ramp_a_handler(ctx, future_a, future_time)
    }

    pub fn stop_ramp(ctx: Context<StopRamp>) -> Result<()> {
        stop_ramp_handler(ctx)
    }

    pub fn add_liquidity(ctx: Context<AddLiquidity>, amounts: Vec<u128>, min_mint_amount: u128) -> Result<()> {
        add_liquidity_handler(ctx, &amounts, min_mint_amount)
    }

    pub fn remove_liquidity(ctx: Context<RemoveLiquidity>, burn_amount: u128, min_amount: Vec<u128>) -> Result<()> {
        remove_liquidity_handler(ctx, burn_amount, &min_amount)
    }   
    
    pub fn remove_liquidity_imbalance(ctx: Context<RemoveLiquidityImbalance>, amounts: Vec<u128>, max_burn_amount: u128) -> Result<()> {
        remove_liquidity_imbalance_handler(ctx, &amounts, max_burn_amount)
    }
    
    pub fn exchange(ctx: Context<Exchange>, i: u8, j: u8, amount: u128, min_amount: u128) -> Result<()> {
        exchange_handler(ctx, i, j, amount, min_amount)
    }
    
    pub fn admin_withdraw_fees(ctx: Context<AdminWithdrawFees>) -> Result<()> {
        admin_withdraw_fees_handler(ctx)
    }
    
    pub fn update_stableswap_fees(ctx: Context<UpdateStableswapFees>, fee: u128, fee_denominator: u128) -> Result<()> {
        update_stableswap_fees_handler(ctx, fee, fee_denominator)
    }

}



