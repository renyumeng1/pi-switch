use std::{
    collections::HashSet,
    env,
    ffi::OsString,
    fs::{self, OpenOptions},
    io::Write,
    path::{Path, PathBuf},
};

use atomic_write_file::AtomicWriteFile;
use keyring::{Entry, Error as KeyringError};

use super::{
    AppPaths, AppPathsPort, AtomicFilePort, AutostartPort, ExecutableCandidate,
    ExecutableLocatorPort, FileWatcherPort, NetworkInterface, NetworkInterfacePort,
    PlatformCapability, PlatformError, SecretStorePort, SecretValue, TerminalPort, TrashPort,
    WatchHandle,
};

pub struct SystemPlatform {
    app_data_dir: PathBuf,
}

pub const SECRET_STORE_SERVICE: &str = "dev.pi-switch.desktop";

impl SystemPlatform {
    #[must_use]
    pub fn new(app_data_dir: PathBuf) -> Self {
        Self { app_data_dir }
    }
}

impl AppPathsPort for SystemPlatform {
    fn app_paths(&self) -> Result<AppPaths, PlatformError> {
        Ok(AppPaths {
            data: self.app_data_dir.clone(),
            cache: self.app_data_dir.join("cache"),
            logs: self.app_data_dir.join("logs"),
            backups: self.app_data_dir.join("backups"),
        })
    }
}

impl AtomicFilePort for SystemPlatform {
    fn read(&self, path: PathBuf) -> Result<Option<Vec<u8>>, PlatformError> {
        match fs::read(path) {
            Ok(contents) => Ok(Some(contents)),
            Err(error) if error.kind() == std::io::ErrorKind::NotFound => Ok(None),
            Err(_) => Err(operation_failed(
                PlatformCapability::AtomicFile,
                "The file could not be read.",
            )),
        }
    }

    fn write_new(&self, path: PathBuf, contents: Vec<u8>) -> Result<(), PlatformError> {
        let Some(parent) = path.parent() else {
            return Err(operation_failed(
                PlatformCapability::AtomicFile,
                "The backup location is invalid.",
            ));
        };
        fs::create_dir_all(parent).map_err(|_| {
            operation_failed(
                PlatformCapability::AtomicFile,
                "The backup directory could not be created.",
            )
        })?;
        let mut file = OpenOptions::new()
            .write(true)
            .create_new(true)
            .open(path)
            .map_err(|_| {
                operation_failed(
                    PlatformCapability::AtomicFile,
                    "The backup file could not be created.",
                )
            })?;
        file.write_all(&contents).map_err(|_| {
            operation_failed(
                PlatformCapability::AtomicFile,
                "The backup file could not be written.",
            )
        })?;
        file.sync_all().map_err(|_| {
            operation_failed(
                PlatformCapability::AtomicFile,
                "The backup file could not be flushed.",
            )
        })
    }

    fn replace(&self, path: PathBuf, contents: Vec<u8>) -> Result<(), PlatformError> {
        let mut file = AtomicWriteFile::options().open(path).map_err(|_| {
            operation_failed(
                PlatformCapability::AtomicFile,
                "The configuration temporary file could not be opened.",
            )
        })?;
        file.write_all(&contents).map_err(|_| {
            operation_failed(
                PlatformCapability::AtomicFile,
                "The configuration temporary file could not be written.",
            )
        })?;
        file.commit().map_err(|_| {
            operation_failed(
                PlatformCapability::AtomicFile,
                "The configuration file could not be replaced.",
            )
        })
    }
}

impl ExecutableLocatorPort for SystemPlatform {
    fn locate(&self, name: &str) -> Result<Vec<ExecutableCandidate>, PlatformError> {
        if name != "pi" {
            return Ok(locate_plain_executable(name));
        }

        Ok(locate_pi_candidates())
    }
}

fn operation_failed(capability: PlatformCapability, safe_reason: &str) -> PlatformError {
    PlatformError::OperationFailed {
        capability,
        safe_reason: safe_reason.to_owned(),
    }
}

fn path_directories() -> Vec<PathBuf> {
    env::var_os("PATH")
        .map(|value| env::split_paths(&value).collect())
        .unwrap_or_default()
}

fn locate_plain_executable(name: &str) -> Vec<ExecutableCandidate> {
    let mut candidates = Vec::new();
    let mut seen = HashSet::new();
    for directory in path_directories() {
        #[cfg(target_os = "windows")]
        let path = directory.join(format!("{name}.exe"));
        #[cfg(not(target_os = "windows"))]
        let path = directory.join(name);

        if path.is_file() && seen.insert(path.clone()) {
            candidates.push(ExecutableCandidate {
                name: name.to_owned(),
                path,
                prefix_args: Vec::new(),
                provenance: "PATH".to_owned(),
            });
        }
    }
    candidates
}

fn locate_pi_candidates() -> Vec<ExecutableCandidate> {
    let directories = path_directories();
    let node = locate_node(&directories);
    let mut candidates = Vec::new();
    let mut seen = HashSet::new();

    if let Some(explicit) = env::var_os("PI_SWITCH_PI_EXECUTABLE") {
        let explicit = PathBuf::from(explicit);
        if let Some(candidate) =
            executable_candidate_from_path(&explicit, node.as_deref(), "configured")
        {
            let key = candidate_key(&candidate);
            if seen.insert(key) {
                candidates.push(candidate);
            }
        }
    }

    for directory in directories {
        #[cfg(target_os = "windows")]
        let paths = [directory.join("pi.exe"), directory.join("pi.cmd")];
        #[cfg(not(target_os = "windows"))]
        let paths = [directory.join("pi"), directory.join("pi")];

        for path in paths {
            if let Some(candidate) = executable_candidate_from_path(&path, node.as_deref(), "PATH")
            {
                let key = candidate_key(&candidate);
                if seen.insert(key) {
                    candidates.push(candidate);
                }
            }
        }
    }

    candidates
}

fn locate_node(directories: &[PathBuf]) -> Option<PathBuf> {
    directories.iter().find_map(|directory| {
        #[cfg(target_os = "windows")]
        let path = directory.join("node.exe");
        #[cfg(not(target_os = "windows"))]
        let path = directory.join("node");
        path.is_file().then_some(path)
    })
}

fn executable_candidate_from_path(
    path: &Path,
    node: Option<&Path>,
    provenance: &str,
) -> Option<ExecutableCandidate> {
    if !path.is_file() {
        return None;
    }

    #[cfg(target_os = "windows")]
    if path
        .extension()
        .is_some_and(|extension| extension.eq_ignore_ascii_case("cmd"))
    {
        let cli = path
            .parent()?
            .join("node_modules")
            .join("@earendil-works")
            .join("pi-coding-agent")
            .join("dist")
            .join("cli.js");
        if !cli.is_file() {
            return None;
        }
        return Some(ExecutableCandidate {
            name: "pi".to_owned(),
            path: node?.to_path_buf(),
            prefix_args: vec![OsString::from(cli)],
            provenance: format!("{provenance} npm package"),
        });
    }

    Some(ExecutableCandidate {
        name: "pi".to_owned(),
        path: path.to_path_buf(),
        prefix_args: Vec::new(),
        provenance: provenance.to_owned(),
    })
}

fn candidate_key(candidate: &ExecutableCandidate) -> (PathBuf, Vec<OsString>) {
    (candidate.path.clone(), candidate.prefix_args.clone())
}

impl SecretStorePort for SystemPlatform {
    fn put(&self, id: &str, value: SecretValue) -> Result<(), PlatformError> {
        credential_entry(id)?
            .set_password(value.expose_for_store())
            .map_err(|_| secret_store_failed("The credential could not be stored."))
    }

    fn get(&self, id: &str) -> Result<Option<SecretValue>, PlatformError> {
        match credential_entry(id)?.get_password() {
            Ok(value) => Ok(Some(SecretValue::new(value))),
            Err(KeyringError::NoEntry) => Ok(None),
            Err(_) => Err(secret_store_failed("The credential could not be read.")),
        }
    }

    fn delete(&self, id: &str) -> Result<(), PlatformError> {
        match credential_entry(id)?.delete_credential() {
            Ok(()) | Err(KeyringError::NoEntry) => Ok(()),
            Err(_) => Err(secret_store_failed("The credential could not be removed.")),
        }
    }
}

fn credential_entry(id: &str) -> Result<Entry, PlatformError> {
    if uuid::Uuid::parse_str(id).is_err() {
        return Err(secret_store_failed("The credential reference is invalid."));
    }
    Entry::new(SECRET_STORE_SERVICE, id)
        .map_err(|_| secret_store_failed("The credential store is unavailable."))
}

fn secret_store_failed(safe_reason: &str) -> PlatformError {
    operation_failed(PlatformCapability::SecretStore, safe_reason)
}

impl TrashPort for SystemPlatform {
    fn move_to_trash(&self, _path: PathBuf) -> Result<(), PlatformError> {
        Err(PlatformError::unsupported(PlatformCapability::Trash))
    }
}

impl TerminalPort for SystemPlatform {
    fn launch(&self, _program: &str, _args: &[String]) -> Result<(), PlatformError> {
        Err(PlatformError::unsupported(PlatformCapability::Terminal))
    }
}

impl NetworkInterfacePort for SystemPlatform {
    fn list_interfaces(&self) -> Result<Vec<NetworkInterface>, PlatformError> {
        Err(PlatformError::unsupported(
            PlatformCapability::NetworkInterface,
        ))
    }
}

impl AutostartPort for SystemPlatform {
    fn set_enabled(&self, _enabled: bool) -> Result<(), PlatformError> {
        Err(PlatformError::unsupported(PlatformCapability::Autostart))
    }

    fn is_enabled(&self) -> Result<bool, PlatformError> {
        Err(PlatformError::unsupported(PlatformCapability::Autostart))
    }
}

impl FileWatcherPort for SystemPlatform {
    fn watch(&self, _path: PathBuf) -> Result<WatchHandle, PlatformError> {
        Err(PlatformError::unsupported(PlatformCapability::FileWatcher))
    }

    fn unwatch(&self, _handle: &WatchHandle) -> Result<(), PlatformError> {
        Err(PlatformError::unsupported(PlatformCapability::FileWatcher))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn exposes_only_read_only_paths() {
        let platform = SystemPlatform::new(PathBuf::from("safe-root"));
        let paths = platform.app_paths().expect("paths should be available");
        assert_eq!(paths.cache, PathBuf::from("safe-root/cache"));

        let error = platform
            .move_to_trash(PathBuf::from("item"))
            .expect_err("trash is intentionally unsupported");
        assert_eq!(error.code(), "platform.unsupported");
    }

    #[test]
    fn unknown_executable_lookup_is_non_destructive() {
        let platform = SystemPlatform::new(PathBuf::from("safe-root"));
        let candidates = platform
            .locate("pi-switch-name-that-does-not-exist")
            .expect("lookup should not fail");
        assert!(candidates.is_empty());
    }
}
