use pinocchio::error::{ProgramError, ToStr};

/// Errors that may be returned by the Mpl Core program.
#[derive(Clone, Debug, Eq, PartialEq)]
pub enum MplCoreError {
    /// 0 - Invalid System Program
    InvalidSystemProgram,

    /// 1 - Error deserializing account
    DeserializationError,

    /// 2 - Error serializing account
    SerializationError,

    /// 3 - Plugins not initialized
    PluginsNotInitialized,

    /// 4 - Plugin not found
    PluginNotFound,

    /// 5 - Numerical Overflow
    NumericalOverflow,

    /// 6 - Incorrect account
    IncorrectAccount,

    /// 7 - Provided data does not match asset hash.
    IncorrectAssetHash,

    /// 8 - Invalid Plugin
    InvalidPlugin,

    /// 9 - Invalid Authority
    InvalidAuthority,

    /// 10 - Asset is frozen
    AssetIsFrozen,

    /// 11 - Missing compression proof
    MissingCompressionProof,

    /// 12 - Cannot migrate a master edition used for prints
    CannotMigrateMasterWithSupply,

    /// 13 - Cannot migrate a print edition
    CannotMigratePrints,

    /// 14 - Cannot burn a collection NFT
    CannotBurnCollection,

    /// 15 - Plugin already exists
    PluginAlreadyExists,

    /// 16 - Numerical overflow
    NumericalOverflowError,

    /// 17 - Already compressed account
    AlreadyCompressed,

    /// 18 - Already decompressed
    AlreadyDecompressed,

    /// 19 - Invalid Collection passed in
    InvalidCollection,

    /// 20 - Missing update authority
    MissingUpdateAuthority,

    /// 21 - Missing new owner
    MissingNewOwner,

    /// 22 - Missing system program
    MissingSystemProgram,

    /// 23 - Feature not available
    NotAvailable,

    /// 24 - Invalid Asset passed in
    InvalidAsset,

    /// 25 - Missing collection
    MissingCollection,

    /// 26 - Neither the asset or any plugins have approved this operation.
    NoApprovals,

    /// 27 - Plugin Manager cannot redelegate a delegated plugin without revoking first.
    CannotRedelegate,

    /// 28 - Invalid setting for plugin
    InvalidPluginSetting,

    /// 29 - Conflicting Authority
    ConflictingAuthority,

    /// 30 - Invalid Log Wrapper Program
    InvalidLogWrapperProgram,

    /// 31 - External Plugin Adapter not found
    ExternalPluginAdapterNotFound,

    /// 32 - External Plugin Adapter already exists
    ExternalPluginAdapterAlreadyExists,

    /// 33 - Missing asset needed for extra account PDA derivation
    MissingAsset,

    /// 34 - Missing account needed for external plugin adapter
    MissingExternalPluginAdapterAccount,

    /// 35 - Oracle external plugin adapter can only be configured to reject
    OracleCanRejectOnly,

    /// 36 - External plugin adapter must have at least one lifecycle check
    RequiresLifecycleCheck,

    /// 37 - Duplicate lifecycle checks were provided for external plugin adapter
    DuplicateLifecycleChecks,

    /// 38 - Could not read from oracle account
    InvalidOracleAccountData,

    /// 39 - Oracle account is uninitialized
    UninitializedOracleAccount,

    /// 40 - Missing signer for operation
    MissingSigner,

    /// 41 - Invalid plugin operation
    InvalidPluginOperation,

    /// 42 - Collection must be empty to be burned
    CollectionMustBeEmpty,

    /// 43 - Two data sources provided, only one is allowed
    TwoDataSources,

    /// 44 - External Plugin does not support this operation
    UnsupportedOperation,

    /// 45 - No data sources provided, one is required
    NoDataSources,

    /// 46 - This plugin adapter cannot be added to an Asset
    InvalidPluginAdapterTarget,

    /// 47 - Cannot add a Data Section without a linked external plugin
    CannotAddDataSection,

    /// 48 - Cannot move asset to collection with permanent delegates
    PermanentDelegatesPreventMove,

    /// 49 - Invalid Signing PDA for Asset or Collection Execute
    InvalidExecutePda,

    /// 50 - Bubblegum V2 Plugin limits other plugins
    BlockedByBubblegumV2,
}

impl From<MplCoreError> for ProgramError {
    fn from(e: MplCoreError) -> Self {
        ProgramError::Custom(e as u32)
    }
}

impl ToStr for MplCoreError {
    fn to_str(&self) -> &'static str {
        match self {
            MplCoreError::InvalidSystemProgram => "Invalid System Program",
            MplCoreError::DeserializationError => "Error deserializing account",
            MplCoreError::SerializationError => "Error serializing account",
            MplCoreError::PluginsNotInitialized => "Plugins not initialized",
            MplCoreError::PluginNotFound => "Plugin not found",
            MplCoreError::NumericalOverflow => "Numerical Overflow",
            MplCoreError::IncorrectAccount => "Incorrect account",
            MplCoreError::IncorrectAssetHash => "Incorrect asset hash",
            MplCoreError::InvalidPlugin => "Invalid Plugin",
            MplCoreError::InvalidAuthority => "Invalid Authority",
            MplCoreError::AssetIsFrozen => "Cannot transfer a frozen asset",
            MplCoreError::MissingCompressionProof => "Missing compression proof",
            MplCoreError::CannotMigrateMasterWithSupply => {
                "Cannot migrate a master edition used for prints"
            }
            MplCoreError::CannotMigratePrints => "Cannot migrate a print edition",
            MplCoreError::CannotBurnCollection => "Cannot burn a collection NFT",
            MplCoreError::PluginAlreadyExists => "Plugin already exists",
            MplCoreError::NumericalOverflowError => "Numerical overflow",
            MplCoreError::AlreadyCompressed => "Already compressed account",
            MplCoreError::AlreadyDecompressed => "Already decompressed account",
            MplCoreError::InvalidCollection => "Invalid Collection passed in",
            MplCoreError::MissingUpdateAuthority => "Missing update authority",
            MplCoreError::MissingNewOwner => "Missing new owner",
            MplCoreError::MissingSystemProgram => "Missing system program",
            MplCoreError::NotAvailable => "Feature not available",
            MplCoreError::InvalidAsset => "Invalid Asset passed in",
            MplCoreError::MissingCollection => "Missing collection",
            MplCoreError::NoApprovals => {
                "Neither the asset or any plugins have approved this operation"
            }
            MplCoreError::CannotRedelegate => {
                "Plugin Manager cannot redelegate a delegated plugin without revoking first"
            }
            MplCoreError::InvalidPluginSetting => "Invalid setting for plugin",
            MplCoreError::ConflictingAuthority => {
                "Cannot specify both an update authority and collection on an asset"
            }
            MplCoreError::InvalidLogWrapperProgram => "Invalid Log Wrapper Program",
            MplCoreError::ExternalPluginAdapterNotFound => "External Plugin Adapter not found",
            MplCoreError::ExternalPluginAdapterAlreadyExists => {
                "External Plugin Adapter already exists"
            }
            MplCoreError::MissingAsset => "Missing asset needed for extra account PDA derivation",
            MplCoreError::MissingExternalPluginAdapterAccount => {
                "Missing account needed for external plugin adapter"
            }
            MplCoreError::OracleCanRejectOnly => {
                "Oracle external plugin adapter can only be configured to reject"
            }
            MplCoreError::RequiresLifecycleCheck => {
                "External plugin adapter must have at least one lifecycle check"
            }
            MplCoreError::DuplicateLifecycleChecks => {
                "Duplicate lifecycle checks were provided for external plugin adapter"
            }
            MplCoreError::InvalidOracleAccountData => "Could not read from oracle account",
            MplCoreError::UninitializedOracleAccount => "Oracle account is uninitialized",
            MplCoreError::MissingSigner => "Missing required signer for operation",
            MplCoreError::InvalidPluginOperation => "Invalid plugin operation",
            MplCoreError::CollectionMustBeEmpty => "Collection must be empty to be burned",
            MplCoreError::TwoDataSources => "Two data sources provided, only one is allowed",
            MplCoreError::UnsupportedOperation => "External Plugin does not support this operation",
            MplCoreError::NoDataSources => "No data sources provided, one is required",
            MplCoreError::InvalidPluginAdapterTarget => {
                "This plugin adapter cannot be added to an Asset"
            }
            MplCoreError::CannotAddDataSection => {
                "Cannot add a Data Section without a linked external plugin"
            }
            MplCoreError::PermanentDelegatesPreventMove => {
                "Cannot move asset to collection with permanent delegates"
            }
            MplCoreError::InvalidExecutePda => {
                "Invalid Signing PDA for Asset or Collection Execute"
            }
            MplCoreError::BlockedByBubblegumV2 => "Bubblegum V2 Plugin limits other plugins",
        }
    }
}

impl TryFrom<u32> for MplCoreError {
    type Error = ProgramError;
    fn try_from(value: u32) -> Result<Self, Self::Error> {
        match value {
            0 => Ok(MplCoreError::InvalidSystemProgram),
            1 => Ok(MplCoreError::DeserializationError),
            2 => Ok(MplCoreError::SerializationError),
            3 => Ok(MplCoreError::PluginsNotInitialized),
            4 => Ok(MplCoreError::PluginNotFound),
            5 => Ok(MplCoreError::NumericalOverflow),
            6 => Ok(MplCoreError::IncorrectAccount),
            7 => Ok(MplCoreError::IncorrectAssetHash),
            8 => Ok(MplCoreError::InvalidPlugin),
            9 => Ok(MplCoreError::InvalidAuthority),
            10 => Ok(MplCoreError::AssetIsFrozen),
            11 => Ok(MplCoreError::MissingCompressionProof),
            12 => Ok(MplCoreError::CannotMigrateMasterWithSupply),
            13 => Ok(MplCoreError::CannotMigratePrints),
            14 => Ok(MplCoreError::CannotBurnCollection),
            15 => Ok(MplCoreError::PluginAlreadyExists),
            16 => Ok(MplCoreError::NumericalOverflowError),
            17 => Ok(MplCoreError::AlreadyCompressed),
            18 => Ok(MplCoreError::AlreadyDecompressed),
            19 => Ok(MplCoreError::InvalidCollection),
            20 => Ok(MplCoreError::MissingUpdateAuthority),
            21 => Ok(MplCoreError::MissingNewOwner),
            22 => Ok(MplCoreError::MissingSystemProgram),
            23 => Ok(MplCoreError::NotAvailable),
            24 => Ok(MplCoreError::InvalidAsset),
            25 => Ok(MplCoreError::MissingCollection),
            26 => Ok(MplCoreError::NoApprovals),
            27 => Ok(MplCoreError::CannotRedelegate),
            28 => Ok(MplCoreError::InvalidPluginSetting),
            29 => Ok(MplCoreError::ConflictingAuthority),
            30 => Ok(MplCoreError::InvalidLogWrapperProgram),
            31 => Ok(MplCoreError::ExternalPluginAdapterNotFound),
            32 => Ok(MplCoreError::ExternalPluginAdapterAlreadyExists),
            33 => Ok(MplCoreError::MissingAsset),
            34 => Ok(MplCoreError::MissingExternalPluginAdapterAccount),
            35 => Ok(MplCoreError::OracleCanRejectOnly),
            36 => Ok(MplCoreError::RequiresLifecycleCheck),
            37 => Ok(MplCoreError::DuplicateLifecycleChecks),
            38 => Ok(MplCoreError::InvalidOracleAccountData),
            39 => Ok(MplCoreError::UninitializedOracleAccount),
            40 => Ok(MplCoreError::MissingSigner),
            41 => Ok(MplCoreError::InvalidPluginOperation),
            42 => Ok(MplCoreError::CollectionMustBeEmpty),
            43 => Ok(MplCoreError::TwoDataSources),
            44 => Ok(MplCoreError::UnsupportedOperation),
            45 => Ok(MplCoreError::NoDataSources),
            46 => Ok(MplCoreError::InvalidPluginAdapterTarget),
            47 => Ok(MplCoreError::CannotAddDataSection),
            48 => Ok(MplCoreError::PermanentDelegatesPreventMove),
            49 => Ok(MplCoreError::InvalidExecutePda),
            50 => Ok(MplCoreError::BlockedByBubblegumV2),
            _ => Err(ProgramError::InvalidArgument),
        }
    }
}
