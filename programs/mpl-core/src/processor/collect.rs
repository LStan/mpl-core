use pinocchio::{
    error::ProgramError,
    sysvars::{rent::Rent, Sysvar},
};

use super::*;
use crate::state::{COLLECT_RECIPIENT1, COLLECT_RECIPIENT2};

use crate::{error::MplCoreError, state::Key, utils::load_key, ID};

pub(crate) fn collect(accounts: &[AccountView]) -> ProgramResult {
    // Accounts.
    let [recipient1_view, recipient2_view, remaining_accounts @ ..] = accounts else {
        return Err(ProgramError::NotEnoughAccountKeys);
    };

    if *recipient1_view.address() != COLLECT_RECIPIENT1 {
        return Err(MplCoreError::IncorrectAccount.into());
    }

    if *recipient2_view.address() != COLLECT_RECIPIENT2 {
        return Err(MplCoreError::IncorrectAccount.into());
    }

    for account_view in remaining_accounts {
        if !account_view.owned_by(&ID) {
            return Err(MplCoreError::IncorrectAccount.into());
        }

        // SAFETY: there are no active references to `owner`
        unsafe {
            collect_from_account(account_view, recipient1_view, recipient2_view)?;
        }
    }

    Ok(())
}

/// # Safety
///
/// It is undefined behavior to use this method while there is an active reference
/// to the `owner` of `account_view`
unsafe fn collect_from_account(
    account_view: &AccountView,
    dest1_view: &AccountView,
    dest2_view: &AccountView,
) -> ProgramResult {
    let rent = Rent::get()?;

    let (fee_amount, rent_amount) = match load_key(account_view, 0)? {
        Key::Uninitialized => {
            unsafe {
                account_view.assign(&pinocchio_system::ID);
            }

            let uninitialized_rent = rent.try_minimum_balance(1)?;
            let fee_amount = account_view
                .lamports()
                .checked_sub(uninitialized_rent)
                .ok_or(MplCoreError::NumericalOverflowError)?;
            (fee_amount, uninitialized_rent)
        }
        Key::AssetV1 | Key::HashedAssetV1 => {
            let asset_rent = rent.try_minimum_balance(account_view.data_len())?;
            let fee_amount = account_view
                .lamports()
                .checked_sub(asset_rent)
                .ok_or(MplCoreError::NumericalOverflowError)?;

            (fee_amount, asset_rent)
        }
        _ => return Err(MplCoreError::IncorrectAccount.into()),
    };

    let split_fee_amount = fee_amount
        .checked_div(2)
        .ok_or(MplCoreError::NumericalOverflowError)?;

    dest1_view.set_lamports(
        dest1_view
            .lamports()
            .checked_add(split_fee_amount)
            .ok_or(MplCoreError::NumericalOverflowError)?,
    );
    dest2_view.set_lamports(
        dest2_view
            .lamports()
            .checked_add(
                fee_amount
                    .checked_sub(split_fee_amount)
                    .ok_or(MplCoreError::NumericalOverflowError)?,
            )
            .ok_or(MplCoreError::NumericalOverflowError)?,
    );

    account_view.set_lamports(rent_amount);

    Ok(())
}
