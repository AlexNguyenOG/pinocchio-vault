#![no_std]

use pinocchio::{
    account_info::AccountInfo,
    default_allocator,
    program_entrypoint,
    program_error::ProgramError,
    pubkey::Pubkey,
    ProgramResult,
};

pub mod error;
pub mod instructions;
pub mod state;

/// Instruction discriminators (first byte of instruction data).
pub mod discriminator {
    pub const INITIALIZE: u8 = 0;
    pub const DEPOSIT: u8 = 1;
    pub const WITHDRAW: u8 = 2;
    pub const CLOSE: u8 = 3;
}

program_entrypoint!(process_instruction);
default_allocator!();

#[cfg(target_os = "solana")]
#[panic_handler]
fn panic(_info: &core::panic::PanicInfo) -> ! {
    loop {}
}

fn process_instruction(
    program_id: &Pubkey,
    accounts: &[AccountInfo],
    instruction_data: &[u8],
) -> ProgramResult {
    let [disc, data @ ..] = instruction_data else {
        return Err(ProgramError::InvalidInstructionData);
    };

    match *disc {
        discriminator::INITIALIZE => {
            instructions::initialize::process(program_id, accounts, data)
        }
        discriminator::DEPOSIT => instructions::deposit::process(program_id, accounts, data),
        discriminator::WITHDRAW => instructions::withdraw::process(program_id, accounts, data),
        discriminator::CLOSE => instructions::close::process(program_id, accounts, data),
        _ => Err(ProgramError::InvalidInstructionData),
    }
}
