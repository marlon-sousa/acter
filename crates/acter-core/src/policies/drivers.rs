//! Policy: which built-in drivers an operating system offers and what each communication type
//! supports.

use crate::{BuiltinDriver, DriverCapabilities, DriverTargetKind, MarkerSupport, ShellProtocol};

const ON_WINDOWS: &[BuiltinDriver] = &[
    BuiltinDriver::Cmd,
    BuiltinDriver::WindowsPowerShell,
    BuiltinDriver::PowerShellSeven,
    BuiltinDriver::GitBash,
    BuiltinDriver::Wsl,
    BuiltinDriver::Ssh,
];

const ON_MACOS: &[BuiltinDriver] = &[BuiltinDriver::Terminal, BuiltinDriver::Ssh];

pub fn offered_drivers(os: &str) -> &'static [BuiltinDriver] {
    match os {
        "windows" => ON_WINDOWS,
        "macos" => ON_MACOS,
        _ => &[],
    }
}

pub fn capabilities_of_protocol(protocol: ShellProtocol) -> DriverCapabilities {
    let markers = match protocol {
        ShellProtocol::Cmd => MarkerSupport::PromptAndCommandLine,
        ShellProtocol::PowerShell | ShellProtocol::Bash | ShellProtocol::Zsh => MarkerSupport::Full,
        ShellProtocol::Sh => MarkerSupport::PromptCommandLineAndExitCode,
        ShellProtocol::Plain => MarkerSupport::None,
    };
    DriverCapabilities {
        markers,
        launch_env: true,
        probes_far_end_shell: false,
        target_kind: DriverTargetKind::None,
    }
}

pub fn capabilities_of_builtin(builtin: BuiltinDriver) -> DriverCapabilities {
    match builtin.protocol() {
        Some(protocol) => capabilities_of_protocol(protocol),
        None => match builtin {
            BuiltinDriver::Wsl => DriverCapabilities {
                markers: MarkerSupport::ProbedAtConnect,
                launch_env: false,
                probes_far_end_shell: true,
                target_kind: DriverTargetKind::WslDistribution,
            },
            BuiltinDriver::Ssh => DriverCapabilities {
                markers: MarkerSupport::ProbedAtConnect,
                launch_env: false,
                probes_far_end_shell: true,
                target_kind: DriverTargetKind::Ssh,
            },
            BuiltinDriver::Terminal => DriverCapabilities {
                markers: MarkerSupport::ProbedAtConnect,
                launch_env: true,
                probes_far_end_shell: false,
                target_kind: DriverTargetKind::MacosShell,
            },
            _ => unreachable!("every builtin without a protocol is handled above"),
        },
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn each_platform_offers_only_its_own_built_ins() {
        assert_eq!(
            offered_drivers("windows"),
            &[
                BuiltinDriver::Cmd,
                BuiltinDriver::WindowsPowerShell,
                BuiltinDriver::PowerShellSeven,
                BuiltinDriver::GitBash,
                BuiltinDriver::Wsl,
                BuiltinDriver::Ssh,
            ]
        );
        assert_eq!(
            offered_drivers("macos"),
            &[BuiltinDriver::Terminal, BuiltinDriver::Ssh]
        );
        assert!(offered_drivers("linux").is_empty());
    }

    #[test]
    fn protocol_capabilities_reflect_what_each_shell_supports() {
        assert_eq!(
            capabilities_of_protocol(ShellProtocol::Cmd).markers,
            MarkerSupport::PromptAndCommandLine
        );
        assert_eq!(
            capabilities_of_protocol(ShellProtocol::PowerShell).markers,
            MarkerSupport::Full
        );
        assert_eq!(
            capabilities_of_protocol(ShellProtocol::Bash).markers,
            MarkerSupport::Full
        );
        assert_eq!(
            capabilities_of_protocol(ShellProtocol::Zsh).markers,
            MarkerSupport::Full
        );
        assert_eq!(
            capabilities_of_protocol(ShellProtocol::Sh).markers,
            MarkerSupport::PromptCommandLineAndExitCode
        );
        assert_eq!(
            capabilities_of_protocol(ShellProtocol::Plain).markers,
            MarkerSupport::None
        );
    }

    #[test]
    fn builtin_capabilities_distinguish_local_and_probed_targets() {
        let wsl = capabilities_of_builtin(BuiltinDriver::Wsl);
        assert_eq!(wsl.markers, MarkerSupport::ProbedAtConnect);
        assert!(wsl.probes_far_end_shell);
        assert_eq!(wsl.target_kind, DriverTargetKind::WslDistribution);

        let ssh = capabilities_of_builtin(BuiltinDriver::Ssh);
        assert_eq!(ssh.markers, MarkerSupport::ProbedAtConnect);
        assert!(ssh.probes_far_end_shell);
        assert_eq!(ssh.target_kind, DriverTargetKind::Ssh);

        let terminal = capabilities_of_builtin(BuiltinDriver::Terminal);
        assert_eq!(terminal.target_kind, DriverTargetKind::MacosShell);

        assert_eq!(
            capabilities_of_builtin(BuiltinDriver::GitBash),
            capabilities_of_protocol(ShellProtocol::Bash)
        );
    }
}
