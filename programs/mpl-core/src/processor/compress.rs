use borsh::{BorshDeserialize, BorshSerialize};
use pinocchio::{error::ProgramError, AccountView, ProgramResult};

use crate::{
    error::MplCoreError,
    plugins::{Plugin, PluginType},
    state::{AssetV1, CollectionV1, Key, Wrappable},
    utils::{
        assert_signer, compress_into_account_space, fetch_core_data, load_key, resolve_authority,
        to_optional_account, validate_asset_permissions,
    },
};

#[repr(C)]
#[derive(BorshSerialize, BorshDeserialize, PartialEq, Eq, Debug, Clone)]
pub struct CompressV1Args {}

pub(crate) fn compress(accounts: &[AccountView], _args: CompressV1Args) -> ProgramResult {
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

    match load_key(asset_view, 0)? {
        Key::AssetV1 => {
            let (asset, _, plugin_registry) = fetch_core_data::<AssetV1>(asset_view)?;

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
                AssetV1::check_compress,
                CollectionV1::check_compress,
                PluginType::check_compress,
                AssetV1::validate_compress,
                CollectionV1::validate_compress,
                Plugin::validate_compress,
                None,
                None,
            )?;

            // Compress the asset and plugin registry into account space.
            let compression_proof =
                compress_into_account_space(asset, plugin_registry, asset_view, payer_view)?;

            // Send the spl-noop event for indexing the compressed asset.
            compression_proof.wrap()?;

            // TODO Enable compression.
            solana_program_log::log("Error: Compression currently not available");
            Err(MplCoreError::NotAvailable.into())
        }
        Key::HashedAssetV1 => Err(MplCoreError::AlreadyCompressed.into()),
        _ => Err(MplCoreError::IncorrectAccount.into()),
    }
}
