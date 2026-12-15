//! Native open-cosmo integration. Supply trusted SDL at startup, never request bodies.
pub use open_runo_federation as federation;
pub use open_runo_schema_registry as registry;

use federation::{
    compose, detect_breaking_changes, parse_service_sdl, ComposedSchema, ServiceSchema,
};
use registry::{SchemaRegistry, Stage};
use std::collections::BTreeMap;

struct Route {
    service: String,
    document: String,
}

/// In-process routing for registered, argument-free scalar Query fields.
/// The caller authenticates users and enforces authorization before dispatch.
#[derive(Default)]
pub struct Gateway {
    schemas: BTreeMap<String, ServiceSchema>,
    registry: SchemaRegistry,
    graph: ComposedSchema,
    routes: BTreeMap<String, Route>,
}

impl Gateway {
    pub fn registry(&self) -> &SchemaRegistry {
        &self.registry
    }
    pub fn graph(&self) -> &ComposedSchema {
        &self.graph
    }

    /// Stage changes before publication. Checks names, not types or nullability.
    pub fn register(&mut self, service: &str, sdl: &str) -> Result<(), String> {
        if service.trim().is_empty() {
            return Err("empty service".into());
        }
        let schema = parse_service_sdl(service, sdl).map_err(|e| e.to_string())?;
        if schema.types.is_empty() {
            return Err("missing object types".into());
        }
        let mut candidate = self.schemas.clone();
        if let Some(old) = candidate.insert(service.to_owned(), schema.clone()) {
            let before = compose(&[old]).map_err(|e| e.to_string())?;
            let after = compose(&[schema]).map_err(|e| e.to_string())?;
            let removed = detect_breaking_changes(&before, &after);
            if !removed.is_empty() {
                return Err(removed.join(", "));
            }
        }
        let graph =
            compose(&candidate.values().cloned().collect::<Vec<_>>()).map_err(|e| e.to_string())?;
        self.registry.register(service, sdl, Stage::Local);
        self.schemas = candidate;
        self.graph = graph;
        Ok(())
    }

    pub fn trust_query(
        &mut self,
        id: &str,
        service: &str,
        field: &str,
    ) -> Result<(), &'static str> {
        if id.trim().is_empty() || self.routes.contains_key(id) {
            return Err("invalid or duplicate operation");
        }
        let fields = self
            .schemas
            .get(service)
            .and_then(|s| s.types.get("Query"))
            .ok_or("unknown query service")?;
        if !fields.contains(field)
            || field.starts_with("__")
            || !field
                .bytes()
                .enumerate()
                .all(|(i, b)| b.is_ascii_alphabetic() || b == b'_' || (i > 0 && b.is_ascii_digit()))
        {
            return Err("unknown query field");
        }
        self.routes.insert(
            id.to_owned(),
            Route {
                service: service.into(),
                document: format!("query {{ {field} }}"),
            },
        );
        Ok(())
    }

    /// A caller can supply only a registered ID. The dispatch target and query
    /// document are selected from the server's immutable route for that ID.
    pub fn dispatch<T>(
        &self,
        id: &str,
        send: impl FnOnce(&str, &str) -> T,
    ) -> Result<T, &'static str> {
        let route = self.routes.get(id).ok_or("unknown operation")?;
        Ok(send(&route.service, &route.document))
    }
}
