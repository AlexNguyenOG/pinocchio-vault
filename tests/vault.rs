//! Mollusk integration tests for the Pinocchio SOL vault.
//!
//! Requires a built program: `cargo build-sbf`
//! Then: `cargo test`

use mollusk_svm::{
    program::keyed_account_for_system_program,
    result::Check,
    Mollusk,
};
use solana_sdk::{
    account::Account,
    instruction::{AccountMeta, Instruction},
    native_token::LAMPORTS_PER_SOL,
    pubkey::Pubkey,
    system_program,
};

const PROGRAM_NAME: &str = "pinocchio_vault";

fn setup() -> (Mollusk, Pubkey, Pubkey) {
    let program_id = Pubkey::new_unique();
    let mollusk = Mollusk::new(&program_id, &format!("target/deploy/{PROGRAM_NAME}"));
    let owner = Pubkey::new_unique();
    (mollusk, program_id, owner)
}

fn pdas(program_id: &Pubkey, owner: &Pubkey) -> (Pubkey, Pubkey) {
    let (state, _) = Pubkey::find_program_address(&[b"state", owner.as_ref()], program_id);
    let (vault, _) = Pubkey::find_program_address(&[b"vault", owner.as_ref()], program_id);
    (state, vault)
}

fn system_account_with_lamports(lamports: u64) -> Account {
    Account::new(lamports, 0, &system_program::id())
}

#[test]
fn initialize_deposit_withdraw_close() {
    let (mollusk, program_id, owner) = setup();
    let (state_pda, vault_pda) = pdas(&program_id, &owner);
    let system = keyed_account_for_system_program();

    let mut owner_account = system_account_with_lamports(10 * LAMPORTS_PER_SOL);
    // Uninitialized PDAs: 0 lamports, system-owned, empty data.
    let mut state_account = Account::new(0, 0, &system_program::id());
    let mut vault_account = Account::new(0, 0, &system_program::id());

    // --- initialize (disc = 0) ---
    let ix_init = Instruction::new_with_bytes(
        program_id,
        &[0],
        vec![
            AccountMeta::new(owner, true),
            AccountMeta::new(state_pda, false),
            AccountMeta::new(vault_pda, false),
            AccountMeta::new_readonly(system_program::id(), false),
        ],
    );

    let result = mollusk.process_and_validate_instruction(
        &ix_init,
        &[
            (owner, owner_account.clone()),
            (state_pda, state_account.clone()),
            (vault_pda, vault_account.clone()),
            system.clone(),
        ],
        &[Check::success()],
    );
    owner_account = result.get_account(&owner).unwrap().clone();
    state_account = result.get_account(&state_pda).unwrap().clone();
    assert!(state_account.data.len() >= 34);
    assert_eq!(&state_account.data[0..32], owner.as_ref());

    // --- deposit 1 SOL (disc = 1) ---
    let deposit_amount: u64 = LAMPORTS_PER_SOL;
    let mut data = vec![1u8];
    data.extend_from_slice(&deposit_amount.to_le_bytes());

    let ix_deposit = Instruction::new_with_bytes(
        program_id,
        &data,
        vec![
            AccountMeta::new(owner, true),
            AccountMeta::new_readonly(state_pda, false),
            AccountMeta::new(vault_pda, false),
            AccountMeta::new_readonly(system_program::id(), false),
        ],
    );

    let result = mollusk.process_and_validate_instruction(
        &ix_deposit,
        &[
            (owner, owner_account.clone()),
            (state_pda, state_account.clone()),
            (vault_pda, vault_account.clone()),
            system.clone(),
        ],
        &[Check::success()],
    );
    owner_account = result.get_account(&owner).unwrap().clone();
    vault_account = result.get_account(&vault_pda).unwrap().clone();
    assert_eq!(vault_account.lamports, deposit_amount);

    // --- withdraw 0.4 SOL (disc = 2) ---
    let withdraw_amount: u64 = 400_000_000;
    let mut data = vec![2u8];
    data.extend_from_slice(&withdraw_amount.to_le_bytes());

    let ix_withdraw = Instruction::new_with_bytes(
        program_id,
        &data,
        vec![
            AccountMeta::new(owner, true),
            AccountMeta::new_readonly(state_pda, false),
            AccountMeta::new(vault_pda, false),
            AccountMeta::new_readonly(system_program::id(), false),
        ],
    );

    let result = mollusk.process_and_validate_instruction(
        &ix_withdraw,
        &[
            (owner, owner_account.clone()),
            (state_pda, state_account.clone()),
            (vault_pda, vault_account.clone()),
            system.clone(),
        ],
        &[Check::success()],
    );
    owner_account = result.get_account(&owner).unwrap().clone();
    vault_account = result.get_account(&vault_pda).unwrap().clone();
    assert_eq!(vault_account.lamports, deposit_amount - withdraw_amount);

    // --- close (disc = 3) ---
    let ix_close = Instruction::new_with_bytes(
        program_id,
        &[3],
        vec![
            AccountMeta::new(owner, true),
            AccountMeta::new(state_pda, false),
            AccountMeta::new(vault_pda, false),
            AccountMeta::new_readonly(system_program::id(), false),
        ],
    );

    let result = mollusk.process_and_validate_instruction(
        &ix_close,
        &[
            (owner, owner_account),
            (state_pda, state_account),
            (vault_pda, vault_account),
            system,
        ],
        &[Check::success()],
    );

    let vault_closed = result.get_account(&vault_pda).unwrap();
    assert_eq!(vault_closed.lamports, 0);
}
