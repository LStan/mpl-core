use num_traits::ToPrimitive;
use pinocchio::{
    sysvars::{rent::Rent, Sysvar},
    AccountView, ProgramResult,
};
use pinocchio_system::instructions::Transfer;

use crate::{error::MplCoreError, state::Key};

pub(crate) fn close_program_account(
    account_to_close_view: &AccountView,
    funds_dest_account_view: &AccountView,
) -> ProgramResult {
    let rent = Rent::get()?;

    let account_size = account_to_close_view.data_len();
    let account_rent = rent.try_minimum_balance(account_size)?;
    let one_byte_rent = rent.try_minimum_balance(1)?;

    let amount_to_return = account_rent
        .checked_sub(one_byte_rent)
        .ok_or(MplCoreError::NumericalOverflowError)?;

    // Transfer lamports from the account to the destination account.
    let dest_starting_lamports = funds_dest_account_view.lamports();
    funds_dest_account_view.set_lamports(
        dest_starting_lamports
            .checked_add(amount_to_return)
            .ok_or(MplCoreError::NumericalOverflowError)?,
    );
    account_to_close_view.set_lamports(account_to_close_view.lamports() - amount_to_return);

    account_to_close_view.resize(1)?;
    account_to_close_view.try_borrow_mut().unwrap()[0] = Key::Uninitialized.to_u8().unwrap();

    Ok(())
}

/// Resize an account using realloc and retain any lamport overages, modified from Solana Cookbook
pub(crate) fn resize_or_reallocate_account(
    target_account: &AccountView,
    funding_account: &AccountView,
    new_size: usize,
) -> ProgramResult {
    // If the account is already the correct size, return.
    if new_size == target_account.data_len() {
        return Ok(());
    }

    let rent = Rent::get()?;
    let new_minimum_balance = rent.try_minimum_balance(new_size)?;
    let current_minimum_balance = rent.try_minimum_balance(target_account.data_len())?;

    if new_minimum_balance >= current_minimum_balance {
        let lamports_diff = new_minimum_balance.saturating_sub(current_minimum_balance);
        Transfer {
            from: funding_account,
            to: target_account,
            lamports: lamports_diff,
        }
        .invoke()?;
    } else {
        // return lamports to the compressor
        let lamports_diff = current_minimum_balance.saturating_sub(new_minimum_balance);

        funding_account.set_lamports(funding_account.lamports() + lamports_diff);
        target_account.set_lamports(target_account.lamports() - lamports_diff);
    }

    target_account.resize(new_size)?;

    Ok(())
}
