use borsh::{BorshDeserialize, BorshSerialize};
use pinocchio::{error::ProgramError, AccountView, ProgramResult};
use solana_program_memory::sol_memmove;

use crate::{
    error::MplCoreError,
    plugins::{
        fetch_wrapped_external_plugin_adapter, find_external_plugin_adapter_mut,
        ExternalPluginAdapter, ExternalPluginAdapterKey, ExternalPluginAdapterUpdateInfo,
        PluginHeaderV1, PluginRegistryV1, PluginValidationContext, ValidationResult,
    },
    state::{AssetV1, CollectionV1, DataBlob, Key, SolanaAccount},
    utils::{
        assert_signer, fetch_core_data, load_key, resize_or_reallocate_account, resolve_authority,
        resolve_pubkey_to_authorities, resolve_pubkey_to_authorities_collection,
        to_optional_account,
    },
};

#[repr(C)]
#[derive(BorshSerialize, BorshDeserialize, PartialEq, Eq, Debug, Clone)]
pub(crate) struct UpdateExternalPluginAdapterV1Args {
    /// External plugin adapter key.
    pub key: ExternalPluginAdapterKey,
    /// Plugin info to update.
    pub update_info: ExternalPluginAdapterUpdateInfo,
}

pub(crate) fn update_external_plugin_adapter(
    accounts: &[AccountView],
    args: UpdateExternalPluginAdapterV1Args,
) -> ProgramResult {
    // Accounts.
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
        solana_program_log::log!("Error: Update plugin for compressed is not available");
        return Err(MplCoreError::NotAvailable.into());
    }

    let (mut asset, plugin_header, plugin_registry) = fetch_core_data::<AssetV1>(asset_view)?;
    let resolved_authorities = resolve_pubkey_to_authorities(authority, collection_view, &asset)?;
    let (external_registry_record, external_plugin_adapter) =
        fetch_wrapped_external_plugin_adapter::<AssetV1>(asset_view, None, &args.key)?;

    let validation_ctx = PluginValidationContext {
        accounts,
        asset_view: Some(asset_view),
        collection_view,
        self_authority: &external_registry_record.authority,
        authority_view: authority,
        resolved_authorities: Some(&resolved_authorities),
        new_owner: None,
        new_asset_authority: None,
        new_collection_authority: None,
        target_plugin: None,
        target_plugin_authority: None,
        target_external_plugin: Some(&external_plugin_adapter),
        target_external_plugin_authority: Some(&external_registry_record.authority),
    };

    if ExternalPluginAdapter::validate_update_external_plugin_adapter(
        &external_plugin_adapter,
        &validation_ctx,
    )? != ValidationResult::Approved
    {
        return Err(MplCoreError::InvalidAuthority.into());
    }

    // Increment sequence number and save only if it is `Some(_)`.
    asset.increment_seq_and_save(asset_view)?;

    process_update_external_plugin_adapter(
        asset,
        external_plugin_adapter,
        args.key,
        args.update_info,
        plugin_header,
        plugin_registry,
        asset_view,
        payer_view,
    )
}

#[repr(C)]
#[derive(BorshSerialize, BorshDeserialize, PartialEq, Eq, Debug, Clone)]
pub(crate) struct UpdateCollectionExternalPluginAdapterV1Args {
    /// External plugin adapter key.
    pub key: ExternalPluginAdapterKey,
    /// Plugin info to update.
    pub update_info: ExternalPluginAdapterUpdateInfo,
}

pub(crate) fn update_collection_external_plugin_adapter(
    accounts: &[AccountView],
    args: UpdateCollectionExternalPluginAdapterV1Args,
) -> ProgramResult {
    // Accounts.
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
    let resolved_authorities =
        resolve_pubkey_to_authorities_collection(authority, collection_view)?;
    let (external_registry_record, external_plugin_adapter) =
        fetch_wrapped_external_plugin_adapter::<CollectionV1>(collection_view, None, &args.key)?;

    let validation_ctx = PluginValidationContext {
        accounts,
        asset_view: None,
        collection_view: Some(collection_view),
        self_authority: &external_registry_record.authority,
        authority_view: authority,
        resolved_authorities: Some(&resolved_authorities),
        new_owner: None,
        new_asset_authority: None,
        new_collection_authority: None,
        target_plugin: None,
        target_plugin_authority: None,
        target_external_plugin: Some(&external_plugin_adapter),
        target_external_plugin_authority: Some(&external_registry_record.authority),
    };

    if ExternalPluginAdapter::validate_update_external_plugin_adapter(
        &external_plugin_adapter,
        &validation_ctx,
    )? != ValidationResult::Approved
    {
        return Err(MplCoreError::InvalidAuthority.into());
    }

    process_update_external_plugin_adapter(
        collection,
        external_plugin_adapter,
        args.key,
        args.update_info,
        plugin_header,
        plugin_registry,
        collection_view,
        payer_view,
    )
}

#[allow(clippy::too_many_arguments)]
fn process_update_external_plugin_adapter<T: DataBlob + SolanaAccount>(
    core: T,
    plugin: ExternalPluginAdapter,
    key: ExternalPluginAdapterKey,
    update_info: ExternalPluginAdapterUpdateInfo,
    plugin_header: Option<PluginHeaderV1>,
    plugin_registry: Option<PluginRegistryV1>,
    account: &AccountView,
    payer: &AccountView,
) -> ProgramResult {
    let mut plugin_registry = plugin_registry.ok_or(MplCoreError::PluginsNotInitialized)?;
    let mut plugin_header = plugin_header.ok_or(MplCoreError::PluginsNotInitialized)?;

    // Update the registry record using a mutable reference that ties back to `plugin_registry`.
    let (_, record) = find_external_plugin_adapter_mut(&mut plugin_registry, &key, account)?;
    let registry_record = record.ok_or(MplCoreError::PluginNotFound)?;
    let old_registry_record_size = borsh::to_vec(registry_record)?.len() as isize;

    registry_record.update(&update_info)?;
    let new_registry_record_size = borsh::to_vec(registry_record)?.len() as isize;
    let registry_record_size_diff = new_registry_record_size
        .checked_sub(old_registry_record_size)
        .ok_or(MplCoreError::NumericalOverflow)?;

    // Clone into a new copy, dropping the mutable reference so that `plugin_registry` can be mutably borrowed again later.
    let registry_record = registry_record.clone();

    let mut new_plugin = plugin.clone();
    new_plugin.update(&update_info);

    let plugin_data = borsh::to_vec(&plugin)?;
    let new_plugin_data = borsh::to_vec(&new_plugin)?;

    // The difference in size between the new and old account which is used to calculate the new size of the account.
    let plugin_size = plugin_data.len() as isize;
    let plugin_size_diff = (new_plugin_data.len() as isize)
        .checked_sub(plugin_size)
        .ok_or(MplCoreError::NumericalOverflow)?;

    // The new size of the account.
    let new_size = (account.data_len() as isize)
        .checked_add(plugin_size_diff)
        .ok_or(MplCoreError::NumericalOverflow)?
        .checked_add(registry_record_size_diff)
        .ok_or(MplCoreError::NumericalOverflow)?;

    // The new offset of the plugin registry is the old offset plus the size difference.
    let registry_offset = plugin_header.plugin_registry_offset;
    let new_registry_offset = (registry_offset as isize)
        .checked_add(plugin_size_diff)
        .ok_or(MplCoreError::NumericalOverflow)?;
    plugin_header.plugin_registry_offset = new_registry_offset as usize;

    // The offset of the first plugin is the plugin offset plus the size of the plugin.
    let next_plugin_offset = (registry_record.offset as isize)
        .checked_add(plugin_size)
        .ok_or(MplCoreError::NumericalOverflow)?;

    let new_next_plugin_offset = next_plugin_offset
        .checked_add(plugin_size_diff)
        .ok_or(MplCoreError::NumericalOverflow)?;

    resize_or_reallocate_account(account, payer, new_size as usize)?;

    // SAFETY: `borrow_mut` will always return a valid pointer.
    // new_next_plugin_offset is derived from next_plugin_offset and size_diff using
    // checked arithmetic, so it will always be less than or equal to account.data_len().
    // This will fail and revert state if there is a memory violation.
    unsafe {
        let base = account.try_borrow_mut().unwrap().as_mut_ptr();
        sol_memmove(
            base.add(new_next_plugin_offset as usize),
            base.add(next_plugin_offset as usize),
            registry_offset - next_plugin_offset as usize,
        );
    }

    plugin_header.save(account, core.len())?;

    // Move offsets for existing registry records.
    plugin_registry.bump_offsets(registry_record.offset, plugin_size_diff)?;

    plugin_registry.save(account, new_registry_offset as usize)?;
    new_plugin.save(account, registry_record.offset)?;

    Ok(())
}
