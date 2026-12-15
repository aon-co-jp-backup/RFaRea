#[cfg(not(target_arch = "wasm32"))]
fn main() -> Result<(), String> {
    let mut gateway = rfarea::cosmo::Gateway::default();
    gateway.register("calendar", "type Query { currentYear: Int! }")?;
    gateway.trust_query("calendar.year", "calendar", "currentYear")?;
    gateway.dispatch("calendar.year", |service, document| {
        println!("{service} -> {document}")
    })?;
    Ok(())
}
#[cfg(target_arch = "wasm32")]
fn main() {}
