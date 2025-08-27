use anchor_lang::prelude::*;
use crate::state::{FactoryConfig, FactoryConfigArgs};
use crate::constants::FACTORY_CONFIG;
#[derive(Accounts)]
// @audit-ok
pub struct InitializeFactory<'info> {
    #[account(mut)]
    pub admin: Signer<'info>,
    #[account(
        init, 
        payer = admin, 
        space = 8 + FactoryConfig::INIT_SPACE,
        seeds = [FACTORY_CONFIG],
        bump
    )]
    pub factory_config: Account<'info, FactoryConfig>,
    /// CHECK: This is safe as we're just storing the pubkey
    pub fee_receiver: AccountInfo<'info>,
    pub system_program: Program<'info, System>,
}


pub fn initialize_factory_handler(ctx: Context<InitializeFactory>, args: FactoryConfigArgs) -> Result<()> {
    let factory_config = &mut ctx.accounts.factory_config;
    factory_config.admin = ctx.accounts.admin.key();
    factory_config.admin_fee = args.admin_fee as u128;
    factory_config.max_fee = args.max_fee;
    factory_config.max_a = args.max_a;
    factory_config.max_a_change = args.max_a_change;
    factory_config.min_ramp_time = args.min_ramp_time;
    factory_config.fee_receiver = ctx.accounts.fee_receiver.key();
    factory_config.bump = ctx.bumps.factory_config;

    Ok(())


}