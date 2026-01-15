use borsh::{BorshDeserialize, BorshSerialize};
use pinocchio::{error::ProgramError, AccountView, ProgramResult};

use crate::{
    error::MplCoreError,
    plugins::{
        fetch_wrapped_plugin, revoke_authority_on_plugin, Plugin, PluginHeaderV1, PluginRegistryV1,
        PluginType,
    },
    state::{AssetV1, CollectionV1, Key},
    utils::{
        assert_signer, fetch_core_data, load_key, resolve_authority, resolve_pubkey_to_authorities,
        resolve_pubkey_to_authorities_collection, to_optional_account, validate_asset_permissions,
        validate_collection_permissions,
    },
};

#[repr(C)]
#[derive(BorshSerialize, BorshDeserialize, PartialEq, Eq, Debug, Clone)]
pub(crate) struct RevokePluginAuthorityV1Args {
    pub plugin_type: PluginType,
}

pub(crate) fn revoke_plugin_authority(
    accounts: &[AccountView],
    args: RevokePluginAuthorityV1Args,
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
        solana_program_log::log("Error: Revoke plugin authority for compressed is not available");
        return Err(MplCoreError::NotAvailable.into());
    }

    let (mut asset, plugin_header, mut plugin_registry) = fetch_core_data::<AssetV1>(asset_view)?;

    let (plugin_authority, plugin) =
        fetch_wrapped_plugin::<AssetV1>(asset_view, Some(&asset), args.plugin_type)?;

    // Validate asset permissions.
    let _ = validate_asset_permissions(
        accounts,
        authority,
        asset_view,
        collection_view,
        None,
        None,
        Some(&plugin),
        Some(&plugin_authority),
        None,
        None,
        AssetV1::check_revoke_plugin_authority,
        CollectionV1::check_revoke_plugin_authority,
        PluginType::check_revoke_plugin_authority,
        AssetV1::validate_revoke_plugin_authority,
        CollectionV1::validate_revoke_plugin_authority,
        Plugin::validate_revoke_plugin_authority,
        None,
        None,
    )?;

    // Increment sequence number and save only if it is `Some(_)`.
    asset.increment_seq_and_save(asset_view)?;

    let resolved_authorities = resolve_pubkey_to_authorities(authority, collection_view, &asset)?;
    let payer = if resolved_authorities.contains(&plugin.manager()) {
        payer_view
    } else {
        asset_view
    };

    process_revoke_plugin_authority(
        asset_view,
        payer,
        &args.plugin_type,
        plugin_header.as_ref(),
        plugin_registry.as_mut(),
    )
}

#[repr(C)]
#[derive(BorshSerialize, BorshDeserialize, PartialEq, Eq, Debug, Clone)]
pub(crate) struct RevokeCollectionPluginAuthorityV1Args {
    pub plugin_type: PluginType,
}

pub(crate) fn revoke_collection_plugin_authority(
    accounts: &[AccountView],
    args: RevokeCollectionPluginAuthorityV1Args,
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

    let (collection, plugin_header, mut plugin_registry) =
        fetch_core_data::<CollectionV1>(collection_view)?;

    let (plugin_authority, plugin) =
        fetch_wrapped_plugin::<CollectionV1>(collection_view, Some(&collection), args.plugin_type)?;

    // Validate collection permissions.
    let _ = validate_collection_permissions(
        accounts,
        authority,
        collection_view,
        None,
        Some(&plugin),
        Some(&plugin_authority),
        None,
        None,
        CollectionV1::check_revoke_plugin_authority,
        PluginType::check_revoke_plugin_authority,
        CollectionV1::validate_revoke_plugin_authority,
        Plugin::validate_revoke_plugin_authority,
        None,
        None,
    )?;

    let resolved_authorities =
        resolve_pubkey_to_authorities_collection(authority, collection_view)?;
    let payer = if resolved_authorities.contains(&plugin.manager()) {
        payer_view
    } else {
        collection_view
    };

    process_revoke_plugin_authority(
        collection_view,
        payer,
        &args.plugin_type,
        plugin_header.as_ref(),
        plugin_registry.as_mut(),
    )
}

#[allow(clippy::too_many_arguments)]
fn process_revoke_plugin_authority(
    core_info: &AccountView,
    payer: &AccountView,
    plugin_type: &PluginType,
    plugin_header: Option<&PluginHeaderV1>,
    plugin_registry: Option<&mut PluginRegistryV1>,
) -> ProgramResult {
    let plugin_header = match plugin_header {
        Some(header) => header,
        None => return Err(MplCoreError::PluginsNotInitialized.into()),
    };

    let plugin_registry = match plugin_registry {
        Some(registry) => registry,
        None => return Err(MplCoreError::PluginsNotInitialized.into()),
    };

    revoke_authority_on_plugin(
        plugin_type,
        core_info,
        plugin_header,
        plugin_registry,
        payer,
    )
}
