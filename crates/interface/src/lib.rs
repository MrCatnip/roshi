//! Shared Roshi interface types.

pub mod access;
pub mod action;
pub mod error;
pub mod instructions;
pub mod math;
pub mod oracle;
pub mod state;

solana_pubkey::declare_id!("RoshianbALLAs1RzbvHSHpLRaA8ayaKERQCbfmLb9UP");

pub const SHARE_MINT_SEED: &[u8] = b"share_mint";

/// Address seeds (no bump) — the single source of truth for the share-mint PDA
/// layout, shared by [`find_share_mint_address`] and [`share_mint_signer_seeds`].
fn share_mint_seeds(vault: &solana_pubkey::Pubkey) -> [&[u8]; 2] {
    [SHARE_MINT_SEED, vault.as_ref()]
}

pub fn find_share_mint_address(vault: &solana_pubkey::Pubkey) -> (solana_pubkey::Pubkey, u8) {
    solana_pubkey::Pubkey::find_program_address(&share_mint_seeds(vault), &ID)
}

/// Signer seeds (with bump) for `invoke_signed` when creating the share-mint
/// PDA. `bump` must outlive the returned slice array.
pub fn share_mint_signer_seeds<'a>(
    vault: &'a solana_pubkey::Pubkey,
    bump: &'a [u8; 1],
) -> [&'a [u8]; 3] {
    let [s0, s1] = share_mint_seeds(vault);
    [s0, s1, bump]
}
