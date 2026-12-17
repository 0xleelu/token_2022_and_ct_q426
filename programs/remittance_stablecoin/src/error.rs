use anchor_lang::prelude::*;

#[error_code]
pub enum StablecoinError {
    #[msg("account is not owned by the token-2022 program")]
    InvalidTokenAccountOwner,
    #[msg("mint is not owned by the token-2022 program")]
    InvalidMintOwner,
    #[msg("token account must be frozen before kyc thaw")]
    AccountNotFrozen,
    #[msg("token account is frozen and cannot execute this action")]
    AccountFrozen,
    #[msg("required token-2022 extension is missing")]
    MissingExtension,
    #[msg("signer is not authorized for this role")]
    UnauthorizedRole,
    #[msg("arithmetic overflow")]
    ArithmeticOverflow,
    #[msg("invalid mint or token account state")]
    InvalidState,
    #[msg("token account does not belong to the expected mint")]
    MintMismatch,
    #[msg("confidential transfers are not enabled on this mint")]
    ConfidentialNotEnabled,
    #[msg("permanent delegate is not enabled on this mint")]
    PermanentDelegateNotEnabled,
}