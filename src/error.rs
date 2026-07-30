use pinocchio::program_error::ProgramError;

#[repr(u32)]
#[derive(Clone, PartialEq)]
pub enum VaultError {
    InvalidAmount = 1,
    InvalidOwner = 2,
    InvalidPda = 3,
}

impl From<VaultError> for ProgramError {
    fn from(e: VaultError) -> Self {
        ProgramError::Custom(e as u32)
    }
}
