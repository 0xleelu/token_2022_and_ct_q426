use anchor_lang::prelude::*;

pub mod error;
pub mod instructions;
pub mod state;

use instructions::*;

declare_id!("JrHqYrAkCGgaRK8mKxgXmHdC3e3kNkWAxNXKUDHG9gj");

#[program]
pub mod remittance_stablecoin {
    use super::*;

    pub fn create_mint_v1(ctx: Context<CreateMint>, params: CreateMintParams) -> Result<()> {
        instructions::create_mint::handle_create_mint_v1(ctx, params)
    }

    pub fn create_mint_v2(
        ctx: Context<CreateMint>,
        params: CreateMintParams,
        confidential: ConfidentialInitParams,
    ) -> Result<()> {
        instructions::create_mint::handle_create_mint_v2(ctx, params, confidential)
    }

    pub fn mint_to(ctx: Context<MintTokens>, amount: u64) -> Result<()> {
        instructions::mint_and_transfer::handle_mint_to(ctx, amount)
    }

    pub fn transfer_with_fee(ctx: Context<TransferWithFee>, amount: u64) -> Result<()> {
        instructions::mint_and_transfer::handle_transfer_with_fee(ctx, amount)
    }

    pub fn seize_public_funds(ctx: Context<SeizePublicFunds>, amount: u64) -> Result<()> {
        instructions::mint_and_transfer::handle_seize_public_funds(ctx, amount)
    }

    pub fn approve_confidential_account(ctx: Context<ApproveConfidentialAccount>) -> Result<()> {
        instructions::confidential::handle_approve_confidential_account(ctx)
    }

    pub fn thaw_kyc_account(ctx: Context<ThawKycAccount>) -> Result<()> {
        instructions::kyc::handle_thaw_kyc_account(ctx)
    }

    pub fn update_default_state(
        ctx: Context<UpdateDefaultState>,
        new_state: MintAccountState,
    ) -> Result<()> {
        instructions::kyc::handle_update_default_state(ctx, new_state)
    }
}
