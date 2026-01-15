use borsh::{BorshDeserialize, BorshSerialize};
use pinocchio::{error::ProgramError, AccountView, ProgramResult};

use crate::{
    error::MplCoreError,
    plugins::{
        create_meta_idempotent, initialize_external_plugin_adapter, ExternalPluginAdapter,
        ExternalPluginAdapterInitInfo, Plugin, PluginType, PluginValidationContext,
        ValidationResult,
    },
    state::{AssetV1, Authority, CollectionV1, DataBlob, Key, SolanaAccount},
    utils::{
        assert_signer, load_key, resolve_authority, to_optional_account,
        validate_asset_permissions, validate_collection_permissions,
    },
};

#[repr(C)]
#[derive(BorshSerialize, BorshDeserialize, PartialEq, Eq, Debug, Clone)]
pub(crate) struct AddExternalPluginAdapterV1Args {
    /// External plugin adapter initialization info.
    pub init_info: ExternalPluginAdapterInitInfo,
}

pub(crate) fn add_external_plugin_adapter(
    accounts: &[AccountView],
    args: AddExternalPluginAdapterV1Args,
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
        solana_program_log::log("Error: Adding plugin to compressed is not available");
        return Err(MplCoreError::NotAvailable.into());
    }

    // TODO: This should be handled in the validate call.
    match args.init_info {
        ExternalPluginAdapterInitInfo::LinkedLifecycleHook(_)
        | ExternalPluginAdapterInitInfo::LinkedAppData(_) => {
            return Err(MplCoreError::InvalidPluginAdapterTarget.into())
        }
        ExternalPluginAdapterInitInfo::DataSection(_) => {
            return Err(MplCoreError::CannotAddDataSection.into())
        }
        _ => (),
    }

    let external_plugin_adapter = ExternalPluginAdapter::from(&args.init_info);
    let external_plugin_adapter_authority = match &args.init_info {
        ExternalPluginAdapterInitInfo::LifecycleHook(lifecycle_hook) => {
            lifecycle_hook.init_plugin_authority
        }
        ExternalPluginAdapterInitInfo::Oracle(oracle) => oracle.init_plugin_authority,
        ExternalPluginAdapterInitInfo::AppData(app_data) => app_data.init_plugin_authority,
        ExternalPluginAdapterInitInfo::LinkedLifecycleHook(lifecycle_hook) => {
            lifecycle_hook.init_plugin_authority
        }
        ExternalPluginAdapterInitInfo::LinkedAppData(app_data) => app_data.init_plugin_authority,
        ExternalPluginAdapterInitInfo::DataSection(_) => unreachable!(),
    }
    .unwrap_or(Authority::UpdateAuthority);
    let validation_ctx = PluginValidationContext {
        accounts,
        asset_view: Some(asset_view),
        collection_view,
        self_authority: &Authority::UpdateAuthority,
        authority_view: authority,
        resolved_authorities: None,
        new_owner: None,
        new_asset_authority: None,
        new_collection_authority: None,
        target_plugin: None,
        target_plugin_authority: None,
        target_external_plugin: Some(&external_plugin_adapter),
        target_external_plugin_authority: Some(&external_plugin_adapter_authority),
    };

    if ExternalPluginAdapter::validate_add_external_plugin_adapter(
        &external_plugin_adapter,
        &validation_ctx,
    )? == ValidationResult::Rejected
    {
        return Err(MplCoreError::InvalidAuthority.into());
    }

    // Validate asset permissions.
    // Validate asset permissions.
    let (mut asset, _, _) = validate_asset_permissions(
        accounts,
        authority,
        asset_view,
        collection_view,
        None,
        None,
        None,
        None,
        Some(&external_plugin_adapter),
        Some(&external_plugin_adapter_authority),
        AssetV1::check_add_external_plugin_adapter,
        CollectionV1::check_add_external_plugin_adapter,
        PluginType::check_add_external_plugin_adapter,
        AssetV1::validate_add_external_plugin_adapter,
        CollectionV1::validate_add_external_plugin_adapter,
        Plugin::validate_add_external_plugin_adapter,
        None,
        None,
    )?;

    // Increment sequence number and save only if it is `Some(_)`.
    asset.increment_seq_and_save(asset_view)?;

    process_add_external_plugin_adapter::<AssetV1>(asset_view, payer_view, &args.init_info)
}

#[repr(C)]
#[derive(BorshSerialize, BorshDeserialize, PartialEq, Eq, Debug, Clone)]
pub(crate) struct AddCollectionExternalPluginAdapterV1Args {
    /// External plugin adapter initialization info.
    pub init_info: ExternalPluginAdapterInitInfo,
}

pub(crate) fn add_collection_external_plugin_adapter(
    accounts: &[AccountView],
    args: AddCollectionExternalPluginAdapterV1Args,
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

    if let ExternalPluginAdapterInitInfo::DataSection(_) = args.init_info {
        return Err(MplCoreError::CannotAddDataSection.into());
    }

    let external_plugin_adapter = ExternalPluginAdapter::from(&args.init_info);
    let external_plugin_adapter_authority = match &args.init_info {
        ExternalPluginAdapterInitInfo::LifecycleHook(lifecycle_hook) => {
            lifecycle_hook.init_plugin_authority
        }
        ExternalPluginAdapterInitInfo::Oracle(oracle) => oracle.init_plugin_authority,
        ExternalPluginAdapterInitInfo::AppData(app_data) => app_data.init_plugin_authority,
        ExternalPluginAdapterInitInfo::LinkedLifecycleHook(lifecycle_hook) => {
            lifecycle_hook.init_plugin_authority
        }
        ExternalPluginAdapterInitInfo::LinkedAppData(app_data) => app_data.init_plugin_authority,
        ExternalPluginAdapterInitInfo::DataSection(_) => unreachable!(),
    }
    .unwrap_or(Authority::UpdateAuthority);
    let validation_ctx = PluginValidationContext {
        accounts,
        asset_view: None,
        collection_view: Some(collection_view),
        self_authority: &Authority::UpdateAuthority,
        authority_view: authority,
        resolved_authorities: None,
        new_owner: None,
        new_asset_authority: None,
        new_collection_authority: None,
        target_plugin: None,
        target_plugin_authority: None,
        target_external_plugin: Some(&external_plugin_adapter),
        target_external_plugin_authority: Some(&external_plugin_adapter_authority),
    };

    if ExternalPluginAdapter::validate_add_external_plugin_adapter(
        &external_plugin_adapter,
        &validation_ctx,
    )? == ValidationResult::Rejected
    {
        return Err(MplCoreError::InvalidAuthority.into());
    }

    let external_plugin_adapter = ExternalPluginAdapter::from(&args.init_info);

    // Validate collection permissions.
    let _ = validate_collection_permissions(
        accounts,
        authority,
        collection_view,
        None,
        None,
        None,
        Some(&external_plugin_adapter),
        Some(&external_plugin_adapter_authority),
        CollectionV1::check_add_external_plugin_adapter,
        PluginType::check_add_external_plugin_adapter,
        CollectionV1::validate_add_external_plugin_adapter,
        Plugin::validate_add_external_plugin_adapter,
        None,
        None,
    )?;

    process_add_external_plugin_adapter::<CollectionV1>(
        collection_view,
        payer_view,
        &args.init_info,
    )
}

fn process_add_external_plugin_adapter<T: DataBlob + SolanaAccount>(
    account: &AccountView,
    payer: &AccountView,
    init_info: &ExternalPluginAdapterInitInfo,
) -> ProgramResult {
    let (_, header_offset, mut plugin_header, mut plugin_registry) =
        create_meta_idempotent::<T>(account, payer)?;
    initialize_external_plugin_adapter::<T>(
        init_info,
        header_offset,
        &mut plugin_header,
        &mut plugin_registry,
        account,
        payer,
        None,
    )?;
    Ok(())
}
