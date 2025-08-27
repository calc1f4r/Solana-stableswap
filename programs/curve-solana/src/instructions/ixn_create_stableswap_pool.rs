use anchor_lang::prelude::*;
use anchor_spl::{
    associated_token::AssociatedToken,
    token::{Token, TokenAccount, Mint},
    token_interface::{TokenInterface, Mint as MintInterface},
};
use crate::utils::{is_supported_quote_mint, sort_mints};
use crate::state::{StableswapPool, FactoryConfig, StableswapPoolArgs};
use crate::errors::{ErrorCode, FactoryConfigError};
use crate::constants::{STABLESWAP_POOL, MAX_COINS};
#[derive(Accounts)]
pub struct CreateStableswapPool<'info> {
    #[account(mut)]
    pub admin: Signer<'info>,
    
    #[account(has_one = admin @ FactoryConfigError::InvalidAdmin)]
    pub factory_config: Account<'info, FactoryConfig>,
    
    #[account(
        init, 
        payer = admin, 
        space = 8 + StableswapPool::INIT_SPACE,
        constraint = coin_a_mint.key() != coin_b_mint.key() @ ErrorCode::SameTokenSwap,
        seeds = [STABLESWAP_POOL, factory_config.key().as_ref(), coin_a_mint.key().as_ref(), coin_b_mint.key().as_ref()],
        bump
    )]
    pub stableswap_pool: Account<'info, StableswapPool>,
    /// LP token mint for the pool
    #[account(
        init,
        payer = admin,
        mint::decimals = 6,
        mint::authority = stableswap_pool,
        seeds = [b"lp_mint", stableswap_pool.key().as_ref()],
        bump
    )]
    pub lp_mint: Account<'info, Mint>,

    /// Token mint for coin A
    #[account(
        constraint = coin_a_mint.freeze_authority.is_none() @ ErrorCode::FreezeAuthorityNotNone,
    )]
    pub coin_a_mint: InterfaceAccount<'info, MintInterface>,
    
    /// Token mint for coin B  
    #[account(
        constraint = coin_b_mint.freeze_authority.is_none() @ ErrorCode::FreezeAuthorityNotNone
    )]
    pub coin_b_mint: InterfaceAccount<'info, MintInterface>,

    /// Pool's token account for coin A
    #[account(
        init_if_needed,
        payer = admin,
        associated_token::mint = coin_a_mint,
        associated_token::authority = stableswap_pool
    )]
    pub pool_coin_a_account: Account<'info, TokenAccount>,

    /// Pool's token account for coin B
    #[account(
        init_if_needed,
        payer = admin,
        associated_token::mint = coin_b_mint,
        associated_token::authority = stableswap_pool
    )]
    pub pool_coin_b_account: Account<'info, TokenAccount>,
    pub system_program: Program<'info, System>,
    pub token_program: Program<'info, Token>,
    pub mint_a_program: Interface<'info, TokenInterface>,
    pub mint_b_program: Interface<'info, TokenInterface>,
    pub associated_token_program: Program<'info, AssociatedToken>,
}

pub fn create_stableswap_pool_handler(
    ctx: Context<CreateStableswapPool>,
    args: StableswapPoolArgs,
) -> Result<()> {
    let stableswap_pool = &mut ctx.accounts.stableswap_pool;
    
    // Initialize pool state
    // whitelising only some token extensions
    validate_mint(&ctx.accounts.coin_a_mint)?;
    validate_mint(&ctx.accounts.coin_b_mint)?;

    stableswap_pool.n_coins = 2;
    stableswap_pool.precision = args.precision;
    stableswap_pool.a_precision = args.a_precision ;

    stableswap_pool.bump = ctx.bumps.stableswap_pool;
    
    // Set coin mints

    let (coin_a_mint, coin_b_mint) = sort_mints(ctx.accounts.coin_a_mint.key(), ctx.accounts.coin_b_mint.key());
    stableswap_pool.coins[0] = coin_a_mint.key();
    stableswap_pool.coins[1] = coin_b_mint.key();
    
    // Set LP mint
    stableswap_pool.lp_mint = ctx.accounts.lp_mint.key();
    
    // Initialize balances to zero
    stableswap_pool.balances = [0u128; MAX_COINS as usize];
    
    
    // Set amplification coefficient

    let a=args.a * args.a_precision as u128;
    stableswap_pool.initial_a = a;
    stableswap_pool.future_a = a;
    
    let clock = Clock::get()?;
    stableswap_pool.initial_a_time = clock.unix_timestamp as u64;
    stableswap_pool.future_a_time = clock.unix_timestamp as u64;
    
    // Initialize rate multipliers (1:1 for stablecoins)
    stableswap_pool.rate_multipliers = args.rate_multipliers;
    

    
    Ok(())
}


fn validate_mint(mint: &InterfaceAccount<MintInterface>) -> Result<()> {
    is_supported_quote_mint(mint)?;
    Ok(())
}
