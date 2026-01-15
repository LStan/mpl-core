use borsh::{BorshDeserialize, BorshSerialize};
use pinocchio::Address;

/// An enum representing the types of accounts that can update data on an asset.
#[derive(Clone, BorshSerialize, BorshDeserialize, Debug, Eq, PartialEq)]
pub enum UpdateAuthority {
    /// No update authority, used for immutability.
    None,
    /// A standard address or PDA.
    Address(Address),
    /// Authority delegated to a collection.
    Collection(Address),
}

impl UpdateAuthority {
    /// Get the address of the update authority.
    pub fn key(&self) -> Address {
        match self {
            Self::None => Address::default(),
            Self::Address(address) => *address,
            Self::Collection(address) => *address,
        }
    }
}
