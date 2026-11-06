// Foundation stub (US-0001/US-0005). The real host (length-prefixed JSON on stdin/stdout,
// schema validation, named-pipe client) is built after Spike 0.
fn version() -> &'static str {
    env!("CARGO_PKG_VERSION")
}

fn main() {
    eprintln!("awm-native-host {} (stub)", version());
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn reports_a_version() {
        assert!(!version().is_empty());
    }
}
