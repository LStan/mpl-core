use borsh::{BorshDeserialize, BorshSerialize};
use pinocchio::{
    cpi::{invoke_signed_with_slice, Signer},
    error::ProgramError,
    instruction::{seeds, InstructionAccount, InstructionView},
    AccountView, Address, ProgramResult,
};
use pinocchio_system::instructions::Transfer;

use crate::{
    error::MplCoreError,
    plugins::{Plugin, PluginType},
    state::{get_execute_fee, AssetV1, CollectionV1, Key},
    utils::{
        assert_signer, load_key, resolve_authority, to_optional_account, validate_asset_permissions,
    },
};

const PREFIX: &str = "mpl-core-execute";

#[repr(C)]
#[derive(BorshSerialize, BorshDeserialize, PartialEq, Eq, Debug, Clone)]
pub(crate) struct ExecuteV1Args {
    pub instruction_data: Vec<u8>,
}

pub(crate) fn execute(accounts: &[AccountView], args: ExecuteV1Args) -> ProgramResult {
    // Accounts.
    let [asset_view, collection_view, asset_signer, payer_view, authority_view, system_program, program_id, remaining_accounts @ ..] =
        accounts
    else {
        return Err(ProgramError::NotEnoughAccountKeys);
    };

    let collection_view = to_optional_account(collection_view);
    let authority_view = to_optional_account(authority_view);

    // Guards.
    if !asset_view.owned_by(&crate::ID) {
        return Err(MplCoreError::InvalidAsset.into());
    }

    assert_signer(payer_view)?;
    let authority = resolve_authority(payer_view, authority_view)?;

    if *system_program.address() != pinocchio_system::ID {
        return Err(MplCoreError::InvalidSystemProgram.into());
    }

    if let Key::HashedAssetV1 = load_key(asset_view, 0)? {
        solana_program_log::log("Error: Update plugin for compressed is not available");
        return Err(MplCoreError::NotAvailable.into());
    }

    let (mut asset, _, _) = validate_asset_permissions(
        accounts,
        authority,
        asset_view,
        collection_view,
        None,
        None,
        None,
        None,
        None,
        None,
        AssetV1::check_execute,
        CollectionV1::check_execute,
        PluginType::check_execute,
        AssetV1::validate_execute,
        CollectionV1::validate_execute,
        Plugin::validate_execute,
        None,
        None,
    )?;

    // Increment sequence number and save only if it is `Some(_)`.
    asset.increment_seq_and_save(asset_view)?;

    Transfer {
        from: payer_view,
        to: asset_view,
        lamports: get_execute_fee()?,
    }
    .invoke()?;

    process_execute(
        asset_view.address(),
        asset_signer.address(),
        program_id.address(),
        args.instruction_data,
        remaining_accounts,
    )
}

fn process_execute(
    asset_key: &Address,
    asset_signer: &Address,
    program_id: &Address,
    instruction_data: Vec<u8>,
    remaining_accounts: &[AccountView],
) -> ProgramResult {
    let (pda, bump) =
        Address::find_program_address(&[PREFIX.as_bytes(), asset_key.as_ref()], &crate::ID);

    if pda != *asset_signer {
        return Err(MplCoreError::InvalidExecutePda.into());
    }

    let instruction_accounts = remaining_accounts
        .iter()
        .map(|account| {
            if *account.address() == *asset_signer {
                InstructionAccount::new(account.address(), account.is_writable(), true)
            } else {
                InstructionAccount::new(
                    account.address(),
                    account.is_writable(),
                    account.is_signer(),
                )
            }
        })
        .collect::<Vec<InstructionAccount<'_>>>(); // FIXME: optimize

    let instruction = InstructionView {
        program_id,
        accounts: &instruction_accounts,
        data: instruction_data.as_slice(),
    };
    let accounts: &[&AccountView] = &remaining_accounts.iter().collect::<Vec<_>>(); // FIXME: optimize

    invoke_signed_with_slice(
        &instruction,
        accounts,
        &[Signer::from(&seeds!(
            PREFIX.as_bytes(),
            asset_key.as_ref(),
            &[bump]
        ))],
    )
}
