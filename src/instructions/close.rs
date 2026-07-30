use pinocchio::{
    account_info::AccountInfo,
    instruction::{Seed, Signer},
    program_error::ProgramError,
    pubkey::Pubkey,
    ProgramResult,
};
use pinocchio_system::instructions::Transfer;

use crate::{
    error::VaultError,
    state::VaultState,
};

/// Accounts: owner (signer, mut), state (mut), vault (mut), system_program
pub fn process(_program_id: &Pubkey, accounts: &[AccountInfo], _data: &[u8]) -> ProgramResult {
    let [owner, state, vault, _system_program, ..] = accounts else {
        return Err(ProgramError::NotEnoughAccountKeys);
    };

    if !owner.is_signer() {
        return Err(ProgramError::MissingRequiredSignature);
    }

    let state_data = VaultState::load(state)?;
    if &state_data.owner != owner.key() {
        return Err(VaultError::InvalidOwner.into());
    }

    let lamports = vault.lamports();
    if lamports > 0 {
        let vault_bump = [state_data.vault_bump];
        let vault_seeds = [
            Seed::from(b"vault"),
            Seed::from(owner.key().as_ref()),
            Seed::from(&vault_bump),
        ];
        let signers = [Signer::from(&vault_seeds)];

        Transfer {
            from: vault,
            to: owner,
            lamports,
        }
        .invoke_signed(&signers)?;
    }

    // Close state: move rent lamports to owner and zero data.
    let state_lamports = state.lamports();
    *owner.try_borrow_mut_lamports()? += state_lamports;
    *state.try_borrow_mut_lamports()? = 0;
    state.close()?;

    Ok(())
}
