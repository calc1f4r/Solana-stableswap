use anchor_lang::prelude::*;
use crate::state::FactoryConfig;

#[derive(Accounts)]
pub struct UpdateFeeReceiver<'info> {
    #[account(mut)]
    pub admin: Signer<'info>,
    #[account(mut, has_one = admin)]
    pub factory_config: Account<'info, FactoryConfig>,
    /// CHECK: This is safe as we're just storing the pubkey
    pub fee_receiver: AccountInfo<'info>,
}

pub fn update_fee_receiver_handler(ctx: Context<UpdateFeeReceiver>) -> Result<()> { 
    let factory_config = &mut ctx.accounts.factory_config;
    factory_config.fee_receiver = ctx.accounts.fee_receiver.key();
    Ok(())
}