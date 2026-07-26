use std::{ffi::OsString, fmt, path::PathBuf};

use thiserror::Error;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PlatformCapability {
    AppPaths,
    AtomicFile,
    ExecutableLocator,
    SecretStore,
    Trash,
    Terminal,
    NetworkInterface,
    Autostart,
    FileWatcher,
}

impl fmt::Display for PlatformCapability {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(formatter, "{}", self.code())
    }
}

impl PlatformCapability {
    #[must_use]
    pub const fn code(self) -> &'static str {
        match self {
            Self::AppPaths => "app_paths",
            Self::AtomicFile => "atomic_file",
            Self::ExecutableLocator => "executable_locator",
            Self::SecretStore => "secret_store",
            Self::Trash => "trash",
            Self::Terminal => "terminal",
            Self::NetworkInterface => "network_interface",
            Self::Autostart => "autostart",
            Self::FileWatcher => "file_watcher",
        }
    }
}

#[derive(Debug, Error, PartialEq, Eq)]
pub enum PlatformError {
    #[error("{capability} is not supported by this adapter")]
    Unsupported { capability: PlatformCapability },
    #[error("{capability} operation failed")]
    OperationFailed {
        capability: PlatformCapability,
        safe_reason: String,
    },
}

impl PlatformError {
    #[must_use]
    pub const fn unsupported(capability: PlatformCapability) -> Self {
        Self::Unsupported { capability }
    }

    #[must_use]
    pub const fn code(&self) -> &'static str {
        match self {
            Self::Unsupported { .. } => "platform.unsupported",
            Self::OperationFailed { .. } => "platform.operation_failed",
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AppPaths {
    pub data: PathBuf,
    pub cache: PathBuf,
    pub logs: PathBuf,
    pub backups: PathBuf,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ExecutableCandidate {
    pub name: String,
    pub path: PathBuf,
    pub prefix_args: Vec<OsString>,
    pub provenance: String,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct NetworkInterface {
    pub id: String,
    pub name: String,
    pub addresses: Vec<String>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct WatchHandle {
    pub id: String,
}

pub struct SecretValue(String);

impl SecretValue {
    #[must_use]
    pub fn new(value: impl Into<String>) -> Self {
        Self(value.into())
    }

    #[must_use]
    pub fn expose_for_store(&self) -> &str {
        &self.0
    }
}

pub trait AppPathsPort: Send + Sync {
    /// Resolve application-owned data directories.
    ///
    /// # Errors
    ///
    /// Returns a platform error when the directories cannot be resolved safely.
    fn app_paths(&self) -> Result<AppPaths, PlatformError>;
}

pub trait AtomicFilePort: Send + Sync {
    /// Read an optional file without following a missing path into an error.
    ///
    /// # Errors
    ///
    /// Returns a platform error when the file exists but cannot be read safely.
    fn read(&self, path: PathBuf) -> Result<Option<Vec<u8>>, PlatformError>;

    /// Create and durably flush a new application-owned backup file.
    ///
    /// # Errors
    ///
    /// Returns a platform error when the path already exists or cannot be written.
    fn write_new(&self, path: PathBuf, contents: Vec<u8>) -> Result<(), PlatformError>;

    /// Atomically replace an application-owned file.
    ///
    /// # Errors
    ///
    /// Returns a platform error when replacement is unsupported or fails.
    fn replace(&self, path: PathBuf, contents: Vec<u8>) -> Result<(), PlatformError>;
}

pub trait ExecutableLocatorPort: Send + Sync {
    /// Locate trusted executable candidates by name.
    ///
    /// # Errors
    ///
    /// Returns a platform error when discovery is unsupported or fails.
    fn locate(&self, name: &str) -> Result<Vec<ExecutableCandidate>, PlatformError>;
}

pub trait SecretStorePort: Send + Sync {
    /// Store a secret in the platform security store.
    ///
    /// # Errors
    ///
    /// Returns a platform error when secure storage is unsupported or fails.
    fn put(&self, id: &str, value: SecretValue) -> Result<(), PlatformError>;

    /// Read a secret from the platform security store.
    ///
    /// # Errors
    ///
    /// Returns a platform error when secure storage is unsupported or fails.
    fn get(&self, id: &str) -> Result<Option<SecretValue>, PlatformError>;

    /// Delete a secret from the platform security store.
    ///
    /// # Errors
    ///
    /// Returns a platform error when secure deletion is unsupported or fails.
    fn delete(&self, id: &str) -> Result<(), PlatformError>;
}

pub trait TrashPort: Send + Sync {
    /// Move an application-managed path to the system trash.
    ///
    /// # Errors
    ///
    /// Returns a platform error when trash integration is unsupported or fails.
    fn move_to_trash(&self, path: PathBuf) -> Result<(), PlatformError>;
}

pub trait TerminalPort: Send + Sync {
    /// Launch a trusted program with structured arguments.
    ///
    /// # Errors
    ///
    /// Returns a platform error when terminal launch is unsupported or fails.
    fn launch(&self, program: &str, args: &[String]) -> Result<(), PlatformError>;
}

pub trait NetworkInterfacePort: Send + Sync {
    /// List bindable local network interfaces.
    ///
    /// # Errors
    ///
    /// Returns a platform error when interface discovery is unsupported or fails.
    fn list_interfaces(&self) -> Result<Vec<NetworkInterface>, PlatformError>;
}

pub trait AutostartPort: Send + Sync {
    /// Enable or disable the application autostart entry.
    ///
    /// # Errors
    ///
    /// Returns a platform error when autostart mutation is unsupported or fails.
    fn set_enabled(&self, enabled: bool) -> Result<(), PlatformError>;

    /// Read whether the application autostart entry is enabled.
    ///
    /// # Errors
    ///
    /// Returns a platform error when autostart inspection is unsupported or fails.
    fn is_enabled(&self) -> Result<bool, PlatformError>;
}

pub trait FileWatcherPort: Send + Sync {
    /// Start watching an application-owned path.
    ///
    /// # Errors
    ///
    /// Returns a platform error when watching is unsupported or fails.
    fn watch(&self, path: PathBuf) -> Result<WatchHandle, PlatformError>;

    /// Stop a previously registered watcher.
    ///
    /// # Errors
    ///
    /// Returns a platform error when removal is unsupported or fails.
    fn unwatch(&self, handle: &WatchHandle) -> Result<(), PlatformError>;
}
