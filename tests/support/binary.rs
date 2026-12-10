//! A workspace binary as a test starts it: built once per test binary by the cargo running the tests, and
//! found at the path that cargo itself names.
//!
//! Cargo names a binary's path to the tests of its own package only, and every test stands in the root
//! package, so a test builds the binary it starts.
//!
//! Where cargo puts what it builds is cargo's own, and the layout differs with the settings it reads: a build
//! directory set apart from the target directory holds a test binary under the profile's directory, the
//! package's and a hash of its unit, where a plain build holds it beside the profile's `deps`. So nothing here
//! reads the target directory or the profile off the test binary's own path: the build is left to the
//! environment this test binary was built in, which the nested cargo inherits whole, and the path of what it
//! built is read from the `compiler-artifact` message of its own JSON.
//!
//! The build takes the compiler of the toolchain that built the test binary, the `rustc` beside the cargo
//! that built it. Reached through rustup's proxy instead, `rustc` may honour a toolchain file a dependency
//! ships, so a build into an empty target directory would compile that dependency with another compiler than
//! the crates already there and fail.

#![allow(dead_code)]

use std::collections::HashMap;
use std::path::{Path, PathBuf};
use std::process::Command;
use std::sync::Mutex;

static BUILT: Mutex<Option<HashMap<String, PathBuf>>> = Mutex::new(None);

/// The compiler beside the cargo that built this test binary, where one stands there.
fn toolchain_rustc() -> Option<PathBuf> {
  let rustc = Path::new(env!("CARGO")).with_file_name("rustc");

  rustc.is_file().then_some(rustc)
}

/// The executable `binary` of a cargo build's JSON, read off the `compiler-artifact` message naming it.
fn executable(messages: &str, binary: &str) -> Option<PathBuf> {
  messages.lines().find_map(|line| {
    let message: serde_json::Value = serde_json::from_str(line).ok()?;

    if message.get("reason")?.as_str()? != "compiler-artifact"
      || message.get("target")?.get("name")?.as_str()? != binary
    {
      return None;
    }

    // A target built as a library carries no executable, so the binary's own message is the one read.
    Some(PathBuf::from(message.get("executable")?.as_str()?))
  })
}

/// The path of `binary` of the workspace package `package`, built now where this test binary has not
/// built it yet.
pub fn built(package: &str, binary: &str) -> PathBuf {
  let mut built = BUILT.lock().unwrap_or_else(|poisoned| poisoned.into_inner());
  let built = built.get_or_insert_with(HashMap::new);

  if let Some(path) = built.get(binary) {
    return path.clone();
  }

  let mut cargo = Command::new(env!("CARGO"));

  // A compiler the caller names stands; otherwise the toolchain's own.
  if std::env::var_os("RUSTC").is_none()
    && let Some(rustc) = toolchain_rustc()
  {
    cargo.env("RUSTC", rustc);
  }

  let done = cargo
    .args(["build", "--quiet", "--message-format", "json-render-diagnostics"])
    .args(["--package", package, "--bin", binary])
    .arg("--manifest-path")
    .arg(concat!(env!("CARGO_MANIFEST_DIR"), "/Cargo.toml"))
    .output()
    .expect("cargo starts");

  // The diagnostics cargo rendered stand in the failure, since its output is read here and not the test's own.
  assert!(
    done.status.success(),
    "{binary} of {package} did not build: {}",
    String::from_utf8_lossy(&done.stderr)
  );

  let messages = String::from_utf8(done.stdout).expect("cargo's messages are text");
  let path = executable(&messages, binary)
    .unwrap_or_else(|| panic!("cargo names where it built {binary} of {package}"));

  built.insert(binary.to_owned(), path.clone());
  path
}
