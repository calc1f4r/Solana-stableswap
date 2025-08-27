use anchor_lang::prelude::*;
use anchor_spl::{
    associated_token::AssociatedToken,
    token::{Mint, Token, TokenAccount},
    token_interface::{Mint as MintInterface, TokenInterface},
};
use crate::state::{StableswapPool, FactoryConfig};
use crate::errors::{ErrorCode, StableswapPoolError};
use crate::utils::transfer_token_from_user;
use crate::constants::STABLESWAP_POOL;

#[derive(Accounts)]
pub struct AddLiquidity<'info> {
    #[account(mut)]
    pub user: Signer<'info>, // user who is adding liquidity
    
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
pub fn add_liquidity_handler(ctx: Context<AddLiquidity>, amounts:&[u128], min_mint_amount:u128) -> Result<()> {

    let stableswap_pool = &mut ctx.accounts.stableswap_pool;
    let lp_mint = &ctx.accounts.lp_mint;
    let factory=&ctx.accounts.factory_config;
    let n_coins=stableswap_pool.n_coins;
    let amp=stableswap_pool.a()?;
    let old_balances=stableswap_pool.balances;
    let fee =stableswap_pool.fee;
    let admin_fee=factory.admin_fee;

    let rates=stableswap_pool.rate_multipliers;

    // get the starting invariant 
    let d0= stableswap_pool.get_d_mem(&rates, &old_balances, amp)?;
    //get the total supply of the lp token minted 
    let total_supply=lp_mint.supply;

    // copies the old balances 
    let mut new_balances=old_balances;

    for i in 0..n_coins as usize {
        let amount=amounts[i];
        if amount>0 {
            new_balances[i]+=amount;
            let (from_account, to_account, mint_account, token_program, mint_decimals) = if i == 0 {
                (
                    ctx.accounts.user_coin_a_account.to_account_info(),
                    ctx.accounts.pool_coin_a_account.to_account_info(),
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

            transfer_token_from_user(
                amount,
                from_account,
                mint_account,
                ctx.accounts.user.to_account_info(),
                token_program,
                to_account,
                mint_decimals,
            )?;
        }
        else {
            require!(total_supply>0,StableswapPoolError::InitialDepositRequiresAllCoins);
        }
    }
      

    let d1=stableswap_pool.get_d_mem(&rates, &new_balances, amp)?;
    // require!(d1>d0,StableswapPoolError::InvariantViolated.into());
    let mut fees: [u128; 2] = [0u128; 2]; 
    let fee_denominator=stableswap_pool.fee_denominator;
    let  mint_amount:u128;
    if total_supply>0{
        // fees*ncoins/4*(n_coins-1)
        let base_fee=fee as u128*n_coins as u128 /(4*(n_coins-1) as u128 );
        for i in 0..n_coins as usize{
            let ideal_balance= d1*old_balances[i]/d0;
            let difference: u128;
            let new_balance=new_balances[i];
            if ideal_balance > new_balance{
                difference = ideal_balance - new_balance
            }
            else{
                difference = new_balance - ideal_balance
            }
            fees[i]=base_fee*difference/fee_denominator as u128;

            stableswap_pool.balances[i]=new_balance-(fees[i] * admin_fee/fee_denominator as u128);
            new_balances[i]-=fees[i];
        }   

        let xp=stableswap_pool.xp_mem(&rates, &new_balances)?;
        let d2=stableswap_pool.get_d(&xp, amp)?;

        mint_amount=(total_supply as u128)*(d2-d0)/d0;

    }
    else{
        stableswap_pool.balances=new_balances;
         mint_amount=d1;
    }
    
    
        require!(mint_amount>=min_mint_amount,StableswapPoolError::SlippageToleranceExceeded);
        
        
        // Mint LP tokens to the user (stableswap_pool PDA signs)
        let pool_bump = ctx.accounts.stableswap_pool.bump;
        let coin_a_mint_key = ctx.accounts.coin_a_mint.key();
        let coin_b_mint_key = ctx.accounts.coin_b_mint.key();
        let factory_config_key = ctx.accounts.factory_config.key();
        let seeds: &[&[u8]] = &[
            STABLESWAP_POOL,
            factory_config_key.as_ref(),
            coin_a_mint_key.as_ref(),
            coin_b_mint_key.as_ref(),
            &[pool_bump],
        ];
        let signer_seeds: &[&[&[u8]]] = &[seeds];

        anchor_spl::token::mint_to(
            CpiContext::new_with_signer(
                ctx.accounts.token_program.to_account_info(),
                anchor_spl::token::MintTo {
                    mint: ctx.accounts.lp_mint.to_account_info(),
                    to: ctx.accounts.user_lp_token_account.to_account_info(),
                    authority: ctx.accounts.stableswap_pool.to_account_info(),
                },
                signer_seeds,
            ),
            mint_amount as u64,
        )?;

    

    Ok(())


    }