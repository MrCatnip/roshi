use solana_account_info::AccountInfo;
use solana_program_error::ProgramError;
use solana_pubkey::Pubkey;
use solana_system_interface::program as system_program;

/// PDA signer namespace for vault custody and strategy execution.
///
/// Subaccounts are intentionally not Roshi-owned data accounts. They are PDA
/// authorities that can own token accounts and sign authorized CPIs.
pub struct VaultSubAccount;

impl VaultSubAccount {
    pub const SEED: &'static [u8] = b"sub_account";

    /// Address seeds (no bump) — the single source of truth for the subaccount
    /// PDA layout, shared by [`Self::find_address`] and [`Self::signer_seeds`].
    fn seeds<'a>(vault: &'a Pubkey, index: &'a [u8; 1]) -> [&'a [u8]; 3] {
        [Self::SEED, vault.as_ref(), index]
    }

    pub fn find_address(vault: &Pubkey, index: u8) -> (Pubkey, u8) {
        let index = [index];
        Pubkey::find_program_address(&Self::seeds(vault, &index), &crate::ID)
    }

    /// Signer seeds (with bump) for `invoke_signed`. `index` and `bump` must
    /// outlive the returned slice array.
    pub fn signer_seeds<'a>(
        vault: &'a Pubkey,
        index: &'a [u8; 1],
        bump: &'a [u8; 1],
    ) -> [&'a [u8]; 4] {
        let [s0, s1, s2] = Self::seeds(vault, index);
        [s0, s1, s2, bump]
    }

    pub fn verify_account(
        vault: &Pubkey,
        index: u8,
        sub_account: &AccountInfo,
    ) -> Result<u8, ProgramError> {
        let (expected_sub_account_key, sub_account_bump) = Self::find_address(vault, index);
        if sub_account.key != &expected_sub_account_key {
            return Err(ProgramError::InvalidSeeds);
        }

        if sub_account.owner.to_bytes() != system_program::ID.to_bytes() {
            return Err(ProgramError::IllegalOwner);
        }

        if !sub_account.data_is_empty() || sub_account.executable {
            return Err(ProgramError::InvalidAccountData);
        }

        Ok(sub_account_bump)
    }
}
