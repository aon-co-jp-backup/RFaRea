#![cfg(all(feature = "server", not(target_arch = "wasm32")))]
use rfarea::cosmo::{registry::Stage, Gateway};

#[test]
fn routes_only_trusted_operations() {
    let mut gateway = Gateway::default();
    gateway
        .register("calendar", "type Query { year: Int! }")
        .unwrap();
    gateway
        .register("profile", "type Query { name: String }")
        .unwrap();
    assert_eq!(gateway.graph().types["Query"].len(), 2);
    assert!(gateway.trust_query("year", "profile", "year").is_err());
    assert!(gateway
        .trust_query("year", "calendar", "year } mutation { x")
        .is_err());
    gateway.trust_query("year", "calendar", "year").unwrap();
    assert!(gateway.trust_query("year", "profile", "name").is_err());
    assert_eq!(
        gateway
            .dispatch("year", |service, query| format!("{service}:{query}"))
            .unwrap(),
        "calendar:query { year }"
    );
    assert!(gateway
        .dispatch("query { name }", |_, _| panic!("must not execute"))
        .is_err());
}

#[test]
fn retains_history_and_routes_after_rejection() {
    let mut gateway = Gateway::default();
    let sdl = "type Query { year: Int! }";
    gateway.register("calendar", sdl).unwrap();
    gateway.register("mirror", sdl).unwrap();
    gateway.trust_query("year", "calendar", "year").unwrap();
    assert!(gateway
        .register("calendar", "type Query { month: Int }")
        .is_err());
    assert_eq!(
        gateway
            .registry()
            .latest("calendar", Stage::Local)
            .unwrap()
            .sdl,
        sdl
    );
    assert_eq!(gateway.registry().history("calendar").len(), 1);
    gateway
        .dispatch("year", |service, _| assert_eq!(service, "calendar"))
        .unwrap();
    gateway
        .register("calendar", "type Query { year: Int!\n month: Int }")
        .unwrap();
    assert_eq!(gateway.registry().history("calendar").len(), 2);
    assert!(gateway.graph().types["Query"].contains("month"));
}
