use borsh::{BorshDeserialize, BorshSerialize};

use pinocchio::{error::ProgramError, AccountView, ProgramResult};

use crate::{
    error::MplCoreError,
    plugins::{ExternalPluginAdapter, HookableLifecycleEvent, Plugin, PluginType},
    state::{AssetV1, CollectionV1, CompressionProof, Key, SolanaAccount, Wrappable},
    utils::{
        assert_signer, close_program_account, load_key, rebuild_account_state_from_proof_data,
        resolve_authority, to_optional_account, validate_asset_permissions, verify_proof,
    },
};

#[derive(BorshSerialize, BorshDeserialize, PartialEq, Eq, Debug, Clone)]
pub(crate) struct BurnV1Args {
    compression_proof: Option<CompressionProof>,
}

pub(crate) fn burn(accounts: &[AccountView], args: BurnV1Args) -> ProgramResult {
    // Accounts.
    let [asset_view, collection_view, payer_view, authority_view, system_program, log_wrapper, _remaining_accounts @ ..] =
        accounts
    else {
        return Err(ProgramError::NotEnoughAccountKeys);
    };

    let collection_view = to_optional_account(collection_view);
    let authority_view = to_optional_account(authority_view);
    let system_program = to_optional_account(system_program);
    let log_wrapper = to_optional_account(log_wrapper);

    let collection = if let Some(collection) = collection_view {
        Some(CollectionV1::load(collection, 0)?)
    } else {
        None
    };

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

    match load_key(asset_view, 0)? {
        Key::HashedAssetV1 => {
            let mut compression_proof = args
                .compression_proof
                .ok_or(MplCoreError::MissingCompressionProof)?;

            let _system_program = system_program.ok_or(MplCoreError::MissingSystemProgram)?;

            // Verify the proof and rebuild Asset struct in account space.
            let (asset, plugins) = verify_proof(asset_view, &compression_proof)?;

            // Use the data from the compression proof to rebuild the account.  Only needed for validation.
            rebuild_account_state_from_proof_data(asset, plugins, asset_view, payer_view)?;

            // Increment sequence number for the spl-noop event.  Note we don't care about the
            // sequence number in account state because we are closing the account later in this
            // instruction.
            compression_proof.seq = compression_proof.seq.saturating_add(1);

            // Send the spl-noop event for indexing the compressed asset.
            compression_proof.wrap()?;

            // TODO Enable compressed burn.
            solana_program_log::log("Error: Burning compressed is currently not available");
            return Err(MplCoreError::NotAvailable.into());
        }
        Key::AssetV1 => (),
        _ => return Err(MplCoreError::IncorrectAccount.into()),
    }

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
        AssetV1::check_burn,
        CollectionV1::check_burn,
        PluginType::check_burn,
        AssetV1::validate_burn,
        CollectionV1::validate_burn,
        Plugin::validate_burn,
        Some(ExternalPluginAdapter::validate_burn),
        Some(HookableLifecycleEvent::Burn),
    )?;

    process_burn(asset_view, payer_view)?;
    if let Some(mut collection) = collection {
        collection.decrement_size()?;
        collection.save(collection_view.unwrap(), 0)?;
    };
    Ok(())
}

#[derive(BorshSerialize, BorshDeserialize, PartialEq, Eq, Debug, Clone)]
pub(crate) struct BurnCollectionV1Args {
    compression_proof: Option<CompressionProof>,
}

pub(crate) fn burn_collection(
    accounts: &[AccountView],
    _args: BurnCollectionV1Args,
) -> ProgramResult {
    // Accounts.
    let [collection_view, payer_view, authority_view, log_wrapper, _remaining_accounts @ ..] =
        accounts
    else {
        return Err(ProgramError::NotEnoughAccountKeys);
    };

    let authority_view = to_optional_account(authority_view);
    let log_wrapper = to_optional_account(log_wrapper);

    // Guards.
    assert_signer(payer_view)?;
    let authority = resolve_authority(payer_view, authority_view)?;

    if let Some(log_wrapper) = log_wrapper {
        if log_wrapper.address() != &crate::SPL_NOOP_ID {
            return Err(MplCoreError::InvalidLogWrapperProgram.into());
        }
    }

    let collection = CollectionV1::load(collection_view, 0)?;
    if collection.current_size > 0 {
        return Err(MplCoreError::CollectionMustBeEmpty.into());
    }

    // If the update authority is the one burning the collection, and the collection is empty, then it can be burned.
    if authority.address() != &collection.update_authority {
        return Err(MplCoreError::InvalidAuthority.into());
    }

    process_burn(collection_view, payer_view)
}

fn process_burn(core_view: &AccountView, authority: &AccountView) -> ProgramResult {
    close_program_account(core_view, authority)
}
