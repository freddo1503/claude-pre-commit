//! Git repository operations

use anyhow::Result;
use std::path::PathBuf;

pub struct GitRepo {
    repo_root: PathBuf,
}

impl GitRepo {
    pub fn discover() -> Result<Self> {
        // TODO: Use git2 to find repo root
        let repo_root = std::env::current_dir()?;
        Ok(Self { repo_root })
    }

    pub fn get_repo_root(&self) -> &std::path::Path {
        &self.repo_root
    }

    pub fn get_staged_files(&self) -> Result<Vec<PathBuf>> {
        // TODO: Get files in staging area
        Ok(Vec::new())
    }
}
