use anchor_lang::prelude::*;

pub const STABLECOIN_CONFIG_SEED: &[u8] = b"stablecoin_config";

#[account]
#[derive(InitSpace)]
pub struct StablecoinConfig {
    pub mint: Pubkey,
    pub issuer: Pubkey,
    pub kyc_authority: Pubkey,
    pub decimals: u8,
    pub bump: u8,
}