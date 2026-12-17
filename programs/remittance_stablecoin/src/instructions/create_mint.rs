use anchor_lang::{
    prelude::*,
    system_program::{create_account, CreateAccount},
};
use anchor_spl::{
    token_2022::{initialize_mint2, InitializeMint2, Token2022},
    token_2022_extensions::{
        default_account_state_initialize, metadata_pointer_initialize,
        mint_close_authority_initialize, token_metadata_initialize, transfer_fee_initialize,
        DefaultAccountStateInitialize, MetadataPointerInitialize, MintCloseAuthorityInitialize,
        TokenMetadataInitialize, TransferFeeInitialize,
    },
};
use spl_pod::optional_keys::OptionalNonZeroPubkey;
use spl_token_2022_interface::{
    extension::ExtensionType,
    state::{AccountState, Mint as SplMint},
};
use spl_token_metadata_interface::state::TokenMetadata;

use crate::{
    error::StablecoinError,
    state::{StablecoinConfig, STABLECOIN_CONFIG_SEED},
};

#[derive(AnchorSerialize, AnchorDeserialize, Clone, Debug)]
pub struct CreateMintParams {
    pub decimals: u8,
    pub transfer_fee_basis_points: u16,
    pub maximum_fee: u64,
    pub name: String,
    pub symbol: String,
    pub uri: String,
    pub kyc_authority: Pubkey,
}

#[derive(Accounts)]
pub struct CreateMint<'info> {
    #[account(mut)]
    pub issuer: Signer<'info>,

    #[account(mut)]
    pub mint: Signer<'info>,

    #[account(
        init,
        payer = issuer,
        space = 8 + StablecoinConfig::INIT_SPACE,
        seeds = [STABLECOIN_CONFIG_SEED, mint.key().as_ref()],
        bump
    )]
    pub config: Account<'info, StablecoinConfig>,

    pub token_program: Program<'info, Token2022>,
    pub system_program: Program<'info, System>,
}

pub fn handle_create_mint_v1(ctx: Context<CreateMint>, params: CreateMintParams) -> Result<()> {
    let mint_key = ctx.accounts.mint.key();
    let config_key = ctx.accounts.config.key();
    let token_program_key = ctx.accounts.token_program.key();
    let config_bump = ctx.bumps.config;

    let mint_space = ExtensionType::try_calculate_account_len::<SplMint>(&[
        ExtensionType::TransferFeeConfig,
        ExtensionType::MetadataPointer,
        ExtensionType::DefaultAccountState,
        ExtensionType::MintCloseAuthority,
    ])
    .map_err(|_| error!(StablecoinError::ArithmeticOverflow))?;

    let update_authority: OptionalNonZeroPubkey = Some(config_key)
        .try_into()
        .map_err(|_| error!(StablecoinError::InvalidState))?;
    let metadata_len = TokenMetadata {
        update_authority,
        mint: mint_key,
        name: params.name.clone(),
        symbol: params.symbol.clone(),
        uri: params.uri.clone(),
        additional_metadata: vec![],
    }
    .tlv_size_of()
    .map_err(|_| error!(StablecoinError::ArithmeticOverflow))?;
    let lamports = Rent::get()?.minimum_balance(
        mint_space
            .checked_add(metadata_len)
            .ok_or(StablecoinError::ArithmeticOverflow)?,
    );

    create_account(
        CpiContext::new(
            ctx.accounts.system_program.key(),
            CreateAccount {
                from: ctx.accounts.issuer.to_account_info(),
                to: ctx.accounts.mint.to_account_info(),
            },
        ),
        lamports,
        mint_space as u64,
        &token_program_key,
    )?;

    transfer_fee_initialize(
        CpiContext::new(
            token_program_key,
            TransferFeeInitialize {
                token_program_id: ctx.accounts.token_program.to_account_info(),
                mint: ctx.accounts.mint.to_account_info(),
            },
        ),
        Some(&config_key),
        Some(&config_key),
        params.transfer_fee_basis_points,
        params.maximum_fee,
    )?;

    metadata_pointer_initialize(
        CpiContext::new(
            token_program_key,
            MetadataPointerInitialize {
                token_program_id: ctx.accounts.token_program.to_account_info(),
                mint: ctx.accounts.mint.to_account_info(),
            },
        ),
        Some(config_key),
        Some(mint_key),
    )?;

    default_account_state_initialize(
        CpiContext::new(
            token_program_key,
            DefaultAccountStateInitialize {
                token_program_id: ctx.accounts.token_program.to_account_info(),
                mint: ctx.accounts.mint.to_account_info(),
            },
        ),
        &AccountState::Frozen,
    )?;

    mint_close_authority_initialize(
        CpiContext::new(
            token_program_key,
            MintCloseAuthorityInitialize {
                token_program_id: ctx.accounts.token_program.to_account_info(),
                mint: ctx.accounts.mint.to_account_info(),
            },
        ),
        Some(&config_key),
    )?;

    initialize_mint2(
        CpiContext::new(
            token_program_key,
            InitializeMint2 {
                mint: ctx.accounts.mint.to_account_info(),
            },
        ),
        params.decimals,
        &config_key,
        Some(&config_key),
    )?;

    let signer_seeds: &[&[&[u8]]] = &[&[STABLECOIN_CONFIG_SEED, mint_key.as_ref(), &[config_bump]]];
    token_metadata_initialize(
        CpiContext::new_with_signer(
            token_program_key,
            TokenMetadataInitialize {
                program_id: ctx.accounts.token_program.to_account_info(),
                metadata: ctx.accounts.mint.to_account_info(),
                update_authority: ctx.accounts.config.to_account_info(),
                mint_authority: ctx.accounts.config.to_account_info(),
                mint: ctx.accounts.mint.to_account_info(),
            },
            signer_seeds,
        ),
        params.name,
        params.symbol,
        params.uri,
    )?;

    let cfg = &mut ctx.accounts.config;
    cfg.mint = mint_key;
    cfg.issuer = ctx.accounts.issuer.key();
    cfg.kyc_authority = params.kyc_authority;
    cfg.decimals = params.decimals;
    cfg.bump = config_bump;
    Ok(())
}