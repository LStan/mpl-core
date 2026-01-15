mod add_external_plugin_adapter;
mod add_plugin;
mod approve_plugin_authority;
mod burn;
mod collect;
mod compress;
mod create;
mod create_collection;
mod decompress;
mod execute;
mod remove_external_plugin_adapter;
mod remove_plugin;
mod revoke_plugin_authority;
mod transfer;
mod update;
mod update_collection_info;
mod update_external_plugin_adapter;
mod update_plugin;
mod write_external_plugin_adapter_data;

pub(crate) use add_external_plugin_adapter::*;
pub(crate) use add_plugin::*;
pub(crate) use approve_plugin_authority::*;
pub(crate) use burn::*;
pub(crate) use collect::*;
pub(crate) use compress::*;
pub(crate) use create::*;
pub(crate) use create_collection::*;
pub(crate) use decompress::*;
pub(crate) use execute::*;
pub(crate) use remove_external_plugin_adapter::*;
pub(crate) use remove_plugin::*;
pub(crate) use revoke_plugin_authority::*;
pub(crate) use transfer::*;
pub(crate) use update::*;
pub(crate) use update_collection_info::*;
pub(crate) use update_external_plugin_adapter::*;
pub(crate) use update_plugin::*;
pub(crate) use write_external_plugin_adapter_data::*;

use borsh::BorshDeserialize;
use pinocchio::{AccountView, Address, ProgramResult};

use crate::instruction::MplAssetInstruction;

/// Standard processor that deserializes and instruction and routes it to the appropriate handler.
pub fn process_instruction(
    _program_id: &Address,
    accounts: &[AccountView],
    instruction_data: &[u8],
) -> ProgramResult {
    let instruction: MplAssetInstruction = MplAssetInstruction::try_from_slice(instruction_data)?;
    match instruction {
        MplAssetInstruction::CreateV1(args) => {
            solana_program_log::log("Instruction: Create");
            create_v1(accounts, args)
        }
        MplAssetInstruction::CreateCollectionV1(args) => {
            solana_program_log::log("Instruction: CreateCollection");
            create_collection_v1(accounts, args)
        }
        MplAssetInstruction::AddPluginV1(args) => {
            solana_program_log::log("Instruction: AddPlugin");
            add_plugin(accounts, args)
        }
        MplAssetInstruction::AddCollectionPluginV1(args) => {
            solana_program_log::log("Instruction: AddCollectionPlugin");
            add_collection_plugin(accounts, args)
        }
        MplAssetInstruction::RemovePluginV1(args) => {
            solana_program_log::log("Instruction: RemovePlugin");
            remove_plugin(accounts, args)
        }
        MplAssetInstruction::RemoveCollectionPluginV1(args) => {
            solana_program_log::log("Instruction: RemoveCollectionPlugin");
            remove_collection_plugin(accounts, args)
        }
        MplAssetInstruction::UpdatePluginV1(args) => {
            solana_program_log::log("Instruction: UpdatePlugin");
            update_plugin(accounts, args)
        }
        MplAssetInstruction::UpdateCollectionPluginV1(args) => {
            solana_program_log::log("Instruction: UpdateCollectionPlugin");
            update_collection_plugin(accounts, args)
        }
        MplAssetInstruction::ApprovePluginAuthorityV1(args) => {
            solana_program_log::log("Instruction: ApprovePluginAuthority");
            approve_plugin_authority(accounts, args)
        }
        MplAssetInstruction::ApproveCollectionPluginAuthorityV1(args) => {
            solana_program_log::log("Instruction: ApproveCollectionPluginAuthority");
            approve_collection_plugin_authority(accounts, args)
        }
        MplAssetInstruction::RevokePluginAuthorityV1(args) => {
            solana_program_log::log("Instruction: RevokePluginAuthority");
            revoke_plugin_authority(accounts, args)
        }
        MplAssetInstruction::RevokeCollectionPluginAuthorityV1(args) => {
            solana_program_log::log("Instruction: RevokeCollectionPluginAuthority");
            revoke_collection_plugin_authority(accounts, args)
        }
        MplAssetInstruction::BurnV1(args) => {
            solana_program_log::log("Instruction: Burn");
            burn(accounts, args)
        }
        MplAssetInstruction::BurnCollectionV1(args) => {
            solana_program_log::log("Instruction: BurnCollection");
            burn_collection(accounts, args)
        }
        MplAssetInstruction::TransferV1(args) => {
            solana_program_log::log("Instruction: Transfer");
            transfer(accounts, args)
        }
        MplAssetInstruction::UpdateV1(args) => {
            solana_program_log::log("Instruction: Update");
            update_v1(accounts, args)
        }
        MplAssetInstruction::UpdateCollectionV1(args) => {
            solana_program_log::log("Instruction: UpdateCollection");
            update_collection(accounts, args)
        }
        MplAssetInstruction::CompressV1(args) => {
            solana_program_log::log("Instruction: Compress");
            compress(accounts, args)
        }
        MplAssetInstruction::DecompressV1(args) => {
            solana_program_log::log("Instruction: Decompress");
            decompress(accounts, args)
        }
        MplAssetInstruction::Collect => collect(accounts),
        MplAssetInstruction::CreateV2(args) => {
            solana_program_log::log("Instruction: CreateV2");
            create_v2(accounts, args)
        }
        MplAssetInstruction::CreateCollectionV2(args) => {
            solana_program_log::log("Instruction: CreateCollectionV2");
            create_collection_v2(accounts, args)
        }
        MplAssetInstruction::AddExternalPluginAdapterV1(args) => {
            solana_program_log::log("Instruction: AddExternalPluginAdapter");
            add_external_plugin_adapter(accounts, args)
        }
        MplAssetInstruction::AddCollectionExternalPluginAdapterV1(args) => {
            solana_program_log::log("Instruction: AddCollectionExternalPluginAdapter");
            add_collection_external_plugin_adapter(accounts, args)
        }
        MplAssetInstruction::RemoveExternalPluginAdapterV1(args) => {
            solana_program_log::log("Instruction: RemoveExternalPluginAdapter");
            remove_external_plugin_adapter(accounts, args)
        }
        MplAssetInstruction::RemoveCollectionExternalPluginAdapterV1(args) => {
            solana_program_log::log("Instruction: RemoveCollectionExternalPluginAdapter");
            remove_collection_external_plugin_adapter(accounts, args)
        }
        MplAssetInstruction::UpdateExternalPluginAdapterV1(args) => {
            solana_program_log::log("Instruction: UpdateExternalPluginAdapter");
            update_external_plugin_adapter(accounts, args)
        }
        MplAssetInstruction::UpdateCollectionExternalPluginAdapterV1(args) => {
            solana_program_log::log("Instruction: UpdateCollectionExternalPluginAdapter");
            update_collection_external_plugin_adapter(accounts, args)
        }
        MplAssetInstruction::WriteExternalPluginAdapterDataV1(args) => {
            solana_program_log::log("Instruction: WriteExternalPluginAdapterDataV1");
            write_external_plugin_adapter_data(accounts, args)
        }
        MplAssetInstruction::WriteCollectionExternalPluginAdapterDataV1(args) => {
            solana_program_log::log("Instruction: WriteCollectionExternalPluginAdapterDataV1");
            write_collection_external_plugin_adapter_data(accounts, args)
        }
        MplAssetInstruction::UpdateV2(args) => {
            solana_program_log::log("Instruction: UpdateV2");
            update_v2(accounts, args)
        }

        MplAssetInstruction::ExecuteV1(args) => {
            solana_program_log::log("Instruction: Execute");
            execute(accounts, args)
        }

        MplAssetInstruction::UpdateCollectionInfoV1(args) => {
            solana_program_log::log("Instruction: UpdateCollectionInfoV1");
            update_collection_info(accounts, args)
        }
    }
}
