/// Axum panics on conflicting routes. Report the failing group during startup.
pub(crate) fn build_routes<T>(group: &str, build: impl FnOnce() -> T) -> anyhow::Result<T> {
    std::panic::catch_unwind(std::panic::AssertUnwindSafe(build)).map_err(|panic| {
        let reason = panic
            .downcast_ref::<String>()
            .map(String::as_str)
            .or_else(|| panic.downcast_ref::<&str>().copied())
            .unwrap_or("unknown route conflict");
        anyhow::anyhow!("Failed to assemble {group} routes: {reason}")
    })
}

#[cfg(test)]
mod tests {
    use super::build_routes;
    use axum::{Router, routing::get};

    #[test]
    fn overlapping_routes_report_the_group() {
        let result = build_routes("profile", || {
            Router::<()>::new()
                .route("/profile", get(|| async {}))
                .route("/profile", get(|| async {}))
        });
        assert!(result.unwrap_err().to_string().contains("profile"));
    }
}
