use borsh::{BorshDeserialize, BorshSerialize};
use pinocchio::{
    error::ProgramError,
    sysvars::{rent::Rent, Sysvar},
    AccountView, ProgramResult,
};
use pinocchio_system::instructions::CreateAccount;
use solana_program_memory::sol_memcpy;
use std::collections::HashSet;

use crate::{
    error::MplCoreError,
    plugins::{
        create_meta_idempotent, create_plugin_meta, initialize_external_plugin_adapter,
        initialize_plugin, BubblegumV2, CheckResult, ExternalPluginAdapterInitInfo, Plugin,
        PluginAuthorityPair, PluginType, PluginValidationContext, ValidationResult,
    },
    state::{Authority, CollectionV1, Key},
    utils::{assert_signer, to_optional_account},
};

#[repr(C)]
#[derive(BorshSerialize, BorshDeserialize, PartialEq, Eq, Debug, Clone)]
pub(crate) struct CreateCollectionV1Args {
    pub(crate) name: String,
    pub(crate) uri: String,
    pub(crate) plugins: Option<Vec<PluginAuthorityPair>>,
}

#[repr(C)]
#[derive(BorshSerialize, BorshDeserialize, PartialEq, Eq, Debug, Clone)]
pub(crate) struct CreateCollectionV2Args {
    pub(crate) name: String,
    pub(crate) uri: String,
    pub(crate) plugins: Option<Vec<PluginAuthorityPair>>,
    pub(crate) external_plugin_adapters: Option<Vec<ExternalPluginAdapterInitInfo>>,
}

impl From<CreateCollectionV1Args> for CreateCollectionV2Args {
    fn from(item: CreateCollectionV1Args) -> Self {
        CreateCollectionV2Args {
            name: item.name,
            uri: item.uri,
            plugins: item.plugins,
            external_plugin_adapters: None,
        }
    }
}

pub(crate) fn create_collection_v1(
    accounts: &[AccountView],
    args: CreateCollectionV1Args,
) -> ProgramResult {
    process_create_collection(accounts, CreateCollectionV2Args::from(args))
}
pub(crate) fn create_collection_v2(
    accounts: &[AccountView],
    args: CreateCollectionV2Args,
) -> ProgramResult {
    process_create_collection(accounts, args)
}

pub(crate) fn process_create_collection(
    accounts: &[AccountView],
    args: CreateCollectionV2Args,
) -> ProgramResult {
    // Accounts.
    let [collection_view, update_authority_view, payer_view, system_program, _remaining_accounts @ ..] =
        accounts
    else {
        return Err(ProgramError::NotEnoughAccountKeys);
    };

    let update_authority_view = to_optional_account(update_authority_view);
    let rent = Rent::get()?;

    // Guards.
    assert_signer(collection_view)?;
    assert_signer(payer_view)?;
    let authority = update_authority_view.unwrap_or(payer_view);

    if *system_program.address() != pinocchio_system::ID {
        return Err(MplCoreError::InvalidSystemProgram.into());
    }

    let new_collection = CollectionV1 {
        key: Key::CollectionV1,
        update_authority: *authority.address(),
        name: args.name,
        uri: args.uri,
        num_minted: 0,
        current_size: 0,
    };

    let serialized_data = borsh::to_vec(&new_collection)?;

    let lamports = rent.try_minimum_balance(serialized_data.len())?;

    // CPI to the System Program.
    CreateAccount {
        from: payer_view,
        to: collection_view,
        lamports,
        space: serialized_data.len() as u64,
        owner: &crate::ID,
    }
    .invoke()?;

    // SAFETY: We just created the account with the correct size.
    unsafe {
        sol_memcpy(
            &mut collection_view.try_borrow_mut()?,
            &serialized_data,
            serialized_data.len(),
        );
    }

    let mut approved = true;
    let mut force_approved = false;
    let mut has_bubblegum_v2 = false;
    if let Some(plugins) = args.plugins {
        if !plugins.is_empty() {
            let (header_offset, mut plugin_header, mut plugin_registry) =
                create_plugin_meta::<CollectionV1>(&new_collection, collection_view, payer_view)?;

            // See if the new collection will have the Bubblegum V2 plugin.
            has_bubblegum_v2 = plugins
                .iter()
                .any(|p| PluginType::from(&p.plugin) == PluginType::BubblegumV2);

            // If the Bubblegum V2 plugin is present, only a limited set of other plugins is
            // allowed on the collection.
            let bubblegum_v2_allow_list: Option<HashSet<PluginType>> = if has_bubblegum_v2 {
                Some(BubblegumV2::ALLOW_LIST.iter().cloned().collect())
            } else {
                None
            };

            for plugin in &plugins {
                // Cannot have owner-managed plugins on collection.
                if plugin.plugin.manager() == Authority::Owner {
                    return Err(MplCoreError::InvalidAuthority.into());
                }

                // TODO move into plugin validation when asset/collection is part of validation context
                let plugin_type = PluginType::from(&plugin.plugin);
                if plugin_type == PluginType::Edition {
                    return Err(MplCoreError::InvalidPlugin.into());
                }

                // Validate against the Bubblegum V2 allow list.
                if let Some(allow_list) = &bubblegum_v2_allow_list {
                    if plugin_type != PluginType::BubblegumV2 && !allow_list.contains(&plugin_type)
                    {
                        return Err(MplCoreError::BlockedByBubblegumV2.into());
                    }
                }

                if PluginType::check_create(&plugin_type) != CheckResult::None {
                    let validation_ctx = PluginValidationContext {
                        accounts,
                        asset_view: None,
                        collection_view: Some(collection_view),
                        self_authority: &plugin.authority.unwrap_or(plugin.plugin.manager()),
                        authority_view: payer_view,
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

                // Bubblegum V2 plugin always has a fixed authority.
                let authority = if plugin_type == PluginType::BubblegumV2 {
                    if let Some(supplied) = &plugin.authority {
                        if supplied != &plugin.plugin.manager() {
                            return Err(MplCoreError::InvalidAuthority.into());
                        }
                    }
                    plugin.plugin.manager()
                } else {
                    plugin.authority.unwrap_or(plugin.plugin.manager())
                };

                initialize_plugin::<CollectionV1>(
                    &plugin.plugin,
                    &authority,
                    header_offset,
                    &mut plugin_header,
                    &mut plugin_registry,
                    collection_view,
                    payer_view,
                )?;
            }
        }
    }

    if let Some(plugins) = args.external_plugin_adapters {
        if !plugins.is_empty() {
            if has_bubblegum_v2 {
                return Err(MplCoreError::BlockedByBubblegumV2.into());
            }

            let (_, header_offset, mut plugin_header, mut plugin_registry) =
                create_meta_idempotent::<CollectionV1>(collection_view, payer_view)?;
            for plugin_init_info in &plugins {
                if let ExternalPluginAdapterInitInfo::DataSection(_) = plugin_init_info {
                    return Err(MplCoreError::CannotAddDataSection.into());
                }

                initialize_external_plugin_adapter::<CollectionV1>(
                    plugin_init_info,
                    header_offset,
                    &mut plugin_header,
                    &mut plugin_registry,
                    collection_view,
                    payer_view,
                    None,
                )?;
            }
        }
    }

    if !(approved || force_approved) {
        return Err(MplCoreError::InvalidAuthority.into());
    }

    Ok(())
}
