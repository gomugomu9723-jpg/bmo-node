//! The entry's manifest against its schema and the deployment's registration (docs/tools.md): the capability a
//! supervisor is shown the entry whole by, the bundle form a job is shown it in, and the registration that allows
//! both.

use std::path::{Path, PathBuf};

use serde_json::Value;

// The repository's root, where the manifest, the schema and the testbed's declaration stand.
fn root() -> PathBuf {
  PathBuf::from(env!("CARGO_MANIFEST_DIR"))
}

fn read(at: &Path) -> String {
  std::fs::read_to_string(at).unwrap_or_else(|why| panic!("{} reads: {why}", at.display()))
}

// The one entry of the manifest.
fn entry() -> toml::Value {
  let manifest: toml::Value =
    toml::from_str(&read(&root().join("tools/node-exec/tool.toml"))).expect("the manifest");
  let entries = manifest["entry"].as_array().expect("its entries").clone();

  assert_eq!(entries.len(), 1, "the tool declares one entry: {entries:?}");

  entries[0].clone()
}

// A supervisor is shown the entry whole by the chat line's capability, and a job in the node bundle's form, which
// shows every argument of the call, so neither form takes an argument from its caller.
#[test]
fn the_entry_is_shown_whole_by_room_tools_and_in_the_node_bundle_s_form_with_every_argument() {
  let entry = entry();
  let capabilities: Vec<&str> = entry["capabilities"]
    .as_array()
    .expect("its capabilities")
    .iter()
    .map(|one| one.as_str().unwrap())
    .collect();

  assert_eq!(capabilities, ["room.tools"]);

  let shown: Vec<&str> = entry["bundle"]["node.run"]["shown"]
    .as_array()
    .expect("the node bundle's form")
    .iter()
    .map(|one| one.as_str().unwrap())
    .collect();
  let schema: Value =
    serde_json::from_str(&read(&root().join("tools/node-exec/input.json"))).expect("the schema");
  let arguments: Vec<&str> = schema["properties"]
    .as_object()
    .expect("its arguments")
    .keys()
    .map(String::as_str)
    .collect();
  let mut named = shown.clone();

  named.sort_unstable();

  assert_eq!(named, arguments, "the form shows every argument the call takes");
  assert!(
    entry["bundle"]["node.run"].get("required").is_none(),
    "what the schema requires is required in the form too"
  );
}

// The registration allows every capability the manifest asks for, the bundle's among them, since the registry
// refuses a put asking for one no --allow names (bmo-pocket's docs/registry.md).
#[test]
fn the_registration_allows_the_entry_s_capability_and_the_bundle_s() {
  let testbed: toml::Value = toml::from_str(&read(&root().join("testbed.toml"))).expect("the declaration");
  let steps = testbed["deploy"]["step"].as_array().expect("the deploy steps").clone();
  let step = steps
    .iter()
    .find(|step| step["id"].as_str() == Some("register-tools"))
    .expect("the step registering the tools");
  let command = step["command"].as_str().expect("its command");
  let line = command
    .lines()
    .find(|line| line.contains("tools/node-exec/.placed"))
    .expect("the line putting this tool");

  for capability in ["room.tools", "node.run"] {
    assert!(line.contains(&format!("--allow {capability}")), "{capability}: {line}");
  }
}
