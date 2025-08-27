use anchor_lang::prelude::*;

use anchor_spl::{
    associated_token::AssociatedToken,
    token::{ Mint, Token, TokenAccount},
    token_interface::{Mint as MintInterface, TokenInterface},
};
use crate::state::{FactoryConfig, StableswapPool};
use crate::errors::{ErrorCode, StableswapPoolError};
use crate::utils::transfer_token_from_stableswap;

#[derive(Accounts)]
pub struct AdminWithdrawFees<'info> {
    #[account(mut)]
    pub fee_receiver: Signer<'info>, // user who is exchanging
    #[account(mut, constraint = fee_receiver.key() == factory_config.fee_receiver @ ErrorCode::InvalidFeeReceiver)]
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
        associated_token::authority = fee_receiver
    )]
    pub user_coin_a_account: Account<'info, TokenAccount>,

    #[account(
        mut,
        associated_token::mint = coin_b_mint,
        associated_token::authority = fee_receiver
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
        payer = fee_receiver,
        associated_token::mint = lp_mint,
        associated_token::authority = fee_receiver
    )]
    pub user_lp_token_account: Account<'info, TokenAccount>,
    pub token_program: Program<'info, Token>, // lp mint uses this 
    pub mint_a_program: Interface<'info, TokenInterface>,
    pub mint_b_program: Interface<'info, TokenInterface>,
    pub system_program: Program<'info, System>,
    pub associated_token_program: Program<'info, AssociatedToken>,
}

pub fn admin_withdraw_fees_handler(ctx: Context<AdminWithdrawFees>) -> Result<()> {
    let pool=&mut ctx.accounts.stableswap_pool;
    let n_coins=pool.n_coins;
    let coin_a_mint=&ctx.accounts.coin_a_mint;
    let coin_b_mint=&ctx.accounts.coin_b_mint;
    let pool_coin_a_account=&ctx.accounts.pool_coin_a_account;
    let pool_coin_b_account=&ctx.accounts.pool_coin_b_account;
    let factory_config=&ctx.accounts.factory_config;

    for i in 0..n_coins as usize{
        let (from_account, to_account, mint_account, token_program, mint_decimals, fee) = if i == 0 {
                let fee=pool_coin_a_account.amount-pool.balances[i] as u64;
                (
                    ctx.accounts.pool_coin_a_account.to_account_info(),
                    ctx.accounts.user_coin_a_account.to_account_info(),
                    ctx.accounts.coin_a_mint.to_account_info(),
                    ctx.accounts.mint_a_program.to_account_info(),
                    ctx.accounts.coin_a_mint.decimals,
                    fee,
                )
                
            } else {
                let fee=pool_coin_b_account.amount-pool.balances[i] as u64;
                (
                    ctx.accounts.pool_coin_b_account.to_account_info(),
                    ctx.accounts.user_coin_b_account.to_account_info(),
                    ctx.accounts.coin_b_mint.to_account_info(),
                    ctx.accounts.mint_b_program.to_account_info(),
                    ctx.accounts.coin_b_mint.decimals,
                    fee,
                )
            };
            
    
            transfer_token_from_stableswap(
                fee as u128,
                from_account,
                to_account,
                mint_account,
                pool.to_account_info(),
                token_program,
                mint_decimals,
                &[&[b"stableswap_pool".as_ref(), factory_config.key().as_ref(), coin_a_mint.key().as_ref(), coin_b_mint.key().as_ref(), &[pool.bump]]],
            )?;
        }
    

    Ok(())
}