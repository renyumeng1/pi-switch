mod fake;
mod ports;
mod system;

pub use fake::FakePlatform;
pub use ports::{
    AppPaths, AppPathsPort, AtomicFilePort, AutostartPort, ExecutableCandidate,
    ExecutableLocatorPort, FileWatcherPort, NetworkInterface, NetworkInterfacePort,
    PlatformCapability, PlatformError, SecretStorePort, SecretValue, TerminalPort, TrashPort,
    WatchHandle,
};
pub use system::SystemPlatform;
