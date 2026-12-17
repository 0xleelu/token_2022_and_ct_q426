use anchor_lang::prelude::*;
use anchor_spl::{
    token_2022::{mint_to, MintTo, Token2022},
    token_2022_extensions::{transfer_checked_with_fee, TransferCheckedWithFee},
};
use spl_token_2022_interface::{
    extension::{transfer_fee::TransferFeeConfig, BaseStateWithExtensions},
    state::AccountState,
};

use crate::{
    error::StablecoinError,
    instructions::{unpack_account_slice, unpack_mint_slice},
    state::{StablecoinConfig, STABLECOIN_CONFIG_SEED},
};

#[derive(Accounts)]
pub struct MintTokens<'info> {
    pub issuer: Signer<'info>,

    #[account(
        seeds = [STABLECOIN_CONFIG_SEED, mint.key().as_ref()],
        bump = config.bump,
        has_one = mint,
        has_one = issuer @ StablecoinError::UnauthorizedRole,
    )]
    pub config: Account<'info, StablecoinConfig>,

    /// CHECK: verified via StateWithExtensions.
    #[account(mut)]
    pub mint: UncheckedAccount<'info>,

    /// CHECK: verified via StateWithExtensions.
    #[account(mut)]
    pub destination: UncheckedAccount<'info>,

    pub token_program: Program<'info, Token2022>,
}

#[derive(Accounts)]
pub struct TransferWithFee<'info> {
    pub authority: Signer<'info>,

    /// CHECK: verified via StateWithExtensions.
    #[account(mut)]
    pub source: UncheckedAccount<'info>,

    /// CHECK: verified via StateWithExtensions.
    pub mint: UncheckedAccount<'info>,

    /// CHECK: verified via StateWithExtensions.
    #[account(mut)]
    pub destination: UncheckedAccount<'info>,

    pub token_program: Program<'info, Token2022>,
}

pub fn handle_mint_to(ctx: Context<MintTokens>, amount: u64) -> Result<()> {
    let mint_key = ctx.accounts.mint.key();
    {
        let mint_data = ctx.accounts.mint.try_borrow_data()?;
        let _ = unpack_mint_slice(ctx.accounts.mint.owner, &mint_data)?;
        let dst_data = ctx.accounts.destination.try_borrow_data()?;
        let dst = unpack_account_slice(ctx.accounts.destination.owner, &dst_data, &mint_key)?;
        require!(dst.base.state != AccountState::Frozen, StablecoinError::AccountFrozen);
    }

    let signer_seeds: &[&[&[u8]]] = &[&[
        STABLECOIN_CONFIG_SEED,
        mint_key.as_ref(),
        &[ctx.accounts.config.bump],
    ]];
    mint_to(
        CpiContext::new_with_signer(
            ctx.accounts.token_program.key(),
            MintTo {
                mint: ctx.accounts.mint.to_account_info(),
                to: ctx.accounts.destination.to_account_info(),
                authority: ctx.accounts.config.to_account_info(),
            },
            signer_seeds,
        ),
        amount,
    )
}

pub fn handle_transfer_with_fee(ctx: Context<TransferWithFee>, amount: u64) -> Result<()> {
    let mint_key = ctx.accounts.mint.key();
    let current_epoch = Clock::get()?.epoch;

    let (decimals, fee) = {
        let mint_data = ctx.accounts.mint.try_borrow_data()?;
        let mint_state = unpack_mint_slice(ctx.accounts.mint.owner, &mint_data)?;

        let src_data = ctx.accounts.source.try_borrow_data()?;
        let src = unpack_account_slice(ctx.accounts.source.owner, &src_data, &mint_key)?;
        require!(src.base.state != AccountState::Frozen, StablecoinError::AccountFrozen);

        let dst_data = ctx.accounts.destination.try_borrow_data()?;
        let dst = unpack_account_slice(ctx.accounts.destination.owner, &dst_data, &mint_key)?;
        require!(dst.base.state != AccountState::Frozen, StablecoinError::AccountFrozen);

        let fee_config = mint_state
            .get_extension::<TransferFeeConfig>()
            .map_err(|_| error!(StablecoinError::MissingExtension))?;
        let expected_fee = fee_config
            .calculate_epoch_fee(current_epoch, amount)
            .ok_or(StablecoinError::ArithmeticOverflow)?;
        (mint_state.base.decimals, expected_fee)
    };

    transfer_checked_with_fee(
        CpiContext::new(
            ctx.accounts.token_program.key(),
            TransferCheckedWithFee {
                token_program_id: ctx.accounts.token_program.to_account_info(),
                source: ctx.accounts.source.to_account_info(),
                mint: ctx.accounts.mint.to_account_info(),
                destination: ctx.accounts.destination.to_account_info(),
                authority: ctx.accounts.authority.to_account_info(),
            },
        ),
        amount,
        decimals,
        fee,
    )
}