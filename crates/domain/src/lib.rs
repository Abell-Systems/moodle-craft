//! Domain layer: the course model. No I/O.
#[cfg(test)]
mod tests {
    #[test]
    fn should_expose_crate_name_when_built() {
        assert_eq!(env!("CARGO_PKG_NAME"), "moodle-craft-domain");
    }
}
