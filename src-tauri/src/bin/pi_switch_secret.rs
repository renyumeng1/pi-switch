use std::{
    env,
    io::{self, Write as _},
    path::PathBuf,
    process::ExitCode,
};

use pi_switch_lib::infrastructure::platform::{SecretStorePort, SystemPlatform};

fn main() -> ExitCode {
    let mut arguments = env::args_os();
    let _program = arguments.next();
    let Some(action) = arguments.next().and_then(|value| value.into_string().ok()) else {
        return ExitCode::from(2);
    };
    let Some(id) = arguments.next().and_then(|value| value.into_string().ok()) else {
        return ExitCode::from(2);
    };
    if action != "get" || arguments.next().is_some() || uuid::Uuid::parse_str(&id).is_err() {
        return ExitCode::from(2);
    }

    let store = SystemPlatform::new(PathBuf::new());
    let Ok(Some(secret)) = store.get(&id) else {
        return ExitCode::from(3);
    };
    if io::stdout()
        .write_all(secret.expose_for_store().as_bytes())
        .is_err()
    {
        return ExitCode::from(4);
    }
    ExitCode::SUCCESS
}
