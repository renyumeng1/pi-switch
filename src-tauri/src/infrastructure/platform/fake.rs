use std::{
    collections::HashMap,
    path::PathBuf,
    sync::{Mutex, MutexGuard, PoisonError},
};

use super::{
    AppPaths, AppPathsPort, AtomicFilePort, AutostartPort, ExecutableCandidate,
    ExecutableLocatorPort, FileWatcherPort, NetworkInterface, NetworkInterfacePort,
    PlatformCapability, PlatformError, SecretStorePort, SecretValue, TerminalPort, TrashPort,
    WatchHandle,
};

pub struct FakePlatform {
    root: PathBuf,
    files: Mutex<HashMap<PathBuf, Vec<u8>>>,
    executables: Mutex<HashMap<String, Vec<ExecutableCandidate>>>,
    secrets: Mutex<HashMap<String, String>>,
    trashed: Mutex<Vec<PathBuf>>,
    launches: Mutex<Vec<(String, Vec<String>)>>,
    interfaces: Mutex<Vec<NetworkInterface>>,
    autostart: Mutex<bool>,
    watches: Mutex<HashMap<String, PathBuf>>,
}

impl FakePlatform {
    #[must_use]
    pub fn new(root: PathBuf) -> Self {
        Self {
            root,
            files: Mutex::new(HashMap::new()),
            executables: Mutex::new(HashMap::new()),
            secrets: Mutex::new(HashMap::new()),
            trashed: Mutex::new(Vec::new()),
            launches: Mutex::new(Vec::new()),
            interfaces: Mutex::new(Vec::new()),
            autostart: Mutex::new(false),
            watches: Mutex::new(HashMap::new()),
        }
    }

    pub fn seed_executable(&self, name: &str, candidate: ExecutableCandidate) {
        Self::lock_or_recover(&self.executables)
            .entry(name.to_owned())
            .or_default()
            .push(candidate);
    }

    pub fn seed_interface(&self, interface: NetworkInterface) {
        Self::lock_or_recover(&self.interfaces).push(interface);
    }

    fn lock_or_recover<T>(mutex: &Mutex<T>) -> MutexGuard<'_, T> {
        mutex.lock().unwrap_or_else(PoisonError::into_inner)
    }

    fn lock_failed(capability: PlatformCapability) -> PlatformError {
        PlatformError::OperationFailed {
            capability,
            safe_reason: "fake state lock unavailable".to_owned(),
        }
    }
}

impl AppPathsPort for FakePlatform {
    fn app_paths(&self) -> Result<AppPaths, PlatformError> {
        Ok(AppPaths {
            data: self.root.clone(),
            cache: self.root.join("cache"),
            logs: self.root.join("logs"),
            backups: self.root.join("backups"),
        })
    }
}

impl AtomicFilePort for FakePlatform {
    fn read(&self, path: PathBuf) -> Result<Option<Vec<u8>>, PlatformError> {
        Ok(self
            .files
            .lock()
            .map_err(|_| Self::lock_failed(PlatformCapability::AtomicFile))?
            .get(&path)
            .cloned())
    }

    fn write_new(&self, path: PathBuf, contents: Vec<u8>) -> Result<(), PlatformError> {
        let mut files = self
            .files
            .lock()
            .map_err(|_| Self::lock_failed(PlatformCapability::AtomicFile))?;
        if files.contains_key(&path) {
            return Err(PlatformError::OperationFailed {
                capability: PlatformCapability::AtomicFile,
                safe_reason: "fake file already exists".to_owned(),
            });
        }
        files.insert(path, contents);
        Ok(())
    }

    fn replace(&self, path: PathBuf, contents: Vec<u8>) -> Result<(), PlatformError> {
        self.files
            .lock()
            .map_err(|_| Self::lock_failed(PlatformCapability::AtomicFile))?
            .insert(path, contents);
        Ok(())
    }
}

impl ExecutableLocatorPort for FakePlatform {
    fn locate(&self, name: &str) -> Result<Vec<ExecutableCandidate>, PlatformError> {
        Ok(self
            .executables
            .lock()
            .map_err(|_| Self::lock_failed(PlatformCapability::ExecutableLocator))?
            .get(name)
            .cloned()
            .unwrap_or_default())
    }
}

impl SecretStorePort for FakePlatform {
    fn put(&self, id: &str, value: SecretValue) -> Result<(), PlatformError> {
        self.secrets
            .lock()
            .map_err(|_| Self::lock_failed(PlatformCapability::SecretStore))?
            .insert(id.to_owned(), value.expose_for_store().to_owned());
        Ok(())
    }

    fn get(&self, id: &str) -> Result<Option<SecretValue>, PlatformError> {
        Ok(self
            .secrets
            .lock()
            .map_err(|_| Self::lock_failed(PlatformCapability::SecretStore))?
            .get(id)
            .cloned()
            .map(SecretValue::new))
    }

    fn delete(&self, id: &str) -> Result<(), PlatformError> {
        self.secrets
            .lock()
            .map_err(|_| Self::lock_failed(PlatformCapability::SecretStore))?
            .remove(id);
        Ok(())
    }
}

impl TrashPort for FakePlatform {
    fn move_to_trash(&self, path: PathBuf) -> Result<(), PlatformError> {
        self.trashed
            .lock()
            .map_err(|_| Self::lock_failed(PlatformCapability::Trash))?
            .push(path);
        Ok(())
    }
}

impl TerminalPort for FakePlatform {
    fn launch(&self, program: &str, args: &[String]) -> Result<(), PlatformError> {
        self.launches
            .lock()
            .map_err(|_| Self::lock_failed(PlatformCapability::Terminal))?
            .push((program.to_owned(), args.to_vec()));
        Ok(())
    }
}

impl NetworkInterfacePort for FakePlatform {
    fn list_interfaces(&self) -> Result<Vec<NetworkInterface>, PlatformError> {
        Ok(self
            .interfaces
            .lock()
            .map_err(|_| Self::lock_failed(PlatformCapability::NetworkInterface))?
            .clone())
    }
}

impl AutostartPort for FakePlatform {
    fn set_enabled(&self, enabled: bool) -> Result<(), PlatformError> {
        *self
            .autostart
            .lock()
            .map_err(|_| Self::lock_failed(PlatformCapability::Autostart))? = enabled;
        Ok(())
    }

    fn is_enabled(&self) -> Result<bool, PlatformError> {
        self.autostart
            .lock()
            .map(|value| *value)
            .map_err(|_| Self::lock_failed(PlatformCapability::Autostart))
    }
}

impl FileWatcherPort for FakePlatform {
    fn watch(&self, path: PathBuf) -> Result<WatchHandle, PlatformError> {
        let mut watches = self
            .watches
            .lock()
            .map_err(|_| Self::lock_failed(PlatformCapability::FileWatcher))?;
        let handle = WatchHandle {
            id: format!("watch-{}", watches.len() + 1),
        };
        watches.insert(handle.id.clone(), path);
        Ok(handle)
    }

    fn unwatch(&self, handle: &WatchHandle) -> Result<(), PlatformError> {
        self.watches
            .lock()
            .map_err(|_| Self::lock_failed(PlatformCapability::FileWatcher))?
            .remove(&handle.id);
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn fake_is_deterministic_across_all_port_categories() {
        let fake = FakePlatform::new(PathBuf::from("app"));
        fake.replace(PathBuf::from("settings"), b"value".to_vec())
            .expect("fake replace should succeed");
        fake.seed_executable(
            "pi",
            ExecutableCandidate {
                name: "pi".to_owned(),
                path: PathBuf::from("bin/pi"),
                prefix_args: Vec::new(),
                provenance: "fixture".to_owned(),
            },
        );
        fake.put("model-key", SecretValue::new("canary"))
            .expect("fake secret write should succeed");
        fake.move_to_trash(PathBuf::from("session"))
            .expect("fake trash should succeed");
        fake.launch("pi", &["--version".to_owned()])
            .expect("fake launch should succeed");
        fake.seed_interface(NetworkInterface {
            id: "private-lan".to_owned(),
            name: "Private LAN".to_owned(),
            addresses: vec!["192.0.2.2".to_owned()],
        });
        fake.set_enabled(true)
            .expect("fake autostart should succeed");
        let watch = fake
            .watch(PathBuf::from("settings"))
            .expect("fake watch should succeed");
        fake.unwatch(&watch).expect("fake unwatch should succeed");

        assert_eq!(fake.locate("pi").expect("fixture should resolve").len(), 1);
        assert!(
            fake.get("model-key")
                .expect("fixture should read")
                .is_some()
        );
        assert_eq!(
            fake.list_interfaces()
                .expect("fixture interfaces should read")
                .len(),
            1
        );
        assert!(fake.is_enabled().expect("fixture autostart should read"));
    }
}
