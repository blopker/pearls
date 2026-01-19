use crate::output::format_issue_line;
use crate::store;
use anyhow::Result;

pub struct CloseOptions {
    pub ids: Vec<String>,
    pub json: bool,
}

/// Close one or more issues
pub fn run(options: CloseOptions) -> Result<()> {
    let path = store::issues_path()?;
    let mut closed = Vec::new();
    let mut errors = Vec::new();

    for id in &options.ids {
        match store::load_one(&path, id)? {
            Some(mut issue) => {
                if issue.status == crate::issue::Status::Closed {
                    errors.push(format!("Issue '{}' is already closed", id));
                } else {
                    issue.close();
                    store::update_issue(&path, &issue)?;
                    closed.push(issue);
                }
            }
            None => {
                errors.push(format!("Issue '{}' not found", id));
            }
        }
    }

    if options.json {
        let json = serde_json::json!({
            "closed": closed.iter().map(|i| &i.id).collect::<Vec<_>>(),
            "errors": errors,
        });
        println!("{}", serde_json::to_string_pretty(&json)?);
    } else {
        for issue in &closed {
            println!("Closed: {}", format_issue_line(issue));
        }
        for error in &errors {
            eprintln!("Error: {}", error);
        }
    }

    if !errors.is_empty() && closed.is_empty() {
        anyhow::bail!("No issues were closed");
    }

    Ok(())
}
