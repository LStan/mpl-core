use pinocchio::{
    address::address,
    error::ProgramError,
    sysvars::{rent::Rent, Sysvar},
    Address,
};

use crate::error::MplCoreError;

pub(crate) const COLLECT_RECIPIENT1: Address =
    address!("8AT6o8Qk5T9QnZvPThMrF9bcCQLTGkyGvVZZzHgCw11v");

pub(crate) const COLLECT_RECIPIENT2: Address =
    address!("MmHsqX4LxTfifxoH8BVRLUKrwDn1LPCac6YcCZTHhwt");

const CREATE_FEE_SCALAR: usize = 87;
const CREATE_FEE_OFFSET: u64 = 3600;
pub fn get_create_fee() -> Result<u64, ProgramError> {
    let rent = Rent::get()?.try_minimum_balance(CREATE_FEE_SCALAR)?;

    Ok(rent
        .checked_add(CREATE_FEE_OFFSET)
        .ok_or(MplCoreError::NumericalOverflowError)?)
}

const EXECUTE_FEE_SCALAR: usize = 7;
pub fn get_execute_fee() -> Result<u64, ProgramError> {
    Ok(Rent::get()?.try_minimum_balance(EXECUTE_FEE_SCALAR)?
        - Rent::get()?.try_minimum_balance(0)?)
}
