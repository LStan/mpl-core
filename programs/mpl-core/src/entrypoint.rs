use pinocchio::{entrypoint, error::ProgramError, AccountView, Address, ProgramResult};

use crate::{error::MplCoreError, processor};

entrypoint!(process_instruction);

/// Entrypoint function
fn process_instruction(
    program_id: &Address,
    accounts: &[AccountView],
    instruction_data: &[u8],
) -> ProgramResult {
    let result = processor::process_instruction(program_id, accounts, instruction_data);
    result.inspect_err(log_error)
}

#[cold]
fn log_error(error: &ProgramError) {
    solana_program_log::log(error.to_str::<MplCoreError>());
}
