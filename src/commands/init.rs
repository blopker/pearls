use crate::store;
use anyhow::Result;
use std::env;

/// Initialize a new pearls repository in the current directory
pub fn run() -> Result<()> {
    let current_dir = env::current_dir()?;
    let pearls_dir = store::init_repository(&current_dir)?;

    println!("Initialized pearls repository in {}", pearls_dir.display());
    println!("Issues will be stored in {}/issues.jsonl", pearls_dir.display());

    Ok(())
}
