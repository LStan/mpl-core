use borsh::{BorshDeserialize, BorshSerialize};
use pinocchio::{
    error::ProgramError,
    sysvars::{rent::Rent, Sysvar},
    AccountView, ProgramResult,
};
use pinocchio_system::instructions::CreateAccount;
use solana_program_memory::sol_memcpy;

use crate::{
    error::MplCoreError,
    plugins::{
        create_meta_idempotent, create_plugin_meta, initialize_external_plugin_adapter,
        initialize_plugin, CheckResult, ExternalCheckResultBits, ExternalPluginAdapter,
        ExternalPluginAdapterInitInfo, HookableLifecycleEvent, Plugin, PluginAuthorityPair,
        PluginType, PluginValidationContext, ValidationResult,
    },
    state::{
        get_create_fee, AssetV1, Authority, CollectionV1, DataState, SolanaAccount, UpdateAuthority,
    },
    utils::{assert_signer, resolve_authority, to_optional_account, validate_asset_permissions},
};

#[repr(C)]
#[derive(BorshSerialize, BorshDeserialize, PartialEq, Eq, Debug, Clone)]
pub(crate) struct CreateV1Args {
    pub(crate) data_state: DataState,
    pub(crate) name: String,
    pub(crate) uri: String,
    pub(crate) plugins: Option<Vec<PluginAuthorityPair>>,
}

#[repr(C)]
#[derive(BorshSerialize, BorshDeserialize, PartialEq, Eq, Debug, Clone)]
pub(crate) struct CreateV2Args {
    pub(crate) data_state: DataState,
    pub(crate) name: String,
    pub(crate) uri: String,
    pub(crate) plugins: Option<Vec<PluginAuthorityPair>>,
    pub(crate) external_plugin_adapters: Option<Vec<ExternalPluginAdapterInitInfo>>,
}

impl From<CreateV1Args> for CreateV2Args {
    fn from(item: CreateV1Args) -> Self {
        CreateV2Args {
            data_state: item.data_state,
            name: item.name,
            uri: item.uri,
            plugins: item.plugins,
            external_plugin_adapters: None,
        }
    }
}

pub(crate) fn create_v1(accounts: &[AccountView], args: CreateV1Args) -> ProgramResult {
    process_create(accounts, CreateV2Args::from(args))
}
pub(crate) fn create_v2(accounts: &[AccountView], args: CreateV2Args) -> ProgramResult {
    process_create(accounts, args)
}

pub(crate) fn process_create(accounts: &[AccountView], args: CreateV2Args) -> ProgramResult {
    // Accounts.
    let [asset_view, collection_view, authority_view, payer_view, owner_view, update_authority_view, system_program, log_wrapper, _remaining_accounts @ ..] =
        accounts
    else {
        return Err(ProgramError::NotEnoughAccountKeys);
    };

    let collection_view = to_optional_account(collection_view);
    let authority_view = to_optional_account(authority_view);
    let owner_view = to_optional_account(owner_view);
    let update_authority_view = to_optional_account(update_authority_view);
    let log_wrapper = to_optional_account(log_wrapper);

    let rent = Rent::get()?;

    // Guards.
    assert_signer(asset_view)?;
    assert_signer(payer_view)?;
    let authority = resolve_authority(payer_view, authority_view)?;

    if *system_program.address() != pinocchio_system::ID {
        return Err(MplCoreError::InvalidSystemProgram.into());
    }

    if let Some(log_wrapper) = log_wrapper {
        if log_wrapper.address() != &crate::SPL_NOOP_ID {
            return Err(MplCoreError::InvalidLogWrapperProgram.into());
        }
    }

    if update_authority_view.is_some() && collection_view.is_some() {
        return Err(MplCoreError::ConflictingAuthority.into());
    }

    let (update_authority, collection) = match collection_view {
        Some(collection) => (
            UpdateAuthority::Collection(*collection.address()),
            Some(CollectionV1::load(collection, 0)?),
        ),
        None => (
            UpdateAuthority::Address(*update_authority_view.unwrap_or(payer_view).address()),
            None,
        ),
    };

    let new_asset = AssetV1::new(
        *owner_view
            .unwrap_or(update_authority_view.unwrap_or(payer_view))
            .address(),
        update_authority,
        args.name.clone(),
        args.uri.clone(),
    );

    let serialized_data = borsh::to_vec(&new_asset)?;

    let serialized_data = match args.data_state {
        DataState::AccountState => serialized_data,
        DataState::LedgerState => {
            // TODO: Implement minting compressed.
            solana_program_log::log("Error: Minting compressed is currently not available");
            return Err(MplCoreError::NotAvailable.into());
        }
    };

    let lamports = rent.try_minimum_balance(serialized_data.len())? + get_create_fee()?;

    // CPI to the System Program.
    CreateAccount {
        from: payer_view,
        to: asset_view,
        lamports,
        space: serialized_data.len() as u64,
        owner: &crate::ID,
    }
    .invoke()?;

    // SAFETY: We just created the account with the correct size.
    unsafe {
        sol_memcpy(
            &mut asset_view.try_borrow_mut()?,
            &serialized_data,
            serialized_data.len(),
        );
    }

    if args.data_state == DataState::AccountState {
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
            None,
            None,
            AssetV1::check_create,
            CollectionV1::check_create,
            PluginType::check_create,
            AssetV1::validate_create,
            CollectionV1::validate_create,
            Plugin::validate_create,
            Some(ExternalPluginAdapter::validate_create),
            Some(HookableLifecycleEvent::Create),
        )?;

        // Validate permissions for the created asset.
        let mut approved = true;
        let mut force_approved = false;

        if let Some(plugins) = args.plugins {
            if !plugins.is_empty() {
                let (header_offset, mut plugin_header, mut plugin_registry) =
                    create_plugin_meta::<AssetV1>(&new_asset, asset_view, payer_view)?;
                for plugin in &plugins {
                    // TODO move into plugin validation when asset/collection is part of validation context
                    let plugin_type = PluginType::from(&plugin.plugin);
                    if plugin_type == PluginType::MasterEdition
                        || plugin_type == PluginType::BubblegumV2
                    {
                        return Err(MplCoreError::InvalidPlugin.into());
                    }
                    if PluginType::check_create(&PluginType::from(&plugin.plugin))
                        != CheckResult::None
                    {
                        let validation_ctx = PluginValidationContext {
                            accounts,
                            asset_view: Some(asset_view),
                            collection_view,
                            self_authority: &plugin.authority.unwrap_or(plugin.plugin.manager()),
                            authority_view: authority,
                            resolved_authorities: None,
                            new_owner: None,
                            new_asset_authority: None,
                            new_collection_authority: None,
                            target_plugin: None,
                            target_plugin_authority: None,
                            target_external_plugin: None,
                            target_external_plugin_authority: None,
                        };
                        match Plugin::validate_create(&plugin.plugin, &validation_ctx)? {
                            ValidationResult::Rejected => approved = false,
                            ValidationResult::ForceApproved => force_approved = true,
                            _ => (),
                        };
                    }
                    initialize_plugin::<AssetV1>(
                        &plugin.plugin,
                        &plugin.authority.unwrap_or(plugin.plugin.manager()),
                        header_offset,
                        &mut plugin_header,
                        &mut plugin_registry,
                        asset_view,
                        payer_view,
                    )?;
                }
            }
        }

        if let Some(plugins) = args.external_plugin_adapters {
            if !plugins.is_empty() {
                let (_, header_offset, mut plugin_header, mut plugin_registry) =
                    create_meta_idempotent::<AssetV1>(asset_view, payer_view)?;
                for plugin_init_info in &plugins {
                    let external_check_result_bits = ExternalCheckResultBits::from(
                        ExternalPluginAdapter::check_create(plugin_init_info),
                    );

                    // TODO: This should be handled in the validate call.
                    match plugin_init_info {
                        ExternalPluginAdapterInitInfo::LinkedLifecycleHook(_)
                        | ExternalPluginAdapterInitInfo::LinkedAppData(_) => {
                            return Err(MplCoreError::InvalidPluginAdapterTarget.into())
                        }
                        ExternalPluginAdapterInitInfo::DataSection(_) => {
                            return Err(MplCoreError::CannotAddDataSection.into())
                        }
                        _ => (),
                    }

                    if external_check_result_bits.can_reject() {
                        let validation_ctx = PluginValidationContext {
                            accounts,
                            asset_view: Some(asset_view),
                            collection_view,
                            // External plugin adapters are always managed by the update authority.
                            self_authority: &Authority::UpdateAuthority,
                            authority_view: authority,
                            resolved_authorities: None,
                            new_owner: None,
                            new_asset_authority: None,
                            new_collection_authority: None,
                            target_plugin: None,
                            target_plugin_authority: None,
                            target_external_plugin: None,
                            target_external_plugin_authority: None,
                        };
                        if ExternalPluginAdapter::validate_create(
                            &ExternalPluginAdapter::from(plugin_init_info),
                            &validation_ctx,
                        )? == ValidationResult::Rejected
                        {
                            approved = false;
                        }
                    }
                    initialize_external_plugin_adapter::<AssetV1>(
                        plugin_init_info,
                        header_offset,
                        &mut plugin_header,
                        &mut plugin_registry,
                        asset_view,
                        payer_view,
                        None,
                    )?;
                }
            }
        }

        if !(approved || force_approved) {
            return Err(MplCoreError::InvalidAuthority.into());
        }
    }

    if let Some(mut collection) = collection {
        collection.increment_minted()?;
        collection.increment_size()?;
        collection.save(collection_view.unwrap(), 0)?;
    };

    Ok(())
}
