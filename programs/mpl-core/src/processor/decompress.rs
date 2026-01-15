use borsh::{BorshDeserialize, BorshSerialize};
use pinocchio::{error::ProgramError, AccountView, ProgramResult};

use crate::{
    error::MplCoreError,
    plugins::{Plugin, PluginType},
    state::{AssetV1, CollectionV1, CompressionProof, Key},
    utils::{
        assert_signer, load_key, rebuild_account_state_from_proof_data, resolve_authority,
        to_optional_account, validate_asset_permissions, verify_proof,
    },
};

#[repr(C)]
#[derive(BorshSerialize, BorshDeserialize, PartialEq, Eq, Debug, Clone)]
pub struct DecompressV1Args {
    compression_proof: CompressionProof,
}

pub(crate) fn decompress(accounts: &[AccountView], args: DecompressV1Args) -> ProgramResult {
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

    if *system_program.address() != pinocchio_system::ID {
        return Err(MplCoreError::InvalidSystemProgram.into());
    }

    if let Some(log_wrapper) = log_wrapper {
        if log_wrapper.address() != &crate::SPL_NOOP_ID {
            return Err(MplCoreError::InvalidLogWrapperProgram.into());
        }
    }

    match load_key(asset_view, 0)? {
        Key::HashedAssetV1 => {
            // Verify the proof and rebuild `Asset`` struct in account space.
            let (mut asset, plugins) = verify_proof(asset_view, &args.compression_proof)?;

            // Increment sequence number.  Note `Asset`` will always be `Some(_)`` here
            // after rebuilding from a compression proof.
            asset.seq = asset.seq.map(|seq| seq.saturating_add(1));

            // Use the data from the compression proof to rebuild the account.
            rebuild_account_state_from_proof_data(asset, plugins, asset_view, payer_view)?;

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
                AssetV1::check_decompress,
                CollectionV1::check_decompress,
                PluginType::check_decompress,
                AssetV1::validate_decompress,
                CollectionV1::validate_decompress,
                Plugin::validate_decompress,
                None,
                None,
            )?;

            // TODO Enable compression.
            solana_program_log::log("Error: Decompression currently not available");
            Err(MplCoreError::NotAvailable.into())
        }
        Key::AssetV1 => Err(MplCoreError::AlreadyDecompressed.into()),
        _ => Err(MplCoreError::IncorrectAccount.into()),
    }
}
