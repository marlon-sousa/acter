//! Port (driven): where driver removals, custom drivers, and custom-path warning consent are
//! kept.

use std::sync::Mutex;

use crate::{BuiltinDriver, CustomDriver, same_name};

/// Every `Err` is a whole spoken sentence.
pub trait DriverStore: Send + Sync {
    fn removed_builtins(&self) -> Vec<BuiltinDriver>;

    fn custom_drivers(&self) -> Vec<CustomDriver>;

    fn warn_custom_driver_unverified(&self) -> bool;

    fn remove_builtin(&self, driver: BuiltinDriver) -> Result<(), String>;

    fn restore_builtin(&self, driver: BuiltinDriver) -> Result<(), String>;

    fn add_custom(&self, driver: CustomDriver) -> Result<(), String>;

    fn update_custom(&self, previous_name: &str, driver: CustomDriver) -> Result<(), String>;

    fn remove_custom(&self, name: &str) -> Result<(), String>;

    fn acknowledge_custom_driver_warning(&self) -> Result<(), String>;
}

/// A store in memory, for tests.
#[derive(Debug)]
pub struct RememberedDrivers {
    kept: Mutex<Remembered>,
}

#[derive(Debug)]
struct Remembered {
    removed: Vec<BuiltinDriver>,
    custom: Vec<CustomDriver>,
    warn_custom: bool,
    refusing: Option<String>,
}

impl Default for RememberedDrivers {
    fn default() -> Self {
        Self {
            kept: Mutex::new(Remembered {
                removed: Vec::new(),
                custom: Vec::new(),
                warn_custom: true,
                refusing: None,
            }),
        }
    }
}

impl RememberedDrivers {
    pub fn refusing(said: &str) -> Self {
        Self {
            kept: Mutex::new(Remembered {
                removed: Vec::new(),
                custom: Vec::new(),
                warn_custom: true,
                refusing: Some(said.to_owned()),
            }),
        }
    }

    fn writing(&self) -> Result<std::sync::MutexGuard<'_, Remembered>, String> {
        let kept = self.kept.lock().expect("the fake driver store's lock");
        match &kept.refusing {
            Some(said) => Err(said.clone()),
            None => Ok(kept),
        }
    }
}

impl DriverStore for RememberedDrivers {
    fn removed_builtins(&self) -> Vec<BuiltinDriver> {
        self.kept
            .lock()
            .expect("the fake driver store's lock")
            .removed
            .clone()
    }

    fn custom_drivers(&self) -> Vec<CustomDriver> {
        self.kept
            .lock()
            .expect("the fake driver store's lock")
            .custom
            .clone()
    }

    fn warn_custom_driver_unverified(&self) -> bool {
        self.kept
            .lock()
            .expect("the fake driver store's lock")
            .warn_custom
    }

    fn remove_builtin(&self, driver: BuiltinDriver) -> Result<(), String> {
        let mut kept = self.writing()?;
        if !kept.removed.contains(&driver) {
            kept.removed.push(driver);
        }
        Ok(())
    }

    fn restore_builtin(&self, driver: BuiltinDriver) -> Result<(), String> {
        let mut kept = self.writing()?;
        kept.removed.retain(|had| *had != driver);
        Ok(())
    }

    fn add_custom(&self, driver: CustomDriver) -> Result<(), String> {
        let mut kept = self.writing()?;
        kept.custom.push(driver);
        Ok(())
    }

    fn update_custom(&self, previous_name: &str, driver: CustomDriver) -> Result<(), String> {
        let mut kept = self.writing()?;
        if let Some(existing) = kept
            .custom
            .iter_mut()
            .find(|had| same_name(&had.name, previous_name))
        {
            *existing = driver;
        }
        Ok(())
    }

    fn remove_custom(&self, name: &str) -> Result<(), String> {
        let mut kept = self.writing()?;
        kept.custom.retain(|had| !same_name(&had.name, name));
        Ok(())
    }

    fn acknowledge_custom_driver_warning(&self) -> Result<(), String> {
        let mut kept = self.writing()?;
        kept.warn_custom = false;
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use crate::ShellProtocol;

    use super::*;

    #[test]
    fn builtins_can_be_removed_and_restored_idempotently() {
        let store = RememberedDrivers::default();

        store.remove_builtin(BuiltinDriver::Cmd).expect("removes");
        store.remove_builtin(BuiltinDriver::Cmd).expect("once");
        assert_eq!(store.removed_builtins(), vec![BuiltinDriver::Cmd]);

        store.restore_builtin(BuiltinDriver::Cmd).expect("restores");
        assert!(store.removed_builtins().is_empty());
    }

    #[test]
    fn custom_drivers_update_and_remove_without_case() {
        let store = RememberedDrivers::default();
        store
            .add_custom(CustomDriver {
                name: "Work Pwsh".to_owned(),
                program: r"D:\pwsh.exe".to_owned(),
                protocol: ShellProtocol::PowerShell,
            })
            .expect("adds");

        store
            .update_custom(
                "work pwsh",
                CustomDriver {
                    name: "Work Pwsh 7".to_owned(),
                    program: r"D:\pwsh7.exe".to_owned(),
                    protocol: ShellProtocol::PowerShell,
                },
            )
            .expect("updates");
        assert_eq!(store.custom_drivers()[0].name, "Work Pwsh 7");

        store.remove_custom("WORK PWSH 7").expect("removes");
        assert!(store.custom_drivers().is_empty());
    }
}
