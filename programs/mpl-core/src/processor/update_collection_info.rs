use borsh::{BorshDeserialize, BorshSerialize};
use pinocchio::{address::address, error::ProgramError, AccountView, Address, ProgramResult};

use crate::{
    error::MplCoreError,
    state::{CollectionV1, SolanaAccount},
    utils::{assert_signer, fetch_core_data},
};

pub const BUBBLEGUM_SIGNER: Address = address!("CbNY3JiXdXNE9tPNEk1aRZVEkWdj2v7kfJLNQwZZgpXk");

#[repr(C)]
#[derive(BorshSerialize, BorshDeserialize, PartialEq, Eq, Debug, Clone)]
pub(crate) enum UpdateType {
    /// Update collection details due to minting assets to collection.
    Mint,
    /// Update collection details due to adding assets to collection.
    Add,
    /// Update collection details due to removing assets from collection.
    Remove,
}

#[repr(C)]
#[derive(BorshSerialize, BorshDeserialize, PartialEq, Eq, Debug, Clone)]
pub(crate) struct UpdateCollectionInfoV1Args {
    update_type: UpdateType,
    amount: u32,
}

pub(crate) fn update_collection_info(
    accounts: &[AccountView],
    args: UpdateCollectionInfoV1Args,
) -> ProgramResult {
    // Accounts.
    let [collection_view, bubblegum_signer, _remaining_accounts @ ..] = accounts else {
        return Err(ProgramError::NotEnoughAccountKeys);
    };

    // Guards.
    assert_signer(bubblegum_signer)?;

    // This instruction can only be called by the Bubblegum program.
    if *bubblegum_signer.address() != BUBBLEGUM_SIGNER {
        return Err(MplCoreError::InvalidAuthority.into());
    }

    let (mut collection, _, _) = fetch_core_data::<CollectionV1>(collection_view)?;

    match args.update_type {
        UpdateType::Mint => {
            collection.num_minted = collection.num_minted.saturating_add(args.amount);
            collection.current_size = collection.current_size.saturating_add(args.amount);
        }
        UpdateType::Add => {
            collection.current_size = collection.current_size.saturating_add(args.amount);
        }
        UpdateType::Remove => {
            collection.current_size = collection.current_size.saturating_sub(args.amount);
        }
    }

    collection.save(collection_view, 0)?;

    Ok(())
}
