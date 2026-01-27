use anyhow::Result;
use clap::{Parser, Subcommand, ValueEnum};

use pearls::commands::{
    blocked, children, close, complete, create, delete, dep, init, label, list, ready, reopen,
    search, show, stats, update,
};
use pearls::completions;
use pearls::issue::{IssueType, Status};

#[derive(Clone, Copy, ValueEnum)]
enum CompletionShell {
    Bash,
    Zsh,
    Fish,
}

#[derive(Parser)]
#[command(name = "pearl")]
#[command(author, version, about = "A simple, daemon-less issue tracker", long_about = None)]
struct Cli {
    #[command(subcommand)]
    command: Commands,
}

#[derive(Subcommand)]
enum Commands {
    /// Initialize a new pearls repository
    Init,

    /// Create a new issue
    Create {
        /// Issue title
        title: String,

        /// Description (markdown)
        #[arg(short, long)]
        description: Option<String>,

        /// Priority (0-4, default: 2)
        #[arg(short, long, default_value = "2")]
        priority: u8,

        /// Issue type (bug, feature, task, epic)
        #[arg(short = 't', long = "type", default_value = "task")]
        issue_type: String,

        /// Assignee
        #[arg(short, long)]
        assignee: Option<String>,

        /// Labels (comma-separated)
        #[arg(short, long)]
        labels: Option<String>,

        /// Parent issue ID
        #[arg(long)]
        parent: Option<String>,

        /// Blocker issue ID (can be repeated)
        #[arg(long = "blocked-by")]
        blocked_by: Vec<String>,

        /// Output as JSON
        #[arg(long)]
        json: bool,
    },

    /// Show issue details
    Show {
        /// Issue ID
        id: String,

        /// Output as JSON
        #[arg(long)]
        json: bool,
    },

    /// Search issues by title and description
    Search {
        /// Search query
        query: String,

        /// Output as JSON
        #[arg(long)]
        json: bool,
    },

    /// List issues
    List {
        /// Filter by status (open, in_progress, closed)
        #[arg(short, long)]
        status: Option<String>,

        /// Filter by priority (0-4)
        #[arg(short, long)]
        priority: Option<u8>,

        /// Filter by type (bug, feature, task, epic)
        #[arg(short = 't', long = "type")]
        issue_type: Option<String>,

        /// Filter by assignee
        #[arg(short, long)]
        assignee: Option<String>,

        /// Filter by label
        #[arg(short, long)]
        label: Option<String>,

        /// Show children of this issue
        #[arg(long)]
        parent: Option<String>,

        /// Show only root issues (no parent)
        #[arg(long)]
        roots: bool,

        /// Output as JSON
        #[arg(long)]
        json: bool,
    },

    /// Update an issue
    Update {
        /// Issue ID
        id: String,

        /// New title
        #[arg(long)]
        title: Option<String>,

        /// New description
        #[arg(short, long)]
        description: Option<String>,

        /// New status (open, in_progress, closed)
        #[arg(short, long)]
        status: Option<String>,

        /// New priority (0-4)
        #[arg(short, long)]
        priority: Option<u8>,

        /// New type (bug, feature, task, epic)
        #[arg(short = 't', long = "type")]
        issue_type: Option<String>,

        /// New assignee
        #[arg(short, long)]
        assignee: Option<String>,

        /// Clear assignee
        #[arg(long)]
        clear_assignee: bool,

        /// New parent issue ID
        #[arg(long)]
        parent: Option<String>,

        /// Clear parent
        #[arg(long)]
        clear_parent: bool,

        /// Output as JSON
        #[arg(long)]
        json: bool,
    },

    /// Close issue(s)
    Close {
        /// Issue ID(s)
        ids: Vec<String>,

        /// Output as JSON
        #[arg(long)]
        json: bool,
    },

    /// Reopen a closed issue
    Reopen {
        /// Issue ID
        id: String,

        /// Output as JSON
        #[arg(long)]
        json: bool,
    },

    /// Delete issue(s)
    Delete {
        /// Issue ID(s)
        ids: Vec<String>,

        /// Force delete even if has children or dependents
        #[arg(short, long)]
        force: bool,

        /// Output as JSON
        #[arg(long)]
        json: bool,
    },

    /// Show issues ready to work on
    Ready {
        /// Maximum number of results
        #[arg(short, long, default_value = "10")]
        limit: usize,

        /// Filter by priority
        #[arg(short, long)]
        priority: Option<u8>,

        /// Filter by assignee
        #[arg(short, long)]
        assignee: Option<String>,

        /// Output as JSON
        #[arg(long)]
        json: bool,
    },

    /// Show blocked issues
    Blocked {
        /// Output as JSON
        #[arg(long)]
        json: bool,
    },

    /// Show children of an issue
    Children {
        /// Parent issue ID
        id: String,

        /// Show recursive tree
        #[arg(short, long)]
        recursive: bool,

        /// Output as JSON
        #[arg(long)]
        json: bool,
    },

    /// Manage dependencies
    Dep {
        #[command(subcommand)]
        action: DepCommands,
    },

    /// Manage labels
    Label {
        #[command(subcommand)]
        action: LabelCommands,
    },

    /// Show statistics
    Stats {
        /// Output as JSON
        #[arg(long)]
        json: bool,
    },

    /// Generate shell completions
    Completions {
        /// Shell to generate completions for
        #[arg(value_enum)]
        shell: CompletionShell,
    },

    /// Internal: generate dynamic completions for issue IDs
    #[command(hide = true)]
    #[command(name = "_complete")]
    Complete {
        /// Type of completion (currently only "ids")
        kind: String,

        /// Partial input to complete
        #[arg(default_value = "")]
        partial: String,

        /// Shell format (bash, zsh, fish)
        #[arg(short, long, default_value = "bash")]
        format: String,

        /// Only show issues with these statuses (comma-separated)
        #[arg(long)]
        only_status: Option<String>,

        /// Exclude issues with these statuses (comma-separated)
        #[arg(long)]
        exclude_status: Option<String>,
    },
}

#[derive(Subcommand)]
enum DepCommands {
    /// Add a dependency
    Add {
        /// Issue ID
        id: String,

        /// Issue that blocks this one
        #[arg(long = "blocked-by")]
        blocked_by: Option<String>,

        /// Related issue
        #[arg(long)]
        related: Option<String>,

        /// Output as JSON
        #[arg(long)]
        json: bool,
    },

    /// Remove a dependency
    Rm {
        /// Issue ID
        id: String,

        /// Remove blocker
        #[arg(long = "blocked-by")]
        blocked_by: Option<String>,

        /// Remove related link
        #[arg(long)]
        related: Option<String>,

        /// Output as JSON
        #[arg(long)]
        json: bool,
    },

    /// Show dependency tree
    Tree {
        /// Issue ID
        id: String,

        /// Output as JSON
        #[arg(long)]
        json: bool,
    },
}

#[derive(Subcommand)]
enum LabelCommands {
    /// Add label(s) to an issue
    Add {
        /// Issue ID
        id: String,

        /// Label(s) to add
        #[arg(required = true)]
        labels: Vec<String>,

        /// Output as JSON
        #[arg(long)]
        json: bool,
    },

    /// Remove label(s) from an issue
    Rm {
        /// Issue ID
        id: String,

        /// Label(s) to remove
        #[arg(required = true)]
        labels: Vec<String>,

        /// Output as JSON
        #[arg(long)]
        json: bool,
    },
}

fn parse_status(s: &str) -> Result<Status> {
    Status::parse(s).ok_or_else(|| anyhow::anyhow!("Invalid status: {}. Use: open, in_progress, closed", s))
}

fn parse_issue_type(s: &str) -> Result<IssueType> {
    IssueType::parse(s).ok_or_else(|| anyhow::anyhow!("Invalid type: {}. Use: bug, feature, task, epic", s))
}

fn main() -> Result<()> {
    let cli = Cli::parse();

    match cli.command {
        Commands::Init => init::run(),

        Commands::Create {
            title,
            description,
            priority,
            issue_type,
            assignee,
            labels,
            parent,
            blocked_by,
            json,
        } => {
            let labels_vec = labels
                .map(|l| l.split(',').map(|s| s.trim().to_string()).collect())
                .unwrap_or_default();

            create::run(create::CreateOptions {
                title,
                description,
                priority,
                issue_type: parse_issue_type(&issue_type)?,
                assignee,
                labels: labels_vec,
                parent,
                blocked_by,
                json,
            })
        }

        Commands::Show { id, json } => show::run(show::ShowOptions { id, json }),

        Commands::Search { query, json } => search::run(search::SearchOptions { query, json }),

        Commands::List {
            status,
            priority,
            issue_type,
            assignee,
            label,
            parent,
            roots,
            json,
        } => {
            let status = status.map(|s| parse_status(&s)).transpose()?;
            let issue_type = issue_type.map(|t| parse_issue_type(&t)).transpose()?;

            list::run(list::ListOptions {
                status,
                priority,
                issue_type,
                assignee,
                label,
                parent,
                roots,
                json,
            })
        }

        Commands::Update {
            id,
            title,
            description,
            status,
            priority,
            issue_type,
            assignee,
            clear_assignee,
            parent,
            clear_parent,
            json,
        } => {
            let status = status.map(|s| parse_status(&s)).transpose()?;
            let issue_type = issue_type.map(|t| parse_issue_type(&t)).transpose()?;

            update::run(update::UpdateOptions {
                id,
                title,
                description,
                status,
                priority,
                issue_type,
                assignee,
                clear_assignee,
                parent,
                clear_parent,
                json,
            })
        }

        Commands::Close { ids, json } => {
            if ids.is_empty() {
                anyhow::bail!("At least one issue ID is required");
            }
            close::run(close::CloseOptions { ids, json })
        }

        Commands::Reopen { id, json } => reopen::run(reopen::ReopenOptions { id, json }),

        Commands::Delete { ids, force, json } => {
            if ids.is_empty() {
                anyhow::bail!("At least one issue ID is required");
            }
            delete::run(delete::DeleteOptions { ids, force, json })
        }

        Commands::Ready {
            limit,
            priority,
            assignee,
            json,
        } => ready::run(ready::ReadyOptions {
            limit,
            priority,
            assignee,
            json,
        }),

        Commands::Blocked { json } => blocked::run(blocked::BlockedOptions { json }),

        Commands::Children { id, recursive, json } => {
            children::run(children::ChildrenOptions { id, recursive, json })
        }

        Commands::Dep { action } => match action {
            DepCommands::Add {
                id,
                blocked_by,
                related,
                json,
            } => {
                if blocked_by.is_none() && related.is_none() {
                    anyhow::bail!("At least one of --blocked-by or --related is required");
                }
                dep::run(dep::DepOptions {
                    action: dep::DepAction::Add {
                        id,
                        blocked_by,
                        related,
                    },
                    json,
                })
            }

            DepCommands::Rm {
                id,
                blocked_by,
                related,
                json,
            } => {
                if blocked_by.is_none() && related.is_none() {
                    anyhow::bail!("At least one of --blocked-by or --related is required");
                }
                dep::run(dep::DepOptions {
                    action: dep::DepAction::Remove {
                        id,
                        blocked_by,
                        related,
                    },
                    json,
                })
            }

            DepCommands::Tree { id, json } => dep::run(dep::DepOptions {
                action: dep::DepAction::Tree { id },
                json,
            }),
        },

        Commands::Label { action } => match action {
            LabelCommands::Add { id, labels, json } => label::run(label::LabelOptions {
                action: label::LabelAction::Add { id, labels },
                json,
            }),

            LabelCommands::Rm { id, labels, json } => label::run(label::LabelOptions {
                action: label::LabelAction::Remove { id, labels },
                json,
            }),
        },

        Commands::Stats { json } => stats::run(stats::StatsOptions { json }),

        Commands::Completions { shell } => {
            let script = match shell {
                CompletionShell::Bash => completions::generate_bash(),
                CompletionShell::Zsh => completions::generate_zsh(),
                CompletionShell::Fish => completions::generate_fish(),
            };
            print!("{}", script);
            Ok(())
        }

        Commands::Complete {
            kind,
            partial,
            format,
            only_status,
            exclude_status,
        } => {
            if kind != "ids" {
                return Ok(()); // Silently ignore unknown completion types
            }
            let fmt: complete::CompletionFormat = format.parse().unwrap_or_default();
            let filter = if let Some(only) = only_status {
                complete::StatusFilter::parse_only(&only)
            } else if let Some(exclude) = exclude_status {
                complete::StatusFilter::parse_exclude(&exclude)
            } else {
                complete::StatusFilter::default()
            };
            complete::run(complete::CompleteOptions {
                partial,
                format: fmt,
                filter,
            })
        }
    }
}
