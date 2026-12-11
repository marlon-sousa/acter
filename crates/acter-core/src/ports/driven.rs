//! Facade over the driven ports: what the domain needs from the world.

mod clock;
mod connect_questions;
mod connect_sink;
mod connection_store;
mod driver_store;
mod event_sink;
mod explained;
mod host_key_store;
mod session_factory;
mod shell_adapter;
mod signatures;
mod ssh_questions;
mod terminal_engine;
mod this_computer;
mod transport;

pub use clock::{Clock, Timer};
pub use connect_questions::{
    ConnectQuestions, IF_YOU_SKIP, ProgramAnswer, ProgramQuestion, SetupAnswer, SetupQuestion,
};
pub use connect_sink::ConnectSink;
pub use connection_store::{ConnectionStore, RememberedConnections, StoredConnections};
pub use driver_store::{DriverStore, RememberedDrivers};
pub use event_sink::EventSink;
pub use explained::{Explained, NeverExplained};
pub use host_key_store::{HostKeyStore, RememberedHostKeys};
pub use session_factory::{Chosen, SessionFactory, Started};
pub use shell_adapter::{ShellAdapter, ShellFacts, ShellLaunch};
pub use signatures::{Signatures, Unchecked};
pub use ssh_questions::{
    HostKeyAnswer, HostKeyQuestion, HostKeyState, PasswordQuestion, Secret, SshQuestions, Unasked,
};
pub use terminal_engine::{Cursor, TerminalEngine, TerminalModes};
pub use this_computer::{LoginShell, NoDistributions, ThisComputer};
pub use transport::{Transport, TransportError};
