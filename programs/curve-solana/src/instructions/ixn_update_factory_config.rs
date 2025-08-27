use anchor_lang::prelude::*;
use crate::state::{FactoryConfig, FactoryConfigArgs};

#[derive(Accounts)]
pub struct UpdateFactoryConfig<'info> {
    #[account(mut)]
    pub admin: Signer<'info>,
    #[account(mut, has_one = admin)]
    pub factory_config: Account<'info, FactoryConfig>,
}

pub fn update_factory_config_handler(ctx: Context<UpdateFactoryConfig>, args: FactoryConfigArgs) -> Result<()> {
    let factory_config = &mut ctx.accounts.factory_config;
    factory_config.admin_fee = args.admin_fee as u128;
    factory_config.max_fee = args.max_fee;
    factory_config.max_a = args.max_a;
    factory_config.max_a_change = args.max_a_change;
    factory_config.min_ramp_time = args.min_ramp_time;
    Ok(())
}