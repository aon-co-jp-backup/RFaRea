//! Rust rendering policy, text components and a local SSR transport.
#[derive(Debug, PartialEq, Eq, Clone, Copy)]
pub enum Runtime {
    HyperTokio,
    Wasm,
}
#[derive(Debug, PartialEq, Eq, Clone, Copy)]
pub enum Task {
    Server,
    /// Generate a page that can be served as an immutable file.
    StaticWeb,
    /// Render request-dependent HTML on the server.
    DynamicWeb,
    Render,
    Offline,
}
pub fn choose(task: Task, explicit: Option<Runtime>) -> Runtime {
    explicit.unwrap_or(match task {
        Task::Server | Task::DynamicWeb => Runtime::HyperTokio,
        Task::StaticWeb | Task::Render | Task::Offline => Runtime::Wasm,
    })
}

pub const MARKUP: &[&str] = &["RHTML", "HTML5"];
pub const STYLES: &[&str] = &["RCSS", "CSS3"];
pub const SCRIPT: &[&str] = &["RTypeScript", "TypeScript", "RJavaScript", "JavaScript"];
pub const UI: &[&str] = &["RBootStrap", "Bootstrap"];

pub fn preferred<'a>(ordered: &'a [&'a str], available: &[&str]) -> Option<&'a str> {
    ordered
        .iter()
        .copied()
        .find(|name| available.contains(name))
}

pub trait Component {
    fn render(&self) -> String;
}
pub struct Text<'a>(pub &'a str);
impl Component for Text<'_> {
    fn render(&self) -> String {
        self.0
            .replace('&', "&amp;")
            .replace('<', "&lt;")
            .replace('>', "&gt;")
    }
}

/// Return a row-major cell index, or -1 for invalid input. No host imports.
#[no_mangle]
pub extern "C" fn grid_cell(offset: u32, index: u32, columns: u32) -> i32 {
    if columns == 0 || offset >= columns {
        return -1;
    }
    offset
        .checked_add(index)
        .and_then(|v| i32::try_from(v).ok())
        .unwrap_or(-1)
}

#[cfg(not(target_arch = "wasm32"))]
mod bindings;
#[cfg(all(feature = "server", not(target_arch = "wasm32")))]
pub mod cosmo;
pub mod operation;
#[cfg(all(feature = "server", not(target_arch = "wasm32")))]
pub mod server;

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn policy() {
        assert_eq!(choose(Task::Server, None), Runtime::HyperTokio);
        assert_eq!(choose(Task::DynamicWeb, None), Runtime::HyperTokio);
        assert_eq!(choose(Task::StaticWeb, None), Runtime::Wasm);
        assert_eq!(choose(Task::Offline, None), Runtime::Wasm);
        assert_eq!(
            choose(Task::Render, Some(Runtime::HyperTokio)),
            Runtime::HyperTokio
        );
        assert_eq!(
            preferred(SCRIPT, &["JavaScript", "TypeScript", "RTypeScript"]),
            Some("RTypeScript")
        );
        assert_eq!(preferred(STYLES, &[]), None);
        for list in [MARKUP, STYLES, SCRIPT, UI] {
            for name in list {
                assert_eq!(preferred(list, &[name]), Some(*name));
            }
        }
    }
    #[test]
    fn rendering() {
        assert_eq!(Text("<&>").render(), "&lt;&amp;&gt;");
        assert_eq!(grid_cell(6, 30, 7), 36);
        assert_eq!(grid_cell(7, 0, 7), -1);
        assert_eq!(grid_cell(1, u32::MAX, 7), -1);
    }
}

pub mod adaptive;
pub mod tauri_compat;

#[cfg(feature = "memory")]
pub mod memory;
