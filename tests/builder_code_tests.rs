use polycopier::clients::{
    build_clob_config, build_clob_config_with_builder_code, parse_optional_builder_code,
};
use polymarket_client_sdk::clob::Client as ClobClient;
use polymarket_client_sdk::types::B256;
use std::str::FromStr;
use std::sync::Mutex;

static ENV_LOCK: Mutex<()> = Mutex::new(());

struct EnvGuard {
    prev_primary: Option<String>,
    prev_fallback: Option<String>,
}

impl EnvGuard {
    fn clean() -> Self {
        let prev_primary = std::env::var("POLYMARKET_BUILDER_CODE").ok();
        let prev_fallback = std::env::var("POLY_BUILDER_CODE").ok();
        std::env::remove_var("POLYMARKET_BUILDER_CODE");
        std::env::remove_var("POLY_BUILDER_CODE");
        Self {
            prev_primary,
            prev_fallback,
        }
    }
}

impl Drop for EnvGuard {
    fn drop(&mut self) {
        if let Some(v) = &self.prev_primary {
            std::env::set_var("POLYMARKET_BUILDER_CODE", v);
        } else {
            std::env::remove_var("POLYMARKET_BUILDER_CODE");
        }
        if let Some(v) = &self.prev_fallback {
            std::env::set_var("POLY_BUILDER_CODE", v);
        } else {
            std::env::remove_var("POLY_BUILDER_CODE");
        }
    }
}

#[test]
fn parse_unset_or_whitespace_is_none() {
    assert_eq!(parse_optional_builder_code(None), None);
    assert_eq!(parse_optional_builder_code(Some("")), None);
    assert_eq!(parse_optional_builder_code(Some("   \t ")), None);
}

#[test]
fn parse_valid_32_byte_hex_variants() {
    let body = "AbCd1234".repeat(8);
    let expected = B256::from_str(&format!("0x{body}")).unwrap();

    assert_eq!(
        parse_optional_builder_code(Some(&format!("0x{body}"))),
        Some(expected)
    );
    assert_eq!(
        parse_optional_builder_code(Some(&format!("  0X{body}  "))),
        Some(expected)
    );
    assert_eq!(parse_optional_builder_code(Some(&body)), Some(expected));
    assert_eq!(
        parse_optional_builder_code(Some(&format!("\"0x{body}\""))),
        Some(expected)
    );
}

#[test]
fn parse_invalid_or_zero_builder_code_is_none() {
    assert_eq!(
        parse_optional_builder_code(Some(&format!("0x{}", "0".repeat(64)))),
        None
    );
    assert_eq!(parse_optional_builder_code(Some(&"0".repeat(64))), None);
    assert_eq!(parse_optional_builder_code(Some("0x1234")), None);
    assert_eq!(parse_optional_builder_code(Some("not-hex")), None);
}

#[test]
fn env_precedence_and_real_sdk_clob_client_instantiation() {
    let _lock = ENV_LOCK.lock().unwrap();
    let _guard = EnvGuard::clean();

    let cfg_unset = build_clob_config();
    assert!(format!("{cfg_unset:?}").contains("builder_code: None"));
    assert!(ClobClient::new("https://clob.polymarket.com", cfg_unset).is_ok());

    let fallback_hex = format!("0x{}", "11".repeat(32));
    std::env::set_var("POLY_BUILDER_CODE", &fallback_hex);
    let cfg_fallback = build_clob_config();
    assert!(format!("{cfg_fallback:?}").contains(&fallback_hex));
    assert!(ClobClient::new("https://clob.polymarket.com", cfg_fallback).is_ok());

    let primary_hex = format!("0x{}", "ab".repeat(32));
    std::env::set_var("POLYMARKET_BUILDER_CODE", &primary_hex);
    let cfg_primary = build_clob_config();
    assert!(format!("{cfg_primary:?}").contains(&primary_hex));
    assert!(ClobClient::new("https://clob.polymarket.com", cfg_primary).is_ok());

    let explicit_hex = format!("0x{}", "cd".repeat(32));
    let cfg_explicit = build_clob_config_with_builder_code(Some(&explicit_hex));
    assert!(format!("{cfg_explicit:?}").contains(&explicit_hex));
    assert!(ClobClient::new("https://clob.polymarket.com", cfg_explicit).is_ok());
}
