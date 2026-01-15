use borsh::{BorshDeserialize, BorshSerialize};
use pinocchio::{error::ProgramError, AccountView, ProgramResult};

use crate::{
    error::MplCoreError,
    plugins::{ExternalPluginAdapter, HookableLifecycleEvent, Plugin, PluginType},
    state::{AssetV1, Authority, CollectionV1, CompressionProof, Key, SolanaAccount, Wrappable},
    utils::{
        assert_signer, compress_into_account_space, load_key,
        rebuild_account_state_from_proof_data, resolve_authority, to_optional_account,
        validate_asset_permissions, verify_proof,
    },
};

#[repr(C)]
#[derive(BorshSerialize, BorshDeserialize, PartialEq, Eq, Debug, Clone)]
pub struct TransferV1Args {
    compression_proof: Option<CompressionProof>,
}

pub(crate) fn transfer(accounts: &[AccountView], args: TransferV1Args) -> ProgramResult {
    // Accounts.
    let [asset_view, collection_view, payer_view, authority_view, new_owner_view, system_program, log_wrapper, _remaining_accounts @ ..] =
        accounts
    else {
        return Err(ProgramError::NotEnoughAccountKeys);
    };

    let collection_view = to_optional_account(collection_view);
    let authority_view = to_optional_account(authority_view);
    let system_program = to_optional_account(system_program);
    let log_wrapper = to_optional_account(log_wrapper);

    // Guards.
    assert_signer(payer_view)?;
    let authority = resolve_authority(payer_view, authority_view)?;

    if let Some(system_program) = system_program {
        if system_program.address() != &pinocchio_system::ID {
            return Err(MplCoreError::InvalidSystemProgram.into());
        }
    }

    if let Some(log_wrapper) = log_wrapper {
        if log_wrapper.address() != &crate::SPL_NOOP_ID {
            return Err(MplCoreError::InvalidLogWrapperProgram.into());
        }
    }

    let key = load_key(asset_view, 0)?;

    match key {
        Key::HashedAssetV1 => {
            let compression_proof = args
                .compression_proof
                .ok_or(MplCoreError::MissingCompressionProof)?;

            let _system_program = system_program.ok_or(MplCoreError::MissingSystemProgram)?;

            // Verify the proof and rebuild Asset struct in account space.
            let (mut asset, plugins) = verify_proof(asset_view, &compression_proof)?;

            // Set the new owner.
            asset.owner = *new_owner_view.address();

            // Use the data from the compression proof to rebuild the account.
            rebuild_account_state_from_proof_data(asset, plugins, asset_view, payer_view)?;

            // TODO Enable compressed transfer.
            solana_program_log::log("Error: Transferring compressed is currently not available");
            return Err(MplCoreError::NotAvailable.into());
        }
        Key::AssetV1 => (),
        _ => return Err(MplCoreError::IncorrectAccount.into()),
    }

    // Validate asset permissions.
    let (mut asset, plugin_header, plugin_registry) = validate_asset_permissions(
        accounts,
        authority,
        asset_view,
        collection_view,
        Some(new_owner_view),
        None,
        None,
        None,
        None,
        None,
        AssetV1::check_transfer,
        CollectionV1::check_transfer,
        PluginType::check_transfer,
        AssetV1::validate_transfer,
        CollectionV1::validate_transfer,
        Plugin::validate_transfer,
        Some(ExternalPluginAdapter::validate_transfer),
        Some(HookableLifecycleEvent::Transfer),
    )?;

    // Reset every owner-managed plugin in the registry.
    if let (Some(plugin_header), Some(mut plugin_registry)) =
        (plugin_header, plugin_registry.clone())
    {
        plugin_registry.registry.iter_mut().for_each(|record| {
            if record.plugin_type.manager() == Authority::Owner {
                record.authority = Authority::Owner;
            }
        });

        // Save the plugin registry.
        plugin_registry.save(asset_view, plugin_header.plugin_registry_offset)?;
    }

    // Set the new owner.
    asset.owner = *new_owner_view.address();

    // Reserialize the account into correct format.
    match key {
        Key::HashedAssetV1 => {
            let _system_program = system_program.ok_or(MplCoreError::MissingSystemProgram)?;

            // Compress the asset and plugin registry into account space.
            let compression_proof =
                compress_into_account_space(asset, plugin_registry, asset_view, payer_view)?;

            // Send the spl-noop event for indexing the compressed asset.
            compression_proof.wrap()
        }
        Key::AssetV1 => {
            // Increment sequence number only if it is `Some(_)`.
            asset.seq = asset.seq.map(|seq| seq.saturating_add(1));
            asset.save(asset_view, 0)
        }
        _ => unreachable!(),
    }
}
