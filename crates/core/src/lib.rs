//! Equiset çekirdeği: saf Rust, ağ ve dosya erişimi yok.

/// Çekirdek sürümü (Cargo paket sürümü).
pub const VERSION: &str = env!("CARGO_PKG_VERSION");

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn surum_cargo_ile_ayni() {
        assert_eq!(VERSION, "0.0.1");
    }
}
