use std::process::Command;

fn api() -> Command {
    let mut command = Command::new(env!("CARGO_BIN_EXE_qbitcoin-api"));
    command.env_remove("BIND_ADDR");
    command.env_remove("DATABASE_URL");
    command.env_remove("REDIS_URL");
    command
}

#[test]
fn missing_configuration_fails_before_starting_listener() {
    let output = api().output().unwrap();
    assert!(!output.status.success());
    assert!(output.stdout.is_empty());
    assert!(
        String::from_utf8(output.stderr)
            .unwrap()
            .contains("must both be configured")
    );
}

#[test]
fn invalid_listener_address_is_rejected_without_echoing_input() {
    let output = api()
        .env("BIND_ADDR", "invalid-bind-sentinel")
        .output()
        .unwrap();
    assert!(!output.status.success());
    let stderr = String::from_utf8(output.stderr).unwrap();
    assert!(stderr.contains("BIND_ADDR must be"));
    assert!(!stderr.contains("invalid-bind-sentinel"));
}

#[test]
fn malformed_dependency_urls_fail_without_leaking_credentials() {
    let output = api()
        .env("DATABASE_URL", "invalid-database-password-sentinel")
        .env("REDIS_URL", "invalid-redis-password-sentinel")
        .output()
        .unwrap();
    assert!(!output.status.success());
    assert!(output.stdout.is_empty());
    let stderr = String::from_utf8(output.stderr).unwrap();
    assert!(stderr.contains("PostgreSQL connection failed"));
    assert!(!stderr.contains("password-sentinel"));
}
