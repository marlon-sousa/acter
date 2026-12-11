//! Entity/value: built-in and custom drivers, the shell protocols Acter speaks, and their
//! declared capabilities.

use serde::{Deserialize, Serialize};
use specta::Type;

use crate::refused;

const EMPTY_PROGRAM: &str = "A custom driver needs the path to a program.";

/// Which communication protocol Acter uses for a shell or custom executable.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize, Type)]
pub enum ShellProtocol {
    Cmd,
    PowerShell,
    Bash,
    Zsh,
    Sh,
    Plain,
}

impl ShellProtocol {
    pub fn label(self) -> &'static str {
        match self {
            Self::Cmd => "Command Prompt",
            Self::PowerShell => "PowerShell",
            Self::Bash => "Bash",
            Self::Zsh => "Zsh",
            Self::Sh => "POSIX sh",
            Self::Plain => "Plain",
        }
    }

    /// Name passed to post-connect setup lookup; `None` for local-only or unmarked protocols.
    pub fn setup_shell(self) -> Option<&'static str> {
        match self {
            Self::Bash => Some("bash"),
            Self::Zsh => Some("zsh"),
            Self::Sh => Some("sh"),
            Self::Cmd | Self::PowerShell | Self::Plain => None,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize, Type)]
pub enum BuiltinDriver {
    Cmd,
    WindowsPowerShell,
    PowerShellSeven,
    GitBash,
    Wsl,
    Terminal,
    Ssh,
}

impl BuiltinDriver {
    pub fn label(self) -> &'static str {
        match self {
            Self::Cmd => "Command Prompt",
            Self::WindowsPowerShell => "Windows PowerShell",
            Self::PowerShellSeven => "PowerShell 7",
            Self::GitBash => "Git Bash",
            Self::Wsl => "WSL",
            Self::Terminal => "Terminal",
            Self::Ssh => "SSH",
        }
    }

    /// Executable file name to probe on the host; empty when probed another way or built in.
    pub fn program(self) -> &'static str {
        match self {
            Self::Cmd => "cmd.exe",
            Self::WindowsPowerShell => "powershell.exe",
            Self::PowerShellSeven => "pwsh.exe",
            Self::GitBash => "bash.exe",
            Self::Wsl => "wsl.exe",
            Self::Terminal | Self::Ssh => "",
        }
    }

    pub fn protocol(self) -> Option<ShellProtocol> {
        match self {
            Self::Cmd => Some(ShellProtocol::Cmd),
            Self::WindowsPowerShell | Self::PowerShellSeven => Some(ShellProtocol::PowerShell),
            Self::GitBash => Some(ShellProtocol::Bash),
            Self::Wsl | Self::Terminal | Self::Ssh => None,
        }
    }

    /// A command to type, never a GUI route described in prose.
    pub fn instructions(self) -> &'static str {
        match self {
            Self::Cmd => {
                "Command Prompt is missing from this Windows installation. It is part of \
                 Windows itself, so this usually means the system files are damaged. Run \
                 sfc /scannow from an administrator Command Prompt to check them."
            }
            Self::WindowsPowerShell => {
                "Windows PowerShell is missing from this Windows installation. It ships \
                 with Windows, so this usually means it was removed as an optional \
                 feature. Reinstall it from Settings, under System, Optional features."
            }
            Self::PowerShellSeven => {
                "PowerShell 7 is not installed. It is a separate product from the Windows \
                 PowerShell that ships with Windows. Install it by running winget install \
                 Microsoft.PowerShell from any terminal."
            }
            Self::GitBash => {
                "Git Bash is not installed. Install Git for Windows by running winget install \
                 Git.Git from any terminal."
            }
            Self::Wsl => {
                "No WSL distribution is installed. WSL runs Linux inside Windows, and needs \
                 a distribution before there is anything to connect to. Install one by \
                 running wsl --install from an administrator Command Prompt, then restart \
                 the computer when it asks."
            }
            Self::Terminal => {
                "This Mac lists no shells an account can log in to. That list is the file \
                 /etc/shells, and a macOS install always has one, so this usually means the \
                 file has been emptied or replaced. Run cat /etc/shells in any terminal to \
                 see what it holds."
            }
            Self::Ssh => {
                "SSH is built into Acter, so it cannot be missing. If a connection will not \
                 start, the reason is with the server or the network rather than with this \
                 computer."
            }
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Type)]
pub enum MarkerSupport {
    None,
    PromptAndCommandLine,
    PromptCommandLineAndExitCode,
    Full,
    ProbedAtConnect,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Type)]
pub enum DriverTargetKind {
    None,
    WslDistribution,
    Ssh,
    MacosShell,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Type)]
pub struct DriverCapabilities {
    pub markers: MarkerSupport,
    pub launch_env: bool,
    pub probes_far_end_shell: bool,
    pub target_kind: DriverTargetKind,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, Type)]
pub struct CustomDriver {
    pub name: String,
    pub program: String,
    pub protocol: ShellProtocol,
}

/// Validates a custom driver using the speakable connection name rule and a non-empty program.
pub fn validate_custom_driver(driver: &CustomDriver) -> Result<CustomDriver, String> {
    let name = driver.name.trim();
    if let Some(why) = refused(name) {
        return Err(why.to_owned());
    }
    let program = driver.program.trim();
    if program.is_empty() {
        return Err(EMPTY_PROGRAM.to_owned());
    }
    Ok(CustomDriver {
        name: name.to_owned(),
        program: program.to_owned(),
        protocol: driver.protocol,
    })
}

#[derive(Debug, Clone, PartialEq, Eq, Hash, Serialize, Deserialize, Type)]
#[serde(tag = "driver")]
pub enum DriverId {
    Builtin { builtin: BuiltinDriver },
    Custom { name: String },
}

impl DriverId {
    pub fn label(&self) -> String {
        match self {
            Self::Builtin { builtin } => builtin.label().to_owned(),
            Self::Custom { name } => name.clone(),
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, Type)]
pub struct DriverEntry {
    pub id: DriverId,
    pub label: String,
    pub available: bool,
    pub program: Option<String>,
    pub instructions: Option<String>,
    pub capabilities: DriverCapabilities,
    pub protocol: Option<ShellProtocol>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, Type)]
pub struct DriversSnapshot {
    pub active: Vec<DriverEntry>,
    pub addable: Vec<DriverEntry>,
    pub warn_custom_driver_unverified: bool,
}

#[cfg(test)]
mod tests {
    use super::*;

    const EVERY_BUILTIN: [BuiltinDriver; 7] = [
        BuiltinDriver::Cmd,
        BuiltinDriver::WindowsPowerShell,
        BuiltinDriver::PowerShellSeven,
        BuiltinDriver::GitBash,
        BuiltinDriver::Wsl,
        BuiltinDriver::Terminal,
        BuiltinDriver::Ssh,
    ];

    const EVERY_PROTOCOL: [ShellProtocol; 6] = [
        ShellProtocol::Cmd,
        ShellProtocol::PowerShell,
        ShellProtocol::Bash,
        ShellProtocol::Zsh,
        ShellProtocol::Sh,
        ShellProtocol::Plain,
    ];

    #[test]
    fn every_builtin_has_unique_label_and_speakable_instructions() {
        let mut labels = Vec::new();
        for builtin in EVERY_BUILTIN {
            let label = builtin.label();
            assert!(!label.trim().is_empty());
            assert!(!labels.contains(&label), "{builtin:?} duplicates {label}");
            labels.push(label);

            let instructions = builtin.instructions();
            assert!(!instructions.trim().is_empty());
            assert!(instructions.ends_with('.'), "{builtin:?}: {instructions:?}");
        }
    }

    #[test]
    fn every_protocol_is_named() {
        for protocol in EVERY_PROTOCOL {
            assert!(!protocol.label().trim().is_empty());
        }
    }

    #[test]
    fn git_bash_instructions_name_a_command_that_can_be_typed() {
        assert!(
            BuiltinDriver::GitBash
                .instructions()
                .contains("winget install Git.Git")
        );
    }

    #[test]
    fn custom_driver_validation_trims_and_rejects_bad_inputs() {
        let valid = validate_custom_driver(&CustomDriver {
            name: "  Work PowerShell  ".to_owned(),
            program: r"  D:\tools\pwsh.exe  ".to_owned(),
            protocol: ShellProtocol::PowerShell,
        })
        .expect("valid driver");
        assert_eq!(valid.name, "Work PowerShell");
        assert_eq!(valid.program, r"D:\tools\pwsh.exe");

        assert!(
            validate_custom_driver(&CustomDriver {
                name: "   ".to_owned(),
                program: "pwsh.exe".to_owned(),
                protocol: ShellProtocol::PowerShell,
            })
            .is_err()
        );

        assert!(
            validate_custom_driver(&CustomDriver {
                name: "bad:name".to_owned(),
                program: "pwsh.exe".to_owned(),
                protocol: ShellProtocol::PowerShell,
            })
            .is_err()
        );

        assert_eq!(
            validate_custom_driver(&CustomDriver {
                name: "Custom".to_owned(),
                program: "  ".to_owned(),
                protocol: ShellProtocol::Plain,
            }),
            Err(EMPTY_PROGRAM.to_owned())
        );
    }

    #[test]
    fn driver_id_round_trips_through_serde() {
        for id in [
            DriverId::Builtin {
                builtin: BuiltinDriver::GitBash,
            },
            DriverId::Custom {
                name: "Work Bash".to_owned(),
            },
        ] {
            let json = serde_json::to_value(&id).expect("serializes");
            let back: DriverId = serde_json::from_value(json).expect("deserializes");
            assert_eq!(back, id);
        }
    }
}
