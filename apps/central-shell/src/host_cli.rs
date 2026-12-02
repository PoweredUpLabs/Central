//! Host CLI flags for the Central desktop binary (`central` / `central-shell`).
//!
//! Kept free of Slint so unit tests can exercise parsing without a display.

use std::path::PathBuf;

/// Parsed launch flags for the desktop host.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct HostCli {
    /// `--version` — print the package version and exit.
    pub print_version: bool,
    /// `--print-paths` — print XDG dirs + vault path and exit.
    pub print_paths: bool,
    /// `--data-dir <path>` — override the vault data directory.
    pub data_dir: Option<PathBuf>,
    /// `--reset-vault` — wipe and re-seed the local vault on start.
    pub reset_vault: bool,
    /// `--installed` — open the installed-surfaces host instead of the shell.
    pub installed: bool,
    /// First `central://…` argument, forwarded to a running instance when present.
    pub forward_link: Option<String>,
}

impl HostCli {
    /// Parse argv-style arguments (without the program name).
    pub fn parse<I, S>(args: I) -> Self
    where
        I: IntoIterator<Item = S>,
        S: AsRef<str>,
    {
        let mut print_version = false;
        let mut print_paths = false;
        let mut data_dir = None;
        let mut reset_vault = false;
        let mut installed = false;
        let mut forward_link = None;
        let mut awaiting_data_dir = false;

        for arg in args {
            let arg = arg.as_ref();
            if awaiting_data_dir {
                data_dir = Some(PathBuf::from(arg));
                awaiting_data_dir = false;
                continue;
            }
            match arg {
                "--version" | "-V" => print_version = true,
                "--print-paths" => print_paths = true,
                "--data-dir" => awaiting_data_dir = true,
                "--reset-vault" => reset_vault = true,
                "--installed" => installed = true,
                other if other.starts_with("--data-dir=") => {
                    data_dir = Some(PathBuf::from(
                        other.trim_start_matches("--data-dir=").to_string(),
                    ));
                }
                other if other.starts_with("central://") && forward_link.is_none() => {
                    forward_link = Some(other.to_string());
                }
                _ => {}
            }
        }

        Self {
            print_version,
            print_paths,
            data_dir,
            reset_vault,
            installed,
            forward_link,
        }
    }
}

/// Format the four XDG directories plus the vault path for `--print-paths`.
pub fn format_print_paths(dirs: &crate::host_linux::AppDirs, vault: &std::path::Path) -> String {
    format!(
        "data={}\nconfig={}\nstate={}\ncache={}\nvault={}\n",
        dirs.data.display(),
        dirs.config.display(),
        dirs.state.display(),
        dirs.cache.display(),
        vault.display()
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_version_print_paths_and_data_dir() {
        let cli = HostCli::parse([
            "--version",
            "--print-paths",
            "--data-dir",
            "/tmp/central-vault",
        ]);
        assert!(cli.print_version);
        assert!(cli.print_paths);
        assert_eq!(
            cli.data_dir.as_deref(),
            Some(std::path::Path::new("/tmp/central-vault"))
        );
    }
}
