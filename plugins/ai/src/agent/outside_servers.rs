//! Outside MCP servers the owner has connected in Settings (`AGT.OBJ.110.404.DSK`, #142).
//!
//! One server per line: `slug | program | arguments`. The arguments are split on spaces, so
//! an argument with a space is not supported yet. Each line starts an owner-installed program
//! under the child supervisor and handshakes with it over its pipes. A server that fails to
//! start or answer is skipped, and the rest still connect.

use std::collections::HashSet;
use std::time::Duration;

use super::children::{ChildSpec, ChildSupervisor, SupervisedChild};
use super::mcp_client::{valid_slug, OfferedTool, OutsideError, OutsideServer};

/// Settings key for the server list (one server per line).
pub const SETTING_OUTSIDE_SERVERS: &str = "outside.servers";

/// How long one server gets to start and list its tools.
pub const CONNECT_TIMEOUT: Duration = Duration::from_secs(10);

/// One parsed line of the server list.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct OutsideServerConfig {
    pub slug: String,
    pub program: String,
    pub args: Vec<String>,
}

/// Parse the server list. Blank lines and lines starting with `#` are ignored. A bad line is
/// an error that names the line, so the owner can fix it in Settings.
pub fn parse(text: &str) -> Result<Vec<OutsideServerConfig>, String> {
    let mut out = Vec::new();
    let mut slugs = HashSet::new();
    for (index, raw) in text.lines().enumerate() {
        let line = raw.trim();
        if line.is_empty() || line.starts_with('#') {
            continue;
        }
        let number = index + 1;
        let parts: Vec<&str> = line.splitn(3, '|').map(str::trim).collect();
        if parts.len() < 2 {
            return Err(format!("line {number}: use `slug | program | arguments`"));
        }
        let slug = parts[0];
        if !valid_slug(slug) {
            return Err(format!(
                "line {number}: slug `{slug}` must use lowercase letters, digits and hyphens"
            ));
        }
        if !slugs.insert(slug.to_string()) {
            return Err(format!("line {number}: slug `{slug}` is listed twice"));
        }
        let program = parts[1];
        if program.is_empty() {
            return Err(format!("line {number}: program is empty"));
        }
        let args = parts
            .get(2)
            .map(|a| a.split_whitespace().map(str::to_string).collect())
            .unwrap_or_default();
        out.push(OutsideServerConfig {
            slug: slug.to_string(),
            program: program.to_string(),
            args,
        });
    }
    Ok(out)
}

/// The servers that connected, with the tools they offer. Keep this alive while the tools are
/// in use: dropping it stops the programs.
pub struct OutsideConnections {
    supervisor: ChildSupervisor,
    servers: Vec<OutsideServer>,
    pub offered: Vec<OfferedTool>,
}

impl OutsideConnections {
    pub fn server_count(&self) -> usize {
        self.servers.len()
    }

    pub fn child_count(&self) -> usize {
        self.supervisor.live_count()
    }

    /// The connected server with this slug, to call its tools.
    pub fn server(&self, slug: &str) -> Option<&OutsideServer> {
        self.servers.iter().find(|s| s.slug() == slug)
    }

    /// Close every server and stop every program it started.
    pub async fn shutdown(self) {
        for server in self.servers {
            server.close().await;
        }
        let _ = self.supervisor.kill_all().await;
    }
}

/// Start and connect every configured server. A failed server is stopped and reported on
/// stderr; the others are kept.
pub async fn connect_all(configs: &[OutsideServerConfig]) -> OutsideConnections {
    let supervisor = ChildSupervisor::new();
    let mut servers = Vec::new();
    let mut offered = Vec::new();
    for cfg in configs {
        let spec = ChildSpec::new(&cfg.program).args(cfg.args.clone());
        let child = match supervisor.spawn(&spec) {
            Ok(child) => child,
            Err(err) => {
                eprintln!("outside MCP server `{}` did not start: {err:?}", cfg.slug);
                continue;
            }
        };
        let id = child.id;
        match connect_one(&cfg.slug, child).await {
            Ok((server, tools)) => {
                offered.extend(tools);
                servers.push(server);
            }
            Err(err) => {
                eprintln!("outside MCP server `{}` failed: {err}", cfg.slug);
                let _ = supervisor.kill(id).await;
            }
        }
    }
    OutsideConnections {
        supervisor,
        servers,
        offered,
    }
}

static RUNTIME: std::sync::OnceLock<tokio::runtime::Runtime> = std::sync::OnceLock::new();

/// The runtime the outside servers run on. Their pipes stay open while the window is up, so the
/// runtime lives for the whole process.
fn runtime() -> &'static tokio::runtime::Runtime {
    RUNTIME.get_or_init(|| {
        tokio::runtime::Builder::new_multi_thread()
            .worker_threads(2)
            .thread_name("outside-mcp")
            .enable_all()
            .build()
            .expect("outside MCP runtime should start")
    })
}

/// Read the server list from Settings and connect it. This blocks the calling thread for up to
/// [`CONNECT_TIMEOUT`] per server, so call it when a window opens, not per click. It skips
/// connecting when called from inside a tokio runtime, since blocking there would panic.
pub fn connect_from_settings(host: &dyn central_plugin_sdk::Host) -> OutsideConnections {
    use central_plugin_sdk::SettingValue;
    let text = match host.setting(SETTING_OUTSIDE_SERVERS) {
        Some(SettingValue::Text(text)) => text,
        _ => String::new(),
    };
    let configs = match parse(&text) {
        Ok(configs) => configs,
        Err(err) => {
            eprintln!("outside MCP servers not connected: {err}");
            Vec::new()
        }
    };
    if configs.is_empty() {
        return connect_none();
    }
    if tokio::runtime::Handle::try_current().is_ok() {
        eprintln!("outside MCP servers not connected: called inside a runtime");
        return connect_none();
    }
    runtime().block_on(connect_all(&configs))
}

fn connect_none() -> OutsideConnections {
    OutsideConnections {
        supervisor: ChildSupervisor::new(),
        servers: Vec::new(),
        offered: Vec::new(),
    }
}

async fn connect_one(
    slug: &str,
    child: SupervisedChild,
) -> Result<(OutsideServer, Vec<OfferedTool>), String> {
    let SupervisedChild { stdin, stdout, .. } = child;
    let work = async {
        let server = OutsideServer::connect(slug, stdout, stdin).await?;
        let tools = server.offered_tools().await?;
        Ok::<_, OutsideError>((server, tools))
    };
    match tokio::time::timeout(CONNECT_TIMEOUT, work).await {
        Ok(Ok(pair)) => Ok(pair),
        Ok(Err(err)) => Err(err.to_string()),
        Err(_) => Err("timed out".to_string()),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn agt_obj_110_404_outside_servers_parse_reads_lines() {
        let text = "# comment\n\nnotes | npx | -y notes-mcp\nfiles|uvx\n";
        let parsed = parse(text).unwrap();
        assert_eq!(parsed.len(), 2);
        assert_eq!(parsed[0].slug, "notes");
        assert_eq!(parsed[0].program, "npx");
        assert_eq!(parsed[0].args, vec!["-y", "notes-mcp"]);
        assert_eq!(parsed[1].slug, "files");
        assert!(parsed[1].args.is_empty());
    }

    #[test]
    fn agt_obj_110_404_outside_servers_parse_rejects_bad_lines() {
        assert!(parse("notes").unwrap_err().contains("line 1"));
        assert!(parse("Bad_Slug | npx").unwrap_err().contains("slug"));
        assert!(parse("a | npx\na | uvx").unwrap_err().contains("twice"));
        assert!(parse("a |   ").unwrap_err().contains("program"));
        assert_eq!(parse("").unwrap(), Vec::new());
    }

    #[test]
    fn agt_obj_110_404_outside_servers_missing_program_is_skipped() {
        let configs = parse("ghost | central-no-such-program-xyz").unwrap();
        let connections = runtime().block_on(connect_all(&configs));
        assert_eq!(connections.server_count(), 0);
        assert!(connections.offered.is_empty());
        assert_eq!(connections.child_count(), 0);
    }

    /// Starts a real stdio MCP server (a Node script in the repo), handshakes, lists its tool
    /// and calls it. Skipped when `node` is not installed.
    #[test]
    fn agt_obj_110_404_outside_servers_connects_a_real_stdio_server() {
        if std::process::Command::new("node")
            .arg("--version")
            .output()
            .is_err()
        {
            return;
        }
        let script = concat!(
            env!("CARGO_MANIFEST_DIR"),
            "/tests/fixtures/fake_outside_mcp.js"
        );
        let configs = parse(&format!("fake | node | {script}")).unwrap();
        let connections = runtime().block_on(connect_all(&configs));
        assert_eq!(connections.server_count(), 1);
        let names: Vec<&str> = connections
            .offered
            .iter()
            .map(|t| t.name.as_str())
            .collect();
        assert_eq!(names, vec!["fake_echo"]);
        let server = connections.server("fake").expect("fake server connected");
        let reply = runtime()
            .block_on(server.call("echo", serde_json::json!({"text": "hi"})))
            .unwrap();
        assert!(reply.contains("echo: hi"), "reply was {reply:?}");
        runtime().block_on(connections.shutdown());
    }
}
