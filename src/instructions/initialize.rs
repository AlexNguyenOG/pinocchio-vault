use pinocchio::{
    account_info::AccountInfo,
    instruction::{Seed, Signer},
    program_error::ProgramError,
    pubkey::{find_program_address, Pubkey},
    sysvars::{rent::Rent, Sysvar},
    ProgramResult,
};
use pinocchio_system::instructions::CreateAccount;

use crate::{
    error::VaultError,
    state::VaultState,
};

/// Accounts: owner (signer, mut), state (mut), vault (mut), system_program
pub fn process(program_id: &Pubkey, accounts: &[AccountInfo], _data: &[u8]) -> ProgramResult {
    let [owner, state, vault, _system_program, ..] = accounts else {
        return Err(ProgramError::NotEnoughAccountKeys);
    };

    if !owner.is_signer() {
        return Err(ProgramError::MissingRequiredSignature);
    }

    let (state_pda, state_bump) =
        find_program_address(&[b"state", owner.key().as_ref()], program_id);
    if state.key() != &state_pda {
        return Err(VaultError::InvalidPda.into());
    }

    let (vault_pda, vault_bump) =
        find_program_address(&[b"vault", owner.key().as_ref()], program_id);
    if vault.key() != &vault_pda {
        return Err(VaultError::InvalidPda.into());
    }

    let rent = Rent::get()?;
    let space = VaultState::LEN as u64;
    let lamports = rent.minimum_balance(VaultState::LEN);

    let state_bump_seed = [state_bump];
    let state_signer_seeds = [
        Seed::from(b"state"),
        Seed::from(owner.key().as_ref()),
        Seed::from(&state_bump_seed),
    ];
    let state_signers = [Signer::from(&state_signer_seeds)];

    CreateAccount {
        from: owner,
        to: state,
        lamports,
        space,
        owner: program_id,
    }
    .invoke_signed(&state_signers)?;

    let mut data = state.try_borrow_mut_data()?;
    data[0..32].copy_from_slice(owner.key().as_ref());
    data[32] = state_bump;
    data[33] = vault_bump;

    Ok(())
}
