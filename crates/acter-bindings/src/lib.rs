//! Policy: renders `ui/src/protocol.ts` from the `acter-core` IPC types; its test writes the file,
//! and CI fails on a `git diff` of the result.

use acter_core::{
    AttemptId, BuiltinDriver, CommandId, ConnectAnswer, ConnectQuestion, ConnectStep, Connectable,
    Connected, ConnectionKind, ConnectionState, CustomDriver, DriverCapabilities, DriverEntry,
    DriverId, DriverTargetKind, DriversSnapshot, ExitCode, Key, KeyAck, KeyPress, LaunchRequest,
    LineId, LineOwner, LineRevision, MarkerSupport, MenuAction, Mode, ProfileId, SavedConnections,
    SavedRow, SessionEvent, SessionId, SetUp, ShellProtocol, SubmitAck, Variant,
};
use specta::Types;
use specta_typescript::Typescript;

const HEADER: &str = "\
// GENERATED — do not edit by hand.
// Source of truth: acter-core IPC types (crates/acter-core/src/entities/).
// Regenerate: cargo test -p acter-bindings";

pub fn render() -> String {
    // A type no other registered type references, such as `LineOwner` or `SetUp`, is emitted
    // only because it is registered here.
    let types = Types::default()
        .register::<SessionEvent>()
        .register::<SubmitAck>()
        .register::<KeyPress>()
        .register::<Key>()
        .register::<KeyAck>()
        .register::<LineOwner>()
        .register::<LineId>()
        .register::<LineRevision>()
        .register::<SessionId>()
        .register::<CommandId>()
        .register::<ExitCode>()
        .register::<Mode>()
        .register::<ConnectionState>()
        .register::<Connectable>()
        .register::<Variant>()
        .register::<Connected>()
        .register::<ProfileId>()
        .register::<ConnectionKind>()
        .register::<ShellProtocol>()
        .register::<BuiltinDriver>()
        .register::<MarkerSupport>()
        .register::<DriverTargetKind>()
        .register::<DriverCapabilities>()
        .register::<CustomDriver>()
        .register::<DriverId>()
        .register::<DriverEntry>()
        .register::<DriversSnapshot>()
        .register::<ConnectStep>()
        .register::<ConnectQuestion>()
        .register::<ConnectAnswer>()
        .register::<AttemptId>()
        .register::<SetUp>()
        .register::<MenuAction>()
        .register::<SavedConnections>()
        .register::<SavedRow>()
        .register::<LaunchRequest>();

    Typescript::default()
        .header(HEADER)
        .export(&types, specta_serde::Format)
        .expect("protocol types must export to TypeScript")
}

#[cfg(test)]
mod tests {
    use std::fs;
    use std::path::PathBuf;

    use super::*;

    const BINDINGS_PATH: &str = "../../ui/src/protocol.ts";

    #[test]
    fn protocol_bindings_are_up_to_date() {
        let path = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join(BINDINGS_PATH);
        // Written as rendered, LF, because .gitattributes pins the file to LF.
        fs::write(path, render().as_bytes())
            .expect("ui/src/protocol.ts must be writable by the generator");
    }
}
