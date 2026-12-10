//! Whether PowerShell stands on this host to run a script in.
//!
//! The tests of the shells a command is handed to and of the Windows live scripts run `pwsh` itself. A host
//! that does not carry it, such as a Linux one, has nothing to run a PowerShell script in, so those tests are
//! passed over there rather than failed: a shell the host does not carry is no fault of this repository's.

#![allow(dead_code)]

use std::process::{Command, Stdio};
use std::sync::OnceLock;

/// Whether `pwsh` stands on this host. A start that fails for anything but a missing program is no answer that
/// PowerShell is absent: the test runs and says what went wrong itself.
pub fn stands() -> bool {
  static STANDS: OnceLock<bool> = OnceLock::new();

  *STANDS.get_or_init(|| {
    Command::new("pwsh")
      .args(["-NoProfile", "-NonInteractive", "-Command", "exit 0"])
      .stdin(Stdio::null())
      .stdout(Stdio::null())
      .stderr(Stdio::null())
      .status()
      .map_or_else(|why| why.kind() != std::io::ErrorKind::NotFound, |_| true)
  })
}

/// Whether a PowerShell test is passed over here, said as it is passed over so a run shows why it ran nothing.
pub fn missing() -> bool {
  if stands() {
    return false;
  }

  eprintln!("no pwsh stands on this host: the PowerShell script is not tested here");
  true
}
