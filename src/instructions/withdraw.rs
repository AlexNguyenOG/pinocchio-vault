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

/// Accounts: owner (signer, mut), state, vault (mut), system_program
/// Data: amount as little-endian u64
pub fn process(_program_id: &Pubkey, accounts: &[AccountInfo], data: &[u8]) -> ProgramResult {
    let [owner, state, vault, _system_program, ..] = accounts else {
        return Err(ProgramError::NotEnoughAccountKeys);
    };

    if !owner.is_signer() {
        return Err(ProgramError::MissingRequiredSignature);
    }

    if data.len() < 8 {
        return Err(ProgramError::InvalidInstructionData);
    }

    let amount = u64::from_le_bytes(data[0..8].try_into().unwrap());
    if amount == 0 {
        return Err(VaultError::InvalidAmount.into());
    }

    let state_data = VaultState::load(state)?;
    if &state_data.owner != owner.key() {
        return Err(VaultError::InvalidOwner.into());
    }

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
        lamports: amount,
    }
    .invoke_signed(&signers)?;

    Ok(())
}
