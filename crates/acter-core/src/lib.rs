//! Acter domain crate: entities, policies, ports, services and the IPC protocol
//! types. Facade: this file only declares modules and re-exports the public API.
#![warn(unreachable_pub)]

mod controllers;
mod entities;
mod policies;
mod ports;
mod services;

pub use controllers::{Requests, SessionActor, SessionInput, Wake};
pub use entities::{
    AcceptedHostKey, Announcement, AttemptId, BuiltinDriver, Colour, CommandId, ConnectAnswer,
    ConnectQuestion, ConnectStep, Connectable, Connected, ConnectionKind, ConnectionState,
    CustomDriver, DriverCapabilities, DriverEntry, DriverId, DriverTargetKind, DriversSnapshot,
    ExitCode, FORMAT, Fault, HostKeyOrigin, Integration, Key, KeyAck, KeyPress, LaunchRequest,
    LineId, LineOwner, LineRevision, MarkerSupport, MenuAction, Mode, Osc133Marker, PacingConfig,
    PacingState, PathStanding, ProfileId, Provenance, SavedConnection, SavedConnections, SavedRow,
    SavedTarget, Screen, SessionEvent, SessionId, SessionIntent, SessionSetup, SessionState, SetUp,
    ShellInstall, ShellMarkers, ShellProtocol, Signer, StoredSettings, Style, StyleRun, SubmitAck,
    TerminalItem, Variant, Verdict, join_runs, no_such_connection, refused, same_name, slice_runs,
    validate_custom_driver,
};
pub use policies::{
    Anchor, Binding, BoundaryEvent, BoundaryTracker, Caret, Connection, FarEndAnswer, Keystroke,
    MenuItem, Region, RowChange, Standard, SystemMenu, TextSize, binding_for,
    capabilities_of_builtin, capabilities_of_protocol, catalogue, ended, far_end_row, key_bytes,
    measure, offered, offered_drivers, system_menu,
};
pub use ports::{
    Chosen, Clock, ConnectApi, ConnectQuestions, ConnectSink, ConnectionStore, Cursor, DriverStore,
    EventSink, Explained, HostKeyAnswer, HostKeyQuestion, HostKeyState, HostKeyStore, IF_YOU_SKIP,
    LoginShell, NeverExplained, NoDistributions, PasswordQuestion, ProgramAnswer, ProgramQuestion,
    RememberedConnections, RememberedDrivers, RememberedHostKeys, Secret, SessionApi,
    SessionFactory, SetupAnswer, SetupQuestion, ShellAdapter, ShellFacts, ShellLaunch, Signatures,
    SshQuestions, Started, StoredConnections, TerminalEngine, TerminalModes, ThisComputer, Timer,
    Transport, TransportError, Unasked, Unchecked,
};
pub use services::{ConnectService, Conversation, SessionLoop, SessionService, SessionStart};
