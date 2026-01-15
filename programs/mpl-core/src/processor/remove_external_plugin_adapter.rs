use borsh::{BorshDeserialize, BorshSerialize};
use pinocchio::{error::ProgramError, AccountView, ProgramResult};

use crate::{
    error::MplCoreError,
    plugins::{
        delete_external_plugin_adapter, fetch_wrapped_external_plugin_adapter,
        ExternalPluginAdapterKey, Plugin, PluginType,
    },
    state::{AssetV1, CollectionV1, DataBlob, Key},
    utils::{
        assert_signer, fetch_core_data, load_key, resolve_authority, to_optional_account,
        validate_asset_permissions, validate_collection_permissions,
    },
};

#[repr(C)]
#[derive(BorshSerialize, BorshDeserialize, PartialEq, Eq, Debug, Clone)]
pub(crate) struct RemoveExternalPluginAdapterV1Args {
    /// External plugin adapter key.
    pub key: ExternalPluginAdapterKey,
}

pub(crate) fn remove_external_plugin_adapter(
    accounts: &[AccountView],
    args: RemoveExternalPluginAdapterV1Args,
) -> ProgramResult {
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

    let (asset, plugin_header, plugin_registry) = fetch_core_data::<AssetV1>(asset_view)?;

    // We don't have anything to delete if there's no plugin meta.
    if plugin_header.is_none() || plugin_registry.is_none() {
        return Err(MplCoreError::PluginNotFound.into());
    }

    let (record, plugin_to_remove) =
        fetch_wrapped_external_plugin_adapter::<AssetV1>(asset_view, Some(&asset), &args.key)?;

    // Validate asset permissions.
    let _ = validate_asset_permissions(
        accounts,
        authority,
        asset_view,
        collection_view,
        None,
        None,
        None,
        None,
        Some(&plugin_to_remove),
        Some(&record.authority),
        AssetV1::check_remove_external_plugin_adapter,
        CollectionV1::check_remove_external_plugin_adapter,
        PluginType::check_remove_external_plugin_adapter,
        AssetV1::validate_remove_external_plugin_adapter,
        CollectionV1::validate_remove_external_plugin_adapter,
        Plugin::validate_remove_external_plugin_adapter,
        None,
        None,
    )?;

    process_remove_external_plugin_adapter(&args.key, &asset, asset_view, payer_view)
}

#[repr(C)]
#[derive(BorshSerialize, BorshDeserialize, PartialEq, Eq, Debug, Clone)]
pub(crate) struct RemoveCollectionExternalPluginAdapterV1Args {
    /// External plugin adapter key.
    pub key: ExternalPluginAdapterKey,
}

pub(crate) fn remove_collection_external_plugin_adapter(
    accounts: &[AccountView],
    args: RemoveCollectionExternalPluginAdapterV1Args,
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

    let (record, plugin_to_remove) = fetch_wrapped_external_plugin_adapter::<CollectionV1>(
        collection_view,
        Some(&collection),
        &args.key,
    )?;

    // Validate asset permissions.
    let _ = validate_collection_permissions(
        accounts,
        authority,
        collection_view,
        None,
        None,
        None,
        Some(&plugin_to_remove),
        Some(&record.authority),
        CollectionV1::check_remove_external_plugin_adapter,
        PluginType::check_remove_external_plugin_adapter,
        CollectionV1::validate_remove_external_plugin_adapter,
        Plugin::validate_remove_external_plugin_adapter,
        None,
        None,
    )?;

    process_remove_external_plugin_adapter(&args.key, &collection, collection_view, payer_view)
}

fn process_remove_external_plugin_adapter<T: DataBlob>(
    plugin_key: &ExternalPluginAdapterKey,
    core: &T,
    account: &AccountView,
    payer: &AccountView,
) -> ProgramResult {
    delete_external_plugin_adapter(plugin_key, core, account, payer)
}
