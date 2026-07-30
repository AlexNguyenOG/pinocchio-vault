use pinocchio::{
    account_info::AccountInfo,
    program_error::ProgramError,
    pubkey::Pubkey,
};

/// Layout: owner (32) | state_bump (1) | vault_bump (1)
pub struct VaultState {
    pub owner: Pubkey,
    pub state_bump: u8,
    pub vault_bump: u8,
}

impl VaultState {
    pub const LEN: usize = 32 + 1 + 1;

    pub fn load(account: &AccountInfo) -> Result<Self, ProgramError> {
        let data = account.try_borrow_data()?;
        if data.len() < Self::LEN {
            return Err(ProgramError::InvalidAccountData);
        }
        let owner: Pubkey = data[0..32].try_into().unwrap();
        Ok(Self {
            owner,
            state_bump: data[32],
            vault_bump: data[33],
        })
    }
}
