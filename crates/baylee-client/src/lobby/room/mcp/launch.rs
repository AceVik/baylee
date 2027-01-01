//! Registration text for the running desktop client. The only pairing
//! information supplied here is the public address displayed by the chair.
use baylee_client_core::deployment::{self, Deployment};
use std::path::Path;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub(crate) enum Format {
    #[default]
    Codex,
    Claude,
    Agy,
    Gemini,
    Stdio,
    Json,
}

#[derive(Clone, Copy)]
enum Shell {
    Posix,
    PowerShell,
}

impl Shell {
    fn quote(self, text: &str) -> String {
        let mut word = String::from("'");
        for ch in text.chars() {
            match (self, ch) {
                (Self::Posix, '\'') => word.push_str("'\\''"),
                // PowerShell treats typographic apostrophes as delimiters too.
                (Self::PowerShell, '\'' | '\u{2018}'..='\u{201b}') => {
                    word.push(ch);
                    word.push(ch);
                }
                _ => word.push(ch),
            }
        }
        word.push('\'');
        word
    }
}

pub(super) fn render(format: Format, seat: u8, id: &str) -> Option<String> {
    let path = std::env::current_exe().ok()?;
    let shell = if cfg!(windows) {
        Shell::PowerShell
    } else {
        Shell::Posix
    };
    let bin = executable(&path)?;
    if id.trim().is_empty() || !single_line(id) {
        return None;
    }
    let here = deployment::current();
    Some(registration(here, format, seat, id, bin, shell))
}

fn single_line(text: &str) -> bool {
    !text
        .chars()
        .any(|ch| ch.is_control() || matches!(ch, '\u{2028}' | '\u{2029}'))
}

// A moved or deleted executable and a path lossy in the clipboard encoding
// must never silently select another version from the user's PATH.
fn executable(path: &Path) -> Option<&str> {
    let bin = path.to_str()?;
    (path.is_absolute() && single_line(bin) && path.is_file()).then_some(bin)
}

fn registration(
    here: Deployment,
    format: Format,
    seat: u8,
    id: &str,
    bin: &str,
    shell: Shell,
) -> String {
    // A staging client's seat is found by a program of staging's alone, and stands beside
    // a live one's in the agent's own list.
    let (apart, args) = match here {
        Deployment::Live => ("", vec!["--mcp-seat"]),
        Deployment::Staging => ("-staging", vec![deployment::SWITCH, "--mcp-seat"]),
    };
    let asked = args.join(" ") + " ";
    let name = format!("baylee{apart}-p{}", u16::from(seat) + 1);
    // Keep the option terminator literal even when the CLI is a PowerShell shim.
    let (invoke, separator) = match shell {
        Shell::Posix => ("", "--"),
        Shell::PowerShell => ("& ", "'--'"),
    };
    let companion = || format!("{} {asked}{}", shell.quote(bin), shell.quote(id));
    match format {
        Format::Codex => format!("codex mcp add {name} {separator} {}", companion()),
        Format::Claude => {
            format!(
                "claude mcp add --transport stdio {name} {separator} {}",
                companion()
            )
        }
        Format::Agy => format!("agy mcp add {name} {separator} {}", companion()),
        // Gemini parses the executable before its option terminator.
        Format::Gemini => format!(
            "gemini mcp add {name} {} {separator} {asked}{}",
            shell.quote(bin),
            shell.quote(id)
        ),
        Format::Stdio => format!("{invoke}{}", companion()),
        Format::Json => {
            let args: Vec<&str> = args.into_iter().chain([id]).collect();
            serde_json::json!({"mcpServers": {(name): {"command": bin, "args": args}}}).to_string()
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn registration(format: Format, seat: u8, id: &str, bin: &str, shell: Shell) -> String {
        super::registration(Deployment::Live, format, seat, id, bin, shell)
    }

    /// The program an agent starts looks for its seat where this client put it.
    #[test]
    fn a_staging_clients_seat_is_registered_with_the_switch() {
        let of = |format| {
            let here = Deployment::Staging;
            super::registration(here, format, 1, "seat.1.2", "/opt/baylee", Shell::Posix)
        };
        let command = "'/opt/baylee' --staging --mcp-seat 'seat.1.2'";
        assert_eq!(of(Format::Stdio), command);
        assert_eq!(
            of(Format::Codex),
            format!("codex mcp add baylee-staging-p2 -- {command}")
        );
        assert!(of(Format::Gemini).ends_with("-- --staging --mcp-seat 'seat.1.2'"));
        let json: serde_json::Value = serde_json::from_str(&of(Format::Json)).unwrap();
        assert_eq!(
            json["mcpServers"]["baylee-staging-p2"]["args"],
            serde_json::json!(["--staging", "--mcp-seat", "seat.1.2"])
        );
    }

    #[test]
    fn posix_registrations_pass_the_bundle_executable_as_one_argument() {
        let bin = "/Applications/O'Brien $HOME.app/Contents/MacOS/Baylee";
        let command =
            r"'/Applications/O'\''Brien $HOME.app/Contents/MacOS/Baylee' --mcp-seat 'seat.1.2'";
        let render = |format| registration(format, 1, "seat.1.2", bin, Shell::Posix);
        assert_eq!(render(Format::Stdio), command);
        assert_eq!(
            render(Format::default()),
            format!("codex mcp add baylee-p2 -- {command}")
        );
        assert_eq!(
            render(Format::Claude),
            format!("claude mcp add --transport stdio baylee-p2 -- {command}")
        );
    }

    #[test]
    fn powershell_only_invokes_the_quoted_path_directly_for_stdio() {
        let bin = r"C:\Jack's & Jill’s\$(test)\Baylee.exe";
        let command = r"'C:\Jack''s & Jill’’s\$(test)\Baylee.exe' --mcp-seat 'seat.7.3'";
        let render = |format| registration(format, 7, "seat.7.3", bin, Shell::PowerShell);
        assert_eq!(render(Format::Stdio), format!("& {command}"));
        assert_eq!(
            render(Format::Codex),
            format!("codex mcp add baylee-p8 '--' {command}")
        );
        assert_eq!(
            render(Format::Claude),
            format!("claude mcp add --transport stdio baylee-p8 '--' {command}")
        );
    }

    #[test]
    fn agent_flags_are_forwarded_to_the_companion_by_each_cli() {
        for (shell, sep) in [(Shell::PowerShell, "'--'"), (Shell::Posix, "--")] {
            let render = |f| registration(f, 2, "seat.2.3", "/My Games/Baylee", shell);
            assert_eq!(
                render(Format::Agy),
                format!("agy mcp add baylee-p3 {sep} '/My Games/Baylee' --mcp-seat 'seat.2.3'")
            );
            assert_eq!(
                render(Format::Gemini),
                format!("gemini mcp add baylee-p3 '/My Games/Baylee' {sep} --mcp-seat 'seat.2.3'")
            );
        }
    }

    #[test]
    fn json_preserves_exact_arguments_without_shell_syntax() {
        let bin = r"C:\Games\Baylee Dev\client.exe";
        let id = "quoted\"address";
        let value: serde_json::Value =
            serde_json::from_str(&registration(Format::Json, 2, id, bin, Shell::PowerShell))
                .unwrap();
        assert_eq!(
            value,
            serde_json::json!({"mcpServers": {"baylee-p3": {
                "command": bin, "args": ["--mcp-seat", id]
            }}})
        );
    }

    #[test]
    fn an_unusable_path_or_address_never_falls_back_to_path_search() {
        let exe = std::env::current_exe().unwrap();
        assert_eq!(executable(&exe), exe.to_str());
        assert!(executable(Path::new("baylee-client")).is_none());
        assert!(executable(&exe.join("missing")).is_none());
        assert!(!single_line("/apps/line\nbreak"));
        assert!(render(Format::Json, 1, "").is_none());
        assert!(render(Format::Codex, 1, "seat.1.2\r\nnext").is_none());
    }
}
