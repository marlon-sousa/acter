//! Adapter: the driver Tauri routers, each delegating to `ConnectApi` in managed state.

use acter_core::{BuiltinDriver, CustomDriver, DriversSnapshot};
use tauri::{State, command};

use crate::container::AppState;

#[command]
pub(crate) fn drivers(state: State<'_, AppState>) -> DriversSnapshot {
    state.connect.drivers()
}

#[command]
pub(crate) fn remove_builtin_driver(
    state: State<'_, AppState>,
    driver: BuiltinDriver,
) -> Result<String, String> {
    state.connect.remove_builtin_driver(driver)
}

#[command]
pub(crate) fn add_builtin_driver(
    state: State<'_, AppState>,
    driver: BuiltinDriver,
) -> Result<String, String> {
    state.connect.add_builtin_driver(driver)
}

#[command]
pub(crate) fn add_custom_driver(
    state: State<'_, AppState>,
    driver: CustomDriver,
) -> Result<String, String> {
    state.connect.add_custom_driver(driver)
}

#[command]
pub(crate) fn update_custom_driver(
    state: State<'_, AppState>,
    previous_name: String,
    driver: CustomDriver,
) -> Result<String, String> {
    state.connect.update_custom_driver(&previous_name, driver)
}

#[command]
pub(crate) fn remove_custom_driver(
    state: State<'_, AppState>,
    name: String,
) -> Result<String, String> {
    state.connect.remove_custom_driver(&name)
}

#[command]
pub(crate) fn acknowledge_custom_driver_warning(state: State<'_, AppState>) -> Result<(), String> {
    state.connect.acknowledge_custom_driver_warning()
}
