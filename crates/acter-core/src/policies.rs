//! Policy: pure domain computation, deterministic in → deterministic out. Facade over
//! the per-concept policy files; declares modules and re-exports their public API.

mod autoread;
mod boundary_tracker;
mod catalogue;
mod drivers;
mod far_end_row;
mod key_bytes;
mod keybindings;
mod spoken;
mod system_menu;

pub(crate) use autoread::{
    PacingAction, on_command_end, on_output, on_user_input, on_wake, verdict,
};
pub use autoread::{TextSize, measure};
pub use boundary_tracker::{BoundaryEvent, BoundaryTracker, Region};
pub use catalogue::{Connection, catalogue, offered};
pub use drivers::{capabilities_of_builtin, capabilities_of_protocol, offered_drivers};
pub use far_end_row::{Anchor, Caret, FarEndAnswer, Keystroke, RowChange, far_end_row};
pub use key_bytes::key_bytes;
pub use keybindings::{Binding, binding_for};
pub use spoken::ended;
pub use system_menu::{MenuItem, Standard, SystemMenu, system_menu};
