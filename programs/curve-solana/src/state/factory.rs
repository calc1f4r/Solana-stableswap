use anchor_lang::prelude::*;

#[account]
#[derive(InitSpace)]
pub struct FactoryConfig {
    pub admin: Pubkey,
    pub admin_fee: u128,
    pub fee_receiver: Pubkey,
    pub max_fee: u64,
    pub max_a: u64,
    pub max_a_change: u64,
    pub min_ramp_time: u64,
    pub bump: u8,
}

#[derive(AnchorSerialize, AnchorDeserialize)]
pub struct FactoryConfigArgs{
    pub admin_fee: u64,
    pub max_fee: u64,
    pub max_a: u64,
    pub max_a_change: u64,
    pub min_ramp_time: u64,
}