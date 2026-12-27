// SPDX-License-Identifier: AGPL-3.0-only
// Copyright © 2026 Rubin Simons

use std::path::PathBuf;

use anyhow::Context;

pub trait Storage {
  fn read(&self) -> anyhow::Result<Vec<u8>>;
  fn write(&self, b: &[u8]) -> anyhow::Result<()>;
}

pub struct FileStorage {
  path: PathBuf,
}

impl FileStorage {
  pub fn new<P: Into<PathBuf>>(path: P) -> Self {
    Self { path: path.into() }
  }
}

impl Storage for FileStorage {
  fn read(&self) -> anyhow::Result<Vec<u8>> {
    std::fs::read(&self.path)
      .with_context(|| format!("failed to read {}", self.path.display()))
  }
  fn write(&self, b: &[u8]) -> anyhow::Result<()> {
    std::fs::write(&self.path, b)
      .with_context(|| format!("failed to write {}", self.path.display()))
  }
}

#[cfg(test)]
mod tests {
  use super::*;

  #[test]
  fn non_existing_path() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("some_file");
    let fs = FileStorage::new(path);
    let err = fs.read().unwrap_err();
    let msg = err.to_string();
    assert!(msg.contains(&fs.path.display().to_string()));
  }

  #[test]
  fn round_trip() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("some_file");
    let fs = FileStorage::new(path);
    let expected = "foo".as_bytes();
    fs.write(expected).unwrap();
    let actual = fs.read().unwrap();
    assert_eq!(actual, expected);
  }
}
