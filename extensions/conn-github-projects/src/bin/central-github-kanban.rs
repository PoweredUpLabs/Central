//! CLI for GitHub Projects ↔ Grok Build Kanban bridge (`PLG.GIT.610.201.DSK`).

use std::fs;
use std::path::PathBuf;

use clap::{Parser, Subcommand};
use conn_github_projects::{
    parse_board_items, parse_project_response, reconcile_board_with_grok, GitHubGraphqlClient,
    GrokTaskExport,
};
use tracing::info;

#[derive(Parser)]
#[command(name = "central-github-kanban")]
#[command(about = "GitHub Projects v2 sync bridge for Central / Grok Build Kanban")]
struct Cli {
    #[command(subcommand)]
    command: Commands,
}

#[derive(Subcommand)]
enum Commands {
    /// Fetch Projects v2 board via GraphQL (requires CENTRAL_GITHUB_TOKEN or --token).
    Pull {
        #[arg(long, default_value = "PoweredUpLabs")]
        owner: String,
        #[arg(long, default_value_t = 1)]
        project_number: u32,
        #[arg(long, env = "CENTRAL_GITHUB_TOKEN")]
        token: Option<String>,
        #[arg(long, default_value = "kanban-pull.json")]
        out: PathBuf,
    },
    /// Merge GitHub pull JSON with Grok task export → reconcile report for coordinator.
    Reconcile {
        #[arg(long)]
        github: PathBuf,
        #[arg(long)]
        grok: PathBuf,
        #[arg(long, default_value = "kanban-reconcile.json")]
        out: PathBuf,
    },
    /// Parse a saved GraphQL data file into unified Kanban JSON (no network).
    ExportUnified {
        #[arg(long)]
        github: PathBuf,
        #[arg(long, default_value = "kanban-unified.json")]
        out: PathBuf,
    },
}

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    tracing_subscriber::fmt::init();
    let cli = Cli::parse();
    match cli.command {
        Commands::Pull {
            owner,
            project_number,
            token,
            out,
        } => {
            let token = token.ok_or("set CENTRAL_GITHUB_TOKEN or pass --token")?;
            let client = GitHubGraphqlClient::new(token);
            let data = client
                .user_project_by_number(&owner, project_number)
                .await?;
            fs::write(&out, serde_json::to_string_pretty(&data)?)?;
            if let Some((id, title, items)) = parse_project_response(&data) {
                info!(project_id = %id, title = %title, items = items.len(), path = %out.display(), "pulled board");
            }
        }
        Commands::Reconcile { github, grok, out } => {
            let gh_data: serde_json::Value = serde_json::from_str(&fs::read_to_string(github)?)?;
            let (_, _, board) = parse_project_response(&gh_data).unwrap_or_default();
            let grok_tasks: Vec<GrokTaskExport> =
                serde_json::from_str(&fs::read_to_string(grok)?)?;
            let rows = reconcile_board_with_grok(&board, &grok_tasks);
            fs::write(&out, serde_json::to_string_pretty(&rows)?)?;
            info!(rows = rows.len(), path = %out.display(), "wrote reconcile report");
        }
        Commands::ExportUnified { github, out } => {
            let gh_data: serde_json::Value = serde_json::from_str(&fs::read_to_string(github)?)?;
            let (_, _, board) = parse_project_response(&gh_data).unwrap_or_default();
            let unified = parse_board_items(&board);
            fs::write(&out, serde_json::to_string_pretty(&unified)?)?;
            info!(items = unified.len(), path = %out.display(), "exported unified kanban");
        }
    }
    Ok(())
}