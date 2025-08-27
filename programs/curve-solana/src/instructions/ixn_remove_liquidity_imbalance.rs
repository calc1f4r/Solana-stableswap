use anchor_lang::prelude::*;

use anchor_spl::{
    associated_token::AssociatedToken,
    token::{Burn, Mint, Token, TokenAccount},
    token_interface::{Mint as MintInterface, TokenInterface},
};
use crate::state::{StableswapPool, FactoryConfig};
use crate::errors::{ErrorCode, StableswapPoolError};
use crate::utils::transfer_token_from_stableswap;


#[derive(Accounts)]
pub struct RemoveLiquidityImbalance<'info> {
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

pub fn remove_liquidity_imbalance_handler(ctx: Context<RemoveLiquidityImbalance>, amounts:&[u128], max_burn_amount:u128) -> Result<()> {

    let stableswap_pool=&mut ctx.accounts.stableswap_pool;
    let lp_mint=&ctx.accounts.lp_mint;
    let coin_a_mint=&ctx.accounts.coin_a_mint;
    let coin_b_mint=&ctx.accounts.coin_b_mint;


    let factory_config=&ctx.accounts.factory_config;
    let fee_denominator=stableswap_pool.fee_denominator;
    let admin_fee=factory_config.admin_fee;
    let n_coins=stableswap_pool.n_coins;


    let amp=stableswap_pool.a()?;
    let rates=stableswap_pool.rate_multipliers;
    let old_balances=stableswap_pool.balances;
    let d0=stableswap_pool.get_d_mem(&rates, &old_balances, amp)?;


    let mut new_balances=old_balances;

    for i in 0..n_coins as usize{
        let amount=amounts[i];
        if amount>0 {
            new_balances[i]-=amount;
            let (from_account, to_account, mint_account, token_program, mint_decimals) = if i == 0 {
                (
                    ctx.accounts.pool_coin_a_account.to_account_info(),
                    ctx.accounts.user_coin_a_account.to_account_info(),
                    ctx.accounts.coin_a_mint.to_account_info(),
                    ctx.accounts.mint_a_program.to_account_info(),
                    ctx.accounts.coin_a_mint.decimals,
                )
                
            } else {
                (
                    ctx.accounts.user_coin_b_account.to_account_info(),
                    ctx.accounts.pool_coin_b_account.to_account_info(),
                    ctx.accounts.coin_b_mint.to_account_info(),
                    ctx.accounts.mint_b_program.to_account_info(),
                    ctx.accounts.coin_b_mint.decimals,
                )
            };
            
    
            transfer_token_from_stableswap(
                amount,
                from_account,
                to_account,
                mint_account,
                stableswap_pool.to_account_info(),
                token_program,
                mint_decimals,
                &[&[b"stableswap_pool".as_ref(), factory_config.key().as_ref(), coin_a_mint.key().as_ref(), coin_b_mint.key().as_ref(), &[stableswap_pool.bump]]],
            )?;
        }
    }

    let d1=stableswap_pool.get_d_mem(&rates, &new_balances, amp)?;

    let mut fees=[0u128;2];
    let base_fee=stableswap_pool.fee as u128*n_coins as u128 /(4*(n_coins-1) as u128 );

    for i in 0..n_coins as usize{
        let ideal_balance=d1*old_balances[i]/d0;
        let difference:u128;
        let new_balance=new_balances[i];
        if ideal_balance>new_balance{
            difference=ideal_balance-new_balance;
        }
        else{
            difference=new_balance-ideal_balance;
        }
        fees[i]=base_fee*difference/fee_denominator;
        let admin_fees=fees[i]*admin_fee as u128/fee_denominator;
        stableswap_pool.balances[i]=new_balances[i]-fees[i]-admin_fees;
        new_balances[i]-=fees[i];
    }

    let xp_mem_vec = stableswap_pool.xp_mem(&rates, &new_balances)?;
    new_balances = xp_mem_vec.try_into().unwrap();

    let d2=stableswap_pool.get_d(&new_balances, amp)?;

    let total_supply=lp_mint.supply;
    let burn_amount=(d0-d2)*total_supply as u128/d0+1;

    require!(burn_amount<=max_burn_amount,StableswapPoolError::SlippageToleranceExceeded);

    anchor_spl::token::burn(
        CpiContext::new(
            ctx.accounts.token_program.to_account_info(),
            Burn {
                mint: ctx.accounts.lp_mint.to_account_info(),
                from: ctx.accounts.user_lp_token_account.to_account_info(),
                authority: ctx.accounts.user.to_account_info(),
            },
        ),
        burn_amount as u64,
    )?;

    Ok(())
}