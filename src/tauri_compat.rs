//! Tauri v2-shaped command registry without depending on the Tauri runtime.
use std::{collections::HashMap, fmt};

pub const MAX_ARGUMENT_BYTES: usize = 1 << 20;

type Handler = Box<dyn Fn(&str) -> Result<String, String> + Send + Sync>;

#[derive(Debug, PartialEq, Eq)]
pub enum TauriCompatError {
    InvalidCommandName,
    DuplicateCommand,
    CommandNotAllowed,
    ArgumentsTooLarge,
    CommandFailed(String),
}

impl fmt::Display for TauriCompatError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::InvalidCommandName => f.write_str("invalid command name"),
            Self::DuplicateCommand => f.write_str("duplicate command"),
            Self::CommandNotAllowed => f.write_str("command is not registered"),
            Self::ArgumentsTooLarge => f.write_str("command arguments exceed the size limit"),
            Self::CommandFailed(message) => write!(f, "command failed: {message}"),
        }
    }
}

impl std::error::Error for TauriCompatError {}

/// Owns an explicit allowlist of Rust-side commands with Tauri v2-style names.
/// Handlers receive JSON text so applications can parse it with their selected RJSON API.
#[derive(Default)]
pub struct TauriV2Commands {
    handlers: HashMap<String, Handler>,
}

impl TauriV2Commands {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn register(
        &mut self,
        name: &str,
        handler: impl Fn(&str) -> Result<String, String> + Send + Sync + 'static,
    ) -> Result<(), TauriCompatError> {
        if !valid_name(name) {
            return Err(TauriCompatError::InvalidCommandName);
        }
        if self.handlers.contains_key(name) {
            return Err(TauriCompatError::DuplicateCommand);
        }
        self.handlers.insert(name.to_owned(), Box::new(handler));
        Ok(())
    }

    /// Returns the sorted command names for constructing the client-side allowlist.
    pub fn allowlist(&self) -> Vec<&str> {
        let mut names: Vec<_> = self.handlers.keys().map(String::as_str).collect();
        names.sort_unstable();
        names
    }

    /// Tauri v2-compatible call shape. The transport is supplied by the host application.
    pub fn invoke(&self, name: &str, arguments_json: &str) -> Result<String, TauriCompatError> {
        if arguments_json.len() > MAX_ARGUMENT_BYTES {
            return Err(TauriCompatError::ArgumentsTooLarge);
        }
        let handler = self
            .handlers
            .get(name)
            .ok_or(TauriCompatError::CommandNotAllowed)?;
        handler(arguments_json).map_err(TauriCompatError::CommandFailed)
    }
}

fn valid_name(name: &str) -> bool {
    let bytes = name.as_bytes();
    (1..=128).contains(&bytes.len())
        && bytes[0].is_ascii_alphabetic()
        && bytes
            .iter()
            .all(|b| b.is_ascii_alphanumeric() || *b == b'_')
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn invokes_only_registered_commands_and_returns_stable_allowlist() {
        let mut commands = TauriV2Commands::new();
        commands
            .register("save_draft", |args| Ok(format!("saved:{args}")))
            .unwrap();
        commands
            .register("read_draft", |args| Ok(format!("read:{args}")))
            .unwrap();
        assert_eq!(commands.allowlist(), ["read_draft", "save_draft"]);
        assert_eq!(
            commands.invoke("save_draft", r#"{"id":"draft-42"}"#),
            Ok(r#"saved:{"id":"draft-42"}"#.into())
        );
        assert_eq!(
            commands.invoke("delete_all", "{}"),
            Err(TauriCompatError::CommandNotAllowed)
        );
    }

    #[test]
    fn rejects_ambiguous_names_duplicate_registration_and_oversized_arguments() {
        let mut commands = TauriV2Commands::new();
        assert_eq!(
            commands.register("../delete", |_| Ok(String::new())),
            Err(TauriCompatError::InvalidCommandName)
        );
        commands.register("read", |_| Ok(String::new())).unwrap();
        assert_eq!(
            commands.register("read", |_| Ok(String::new())),
            Err(TauriCompatError::DuplicateCommand)
        );
        assert_eq!(
            commands.invoke("read", &"x".repeat(MAX_ARGUMENT_BYTES + 1)),
            Err(TauriCompatError::ArgumentsTooLarge)
        );
    }
}
