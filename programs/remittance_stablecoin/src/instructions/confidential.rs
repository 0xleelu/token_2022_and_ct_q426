use anchor_lang::{prelude::*, solana_program::program::invoke_signed};
use anchor_spl::token_2022::Token2022;
use spl_token_2022_interface::extension::{
    confidential_transfer::{
        instruction as ct_ix, ConfidentialTransferAccount, ConfidentialTransferMint,
    },
    BaseStateWithExtensions,
};

use crate::{
    error::StablecoinError,
    instructions::{unpack_account_slice, unpack_mint_slice},
    state::{StablecoinConfig, STABLECOIN_CONFIG_SEED},
};

#[derive(Accounts)]
pub struct ApproveConfidentialAccount<'info> {
    pub ct_authority: Signer<'info>,

    #[account(
        seeds = [STABLECOIN_CONFIG_SEED, mint.key().as_ref()],
        bump = config.bump,
        has_one = mint,
        has_one = ct_authority @ StablecoinError::UnauthorizedRole,
    )]
    pub config: Account<'info, StablecoinConfig>,

    /// CHECK: verified via StateWithExtensions.
    pub mint: UncheckedAccount<'info>,

    /// CHECK: verified via StateWithExtensions.
    #[account(mut)]
    pub token_account: UncheckedAccount<'info>,

    pub token_program: Program<'info, Token2022>,
}

pub fn handle_approve_confidential_account(ctx: Context<ApproveConfidentialAccount>) -> Result<()> {
    require!(
        ctx.accounts.config.confidential_enabled,
        StablecoinError::ConfidentialNotEnabled
    );

    let mint_key = ctx.accounts.mint.key();
    let config_key = ctx.accounts.config.key();
    {
        let mint_data = ctx.accounts.mint.try_borrow_data()?;
        let mint_state = unpack_mint_slice(ctx.accounts.mint.owner, &mint_data)?;
        let ct_mint = mint_state
            .get_extension::<ConfidentialTransferMint>()
            .map_err(|_| error!(StablecoinError::MissingExtension))?;
        let ct_auth: Option<Pubkey> = ct_mint.authority.into();
        require!(
            ct_auth == Some(config_key),
            StablecoinError::UnauthorizedRole
        );

        let acc_data = ctx.accounts.token_account.try_borrow_data()?;
        let acc_state =
            unpack_account_slice(ctx.accounts.token_account.owner, &acc_data, &mint_key)?;
        let _ct_acc = acc_state
            .get_extension::<ConfidentialTransferAccount>()
            .map_err(|_| error!(StablecoinError::MissingExtension))?;
    }

    let ix = ct_ix::approve_account(
        &ctx.accounts.token_program.key(),
        &ctx.accounts.token_account.key(),
        &mint_key,
        &config_key,
        &[],
    )?;

    let signer_seeds: &[&[&[u8]]] = &[&[
        STABLECOIN_CONFIG_SEED,
        mint_key.as_ref(),
        &[ctx.accounts.config.bump],
    ]];

    invoke_signed(
        &ix,
        &[
            ctx.accounts.token_account.to_account_info(),
            ctx.accounts.mint.to_account_info(),
            ctx.accounts.config.to_account_info(),
        ],
        signer_seeds,
    )
    .map_err(Into::into)
}
