use borsh::{BorshDeserialize, BorshSerialize};
use pinocchio::{error::ProgramError, AccountView, ProgramResult};

use crate::{
    error::MplCoreError,
    plugins::{delete_plugin, fetch_wrapped_plugin, Plugin, PluginType},
    state::{AssetV1, CollectionV1, DataBlob, Key},
    utils::{
        assert_signer, fetch_core_data, load_key, resolve_authority, to_optional_account,
        validate_asset_permissions, validate_collection_permissions,
    },
};

#[repr(C)]
#[derive(BorshSerialize, BorshDeserialize, PartialEq, Eq, Debug, Clone)]
pub(crate) struct RemovePluginV1Args {
    plugin_type: PluginType,
}

pub(crate) fn remove_plugin(accounts: &[AccountView], args: RemovePluginV1Args) -> ProgramResult {
    let [asset_view, collection_view, payer_view, authority_view, system_program, log_wrapper, _remaining_accounts @ ..] =
        accounts
    else {
        return Err(ProgramError::NotEnoughAccountKeys);
    };

    let collection_view = to_optional_account(collection_view);
    let authority_view = to_optional_account(authority_view);
    let log_wrapper = to_optional_account(log_wrapper);

    // Guards.
    assert_signer(payer_view)?;
    let authority = resolve_authority(payer_view, authority_view)?;

    if system_program.address() != &pinocchio_system::ID {
        return Err(MplCoreError::InvalidSystemProgram.into());
    }

    if let Some(log_wrapper) = log_wrapper {
        if log_wrapper.address() != &crate::SPL_NOOP_ID {
            return Err(MplCoreError::InvalidLogWrapperProgram.into());
        }
    }

    if let Key::HashedAssetV1 = load_key(asset_view, 0)? {
        solana_program_log::log("Error: Remove plugin for compressed is not available");
        return Err(MplCoreError::NotAvailable.into());
    }

    let (mut asset, plugin_header, plugin_registry) = fetch_core_data::<AssetV1>(asset_view)?;

    // We don't have anything to delete if there's no plugin meta.
    if plugin_header.is_none() || plugin_registry.is_none() {
        return Err(MplCoreError::PluginNotFound.into());
    }

    let (plugin_authority, plugin_to_remove) =
        fetch_wrapped_plugin::<AssetV1>(asset_view, Some(&asset), args.plugin_type)?;

    // Validate asset permissions.
    let _ = validate_asset_permissions(
        accounts,
        authority,
        asset_view,
        collection_view,
        None,
        None,
        Some(&plugin_to_remove),
        Some(&plugin_authority),
        None,
        None,
        AssetV1::check_remove_plugin,
        CollectionV1::check_remove_plugin,
        PluginType::check_remove_plugin,
        AssetV1::validate_remove_plugin,
        CollectionV1::validate_remove_plugin,
        Plugin::validate_remove_plugin,
        None,
        None,
    )?;

    // Increment sequence number and save only if it is `Some(_)`.
    asset.increment_seq_and_save(asset_view)?;

    process_remove_plugin(&args.plugin_type, &asset, asset_view, payer_view)
}

#[repr(C)]
#[derive(BorshSerialize, BorshDeserialize, PartialEq, Eq, Debug, Clone)]
pub(crate) struct RemoveCollectionPluginV1Args {
    plugin_type: PluginType,
}

pub(crate) fn remove_collection_plugin(
    accounts: &[AccountView],
    args: RemoveCollectionPluginV1Args,
) -> ProgramResult {
    let [collection_view, payer_view, authority_view, system_program, log_wrapper, _remaining_accounts @ ..] =
        accounts
    else {
        return Err(ProgramError::NotEnoughAccountKeys);
    };

    let authority_view = to_optional_account(authority_view);
    let log_wrapper = to_optional_account(log_wrapper);

    // Guards.
    assert_signer(payer_view)?;
    let authority = resolve_authority(payer_view, authority_view)?;

    if system_program.address() != &pinocchio_system::ID {
        return Err(MplCoreError::InvalidSystemProgram.into());
    }

    if let Some(log_wrapper) = log_wrapper {
        if log_wrapper.address() != &crate::SPL_NOOP_ID {
            return Err(MplCoreError::InvalidLogWrapperProgram.into());
        }
    }

    let (collection, plugin_header, plugin_registry) =
        fetch_core_data::<CollectionV1>(collection_view)?;

    // We don't have anything to delete if there's no plugin meta.
    if plugin_header.is_none() || plugin_registry.is_none() {
        return Err(MplCoreError::PluginNotFound.into());
    }

    let (plugin_authority, plugin_to_remove) =
        fetch_wrapped_plugin::<CollectionV1>(collection_view, Some(&collection), args.plugin_type)?;

    // Validate collection permissions.
    let _ = validate_collection_permissions(
        accounts,
        authority,
        collection_view,
        None,
        Some(&plugin_to_remove),
        Some(&plugin_authority),
        None,
        None,
        CollectionV1::check_remove_plugin,
        PluginType::check_remove_plugin,
        CollectionV1::validate_remove_plugin,
        Plugin::validate_remove_plugin,
        None,
        None,
    )?;

    process_remove_plugin(&args.plugin_type, &collection, collection_view, payer_view)
}

//TODO
fn process_remove_plugin<T: DataBlob>(
    plugin_type: &PluginType,
    core: &T,
    account: &AccountView,
    payer: &AccountView,
) -> ProgramResult {
    delete_plugin(plugin_type, core, account, payer)
}
