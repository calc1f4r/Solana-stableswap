use anchor_lang::prelude::*;

use anchor_spl::{
    associated_token::AssociatedToken,
    token::{Burn, Mint, Token, TokenAccount},
    token_interface::{Mint as MintInterface, TokenInterface},
};
use crate::state::{StableswapPool, FactoryConfig};
use crate::errors::{ErrorCode, StableswapPoolError};
use crate::utils::transfer_token_from_stableswap;
use crate::constants::STABLESWAP_POOL;  

#[derive(Accounts)]
pub struct RemoveLiquidity<'info> {
    #[account(mut)]
    pub user: Signer<'info>, // user who is removing liquidity from the pool in both coins 
    pub factory_config: Account<'info, FactoryConfig>,
    #[account(
        mut,
        constraint = stableswap_pool.coins[0] == coin_a_mint.key() @ ErrorCode::InvalidPoolMints,
        constraint = stableswap_pool.coins[1] == coin_b_mint.key() @ ErrorCode::InvalidPoolMints,
        constraint = stableswap_pool.lp_mint == lp_mint.key() @ ErrorCode::InvalidPoolMints,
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

pub fn remove_liquidity_handler(ctx: Context<RemoveLiquidity>, burn_amount:u128, min_amount:&[u128] )-> Result<()> {

    let stableswap_pool=&mut ctx.accounts.stableswap_pool;
    let lp_mint=&ctx.accounts.lp_mint;
    let factory_config=&ctx.accounts.factory_config;
    let coin_a_mint=&ctx.accounts.coin_a_mint;
    let coin_b_mint=&ctx.accounts.coin_b_mint;
   

   let n_coins=stableswap_pool.n_coins;
   let total_supply=lp_mint.supply;
   let mut amounts=[0u128,2];



    for i in 0..n_coins as usize{
        let old_balances=stableswap_pool.balances[i];
        let value=old_balances*burn_amount/total_supply as u128;

        require!(value>=min_amount[i],StableswapPoolError::SlippageToleranceExceeded);


        stableswap_pool.balances[i]=old_balances-value;
        amounts[i]=value;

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
                value,
                from_account,
                to_account,
                mint_account,
                stableswap_pool.to_account_info(),
                token_program,
                mint_decimals,
                &[&[STABLESWAP_POOL.as_ref(), factory_config.key().as_ref(), coin_a_mint.key().as_ref(), coin_b_mint.key().as_ref(), &[stableswap_pool.bump]]],
            )?;
        }
    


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