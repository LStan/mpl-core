use borsh::{BorshDeserialize, BorshSerialize};
use pinocchio::{error::ProgramError, AccountView, ProgramResult};
use solana_program_memory::sol_memmove;

use crate::{
    error::MplCoreError,
    plugins::{fetch_wrapped_plugin, Plugin, PluginHeaderV1, PluginRegistryV1, PluginType},
    state::{AssetV1, CollectionV1, DataBlob, Key, SolanaAccount},
    utils::{
        assert_signer, load_key, resize_or_reallocate_account, resolve_authority,
        to_optional_account, validate_asset_permissions, validate_collection_permissions,
    },
};

#[repr(C)]
#[derive(BorshSerialize, BorshDeserialize, PartialEq, Eq, Debug, Clone)]
pub(crate) struct UpdatePluginV1Args {
    pub plugin: Plugin,
}

pub(crate) fn update_plugin(accounts: &[AccountView], args: UpdatePluginV1Args) -> ProgramResult {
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
        solana_program_log::log("Error: Update plugin for compressed is not available");
        return Err(MplCoreError::NotAvailable.into());
    }

    let (target_plugin_authority, _) =
        fetch_wrapped_plugin::<AssetV1>(asset_view, None, PluginType::from(&args.plugin))?;

    let (mut asset, plugin_header, plugin_registry) = validate_asset_permissions(
        accounts,
        authority,
        asset_view,
        collection_view,
        None,
        None,
        Some(&args.plugin),
        Some(&target_plugin_authority),
        None,
        None,
        AssetV1::check_update_plugin,
        CollectionV1::check_update_plugin,
        PluginType::check_update_plugin,
        AssetV1::validate_update_plugin,
        CollectionV1::validate_update_plugin,
        Plugin::validate_update_plugin,
        None,
        None,
    )?;

    // Increment sequence number and save only if it is `Some(_)`.
    asset.increment_seq_and_save(asset_view)?;

    process_update_plugin(
        asset,
        args.plugin,
        plugin_header,
        plugin_registry,
        asset_view,
        payer_view,
    )
}

#[repr(C)]
#[derive(BorshSerialize, BorshDeserialize, PartialEq, Eq, Debug, Clone)]
pub(crate) struct UpdateCollectionPluginV1Args {
    pub plugin: Plugin,
}

pub(crate) fn update_collection_plugin(
    accounts: &[AccountView],
    args: UpdateCollectionPluginV1Args,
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

    let (target_plugin_authority, _) = fetch_wrapped_plugin::<CollectionV1>(
        collection_view,
        None,
        PluginType::from(&args.plugin),
    )?;

    // Validate collection permissions.
    let (collection, plugin_header, plugin_registry) = validate_collection_permissions(
        accounts,
        authority,
        collection_view,
        None,
        Some(&args.plugin),
        Some(&target_plugin_authority),
        None,
        None,
        CollectionV1::check_update_plugin,
        PluginType::check_update_plugin,
        CollectionV1::validate_update_plugin,
        Plugin::validate_update_plugin,
        None,
        None,
    )?;

    process_update_plugin(
        collection,
        args.plugin,
        plugin_header,
        plugin_registry,
        collection_view,
        payer_view,
    )
}

fn process_update_plugin<T: DataBlob + SolanaAccount>(
    core: T,
    new_plugin: Plugin,
    plugin_header: Option<PluginHeaderV1>,
    plugin_registry: Option<PluginRegistryV1>,
    account: &AccountView,
    payer: &AccountView,
) -> ProgramResult {
    let mut plugin_registry = plugin_registry.ok_or(MplCoreError::PluginsNotInitialized)?;
    let mut plugin_header = plugin_header.ok_or(MplCoreError::PluginsNotInitialized)?;

    let plugin_registry_clone = plugin_registry.clone();
    let plugin_type: PluginType = (&new_plugin).into();
    let registry_record = plugin_registry_clone
        .registry
        .iter()
        .find(|record| record.plugin_type == plugin_type)
        .ok_or(MplCoreError::PluginNotFound)?;

    let plugin = Plugin::load(account, registry_record.offset)?;
    let plugin_data = borsh::to_vec(&plugin)?;
    let new_plugin_data = borsh::to_vec(&new_plugin)?;

    // The difference in size between the new and old account which is used to calculate the new size of the account.
    let plugin_size = plugin_data.len() as isize;
    let size_diff = (new_plugin_data.len() as isize)
        .checked_sub(plugin_size)
        .ok_or(MplCoreError::NumericalOverflow)?;

    // The new size of the account.
    let new_size = (account.data_len() as isize)
        .checked_add(size_diff)
        .ok_or(MplCoreError::NumericalOverflow)?;

    // The new offset of the plugin registry is the old offset plus the size difference.
    let registry_offset = plugin_header.plugin_registry_offset;
    let new_registry_offset = (registry_offset as isize)
        .checked_add(size_diff)
        .ok_or(MplCoreError::NumericalOverflow)?;
    plugin_header.plugin_registry_offset = new_registry_offset as usize;

    // The offset of the first plugin is the plugin offset plus the size of the plugin.
    let next_plugin_offset = (registry_record.offset as isize)
        .checked_add(plugin_size)
        .ok_or(MplCoreError::NumericalOverflow)?;

    let new_next_plugin_offset = next_plugin_offset
        .checked_add(size_diff)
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
            registry_offset - (next_plugin_offset as usize),
        );
    }

    plugin_header.save(account, core.len())?;

    plugin_registry.bump_offsets(registry_record.offset, size_diff)?;

    plugin_registry.save(account, new_registry_offset as usize)?;
    new_plugin.save(account, registry_record.offset)?;

    Ok(())
}
