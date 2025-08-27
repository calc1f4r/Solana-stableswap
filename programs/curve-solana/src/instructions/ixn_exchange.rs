use anchor_lang::prelude::*;
use anchor_spl::{
    associated_token::AssociatedToken,
    token::{Mint, Token, TokenAccount},
    token_interface::{Mint as MintInterface, TokenInterface},
};
use crate::state::{StableswapPool, FactoryConfig};
use crate::errors::{ErrorCode, StableswapPoolError};
use crate::utils::{transfer_token_from_user, transfer_token_from_stableswap};
use crate::constants::STABLESWAP_POOL;
#[derive(Accounts)]
pub struct Exchange<'info> {
    #[account(mut)]
    pub user: Signer<'info>, // user who is exchanging
    #[account(mut)]
    pub factory_config: Account<'info, FactoryConfig>,
    #[account(
        mut,
        constraint = stableswap_pool.coins[0] == coin_a_mint.key() @ ErrorCode::InvalidPoolMints,
        constraint = stableswap_pool.coins[1] == coin_b_mint.key() @ ErrorCode::InvalidPoolMints,
        constraint = stableswap_pool.lp_mint == lp_mint.key() @ StableswapPoolError::InvalidLPMint,
    )]
    pub stableswap_pool: Account<'info, StableswapPool>,
    /// Token mint for coin A
    pub coin_a_mint: InterfaceAccount<'info, MintInterface>,
    /// Token mint for coin B
    pub coin_b_mint: InterfaceAccount<'info, MintInterface>,

    #[account(
        mut,
        associated_token::mint = coin_a_mint,
        associated_token::authority = user
    )]
    pub user_coin_a_account: Account<'info, TokenAccount>,

    #[account(
        mut,
        associated_token::mint = coin_b_mint,
        associated_token::authority = user
    )]
    pub user_coin_b_account: Account<'info, TokenAccount>,
    /// Pool token account for coin A (owned by stableswap_pool)
    #[account(
        mut,
        associated_token::mint = coin_a_mint,
        associated_token::authority = stableswap_pool
    )]
    pub pool_coin_a_account: Account<'info, TokenAccount>,
    /// Pool token account for coin B (owned by stableswap_pool)
    #[account(
        mut,
        associated_token::mint = coin_b_mint,
        associated_token::authority = stableswap_pool
    )]
    pub pool_coin_b_account: Account<'info, TokenAccount>,
    /// LP mint of the pool
    #[account(mut)]
    pub lp_mint: Account<'info, Mint>,
    /// User's LP token account
    #[account(
        init_if_needed,
        payer = user,
        associated_token::mint = lp_mint,
        associated_token::authority = user
    )]
    pub user_lp_token_account: Account<'info, TokenAccount>,
    pub token_program: Program<'info, Token>, // lp mint uses this 
    pub mint_a_program: Interface<'info, TokenInterface>,
    pub mint_b_program: Interface<'info, TokenInterface>,
    pub system_program: Program<'info, System>,
    pub associated_token_program: Program<'info, AssociatedToken>,
}
pub fn exchange_handler(ctx: Context<Exchange>, i:u8, j:u8, amount:u128, min_amount:u128) -> Result<()> {
    // i is the index for the coin being sold 
    // j is the index for the coin being bought
    let stableswap_pool = &mut ctx.accounts.stableswap_pool;
    let fee=stableswap_pool.fee;
    let fee_denominator=stableswap_pool.fee_denominator;
    let factory_config = &ctx.accounts.factory_config;
    let bump = stableswap_pool.bump;

    let rates=stableswap_pool.rate_multipliers;
    let old_balances=stableswap_pool.balances;
    let mut xp=stableswap_pool.xp_mem(&rates,&old_balances)?;

    let x = xp[i as usize] + amount * rates[i as usize]/stableswap_pool.precision as u128;

    let amp = stableswap_pool.a()?;
    let d = stableswap_pool.get_d(&xp, amp)?;
    let y=stableswap_pool.get_y(i as u128, j as u128, x, &xp, amp, d)?;

    let dy=xp[j as usize] - y-1;
    
    let dy_fee=dy*fee as u128/fee_denominator as u128;

    let dy=(dy-dy_fee)*stableswap_pool.precision as u128/stableswap_pool.rate_multipliers[j as usize];

    require!(dy>=min_amount, StableswapPoolError::SlippageToleranceExceeded);

    xp[i as usize]=x;
    xp[j as usize]=y;

    let dy_admin_fee=dy_fee*factory_config.admin_fee/fee_denominator as u128;

    let dy_admin_fee=dy_admin_fee*stableswap_pool.precision as u128/rates[j as usize];

    stableswap_pool.balances[i as usize]= old_balances[i as usize] + amount;
    stableswap_pool.balances[j as usize]= old_balances[j as usize] - dy - dy_admin_fee;

    // transfering the tokens 

    // Step 1 transfer the coin from the user to the pool 

    let (mint_in, mint_out) = if i == 0 {
        (
            ctx.accounts.coin_a_mint.to_account_info(),
            ctx.accounts.coin_b_mint.to_account_info(),
        )
    } else {
        (
            ctx.accounts.coin_b_mint.to_account_info(),
            ctx.accounts.coin_a_mint.to_account_info(),
        )
    };

    let (user_in_account, user_out_account, pool_in_account, pool_out_account, in_decimals, out_decimals, token_program_in, token_program_out) = if i == 0 {
        (
            ctx.accounts.user_coin_a_account.to_account_info(),
            ctx.accounts.user_coin_b_account.to_account_info(),
            ctx.accounts.pool_coin_a_account.to_account_info(),
            ctx.accounts.pool_coin_b_account.to_account_info(),
            ctx.accounts.coin_a_mint.decimals,
            ctx.accounts.coin_b_mint.decimals,
            ctx.accounts.mint_a_program.to_account_info(),
            ctx.accounts.mint_b_program.to_account_info(),
        )
    } else {
        (
            ctx.accounts.user_coin_b_account.to_account_info(),
            ctx.accounts.user_coin_a_account.to_account_info(),
            ctx.accounts.pool_coin_b_account.to_account_info(),
            ctx.accounts.pool_coin_a_account.to_account_info(),
            ctx.accounts.coin_b_mint.decimals,
            ctx.accounts.coin_a_mint.decimals,
            ctx.accounts.mint_b_program.to_account_info(),
            ctx.accounts.mint_a_program.to_account_info(),
        )
    };

    transfer_token_from_user(amount, user_in_account, mint_in, ctx.accounts.user.to_account_info(), token_program_in, pool_in_account, in_decimals)?;
    transfer_token_from_stableswap(
        dy,
        pool_out_account,
        user_out_account,
        mint_out,
        ctx.accounts.stableswap_pool.to_account_info(),
        token_program_out,
        out_decimals,
        &[&[STABLESWAP_POOL.as_ref(), ctx.accounts.factory_config.key().as_ref(), ctx.accounts.coin_a_mint.key().as_ref(), ctx.accounts.coin_b_mint.key().as_ref(), &[bump]]],
    )?;

    Ok(())
}
