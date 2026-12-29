# Furlpay Rust SDK

![Rust](https://img.shields.io/badge/Rust-000000?style=flat-square&logo=rust&logoColor=white)
![Zero dependencies](https://img.shields.io/badge/Zero%20dependencies-4C1?style=flat-square)

Official Furlpay server-side SDK for Rust — stablecoin payments, wallets, and webhook signature verification.

**Zero dependencies by default.** HMAC-SHA256 is implemented in pure Rust, so webhook verification needs no OpenSSL. Enable the optional `reqwest` feature for a batteries-included HTTP client, or bring your own transport.

## Install

```sh
cargo add furlpay
```

## Verify webhooks

Signatures use the same `t=<unix>,v1=<hmac-sha256-hex>` scheme as the Node, Python, and Go SDKs, with a 5-minute replay tolerance.

```rust
use furlpay::{construct_event, WebhookError};

fn handle(body: &str, signature_header: Option<&str>, secret: &str) -> Result<(), WebhookError> {
    let event = construct_event(body, signature_header, secret)?;
    // signature is valid — safe to act on `event`
    Ok(())
}
```

Sign payloads (useful for testing your own endpoint):

```rust
let header = furlpay::sign_payload(r#"{"type":"payment.settled"}"#, "whsec_...", None);
```

## HTTP client (optional)

```sh
cargo add furlpay --features reqwest
```

```rust
let client = furlpay::Client::new("sk_...");
let wallet = client.wallets_retrieve()?;
let quote = client.swaps_quote(serde_json::json!({"from": "USDC", "to": "USDT", "amount": "10"}))?;
```

Methods: `wallets_retrieve`, `wallets_transfer`, `investing_create_order`, `swaps_quote`. They take and return `serde_json::Value`, mirroring the Go SDK surface. Use `Client::with_base_url` to point at another environment.

## Other SDKs

| Language | Package |
| --- | --- |
| Node.js / TypeScript | [`@furlpay/furlpay-node`](https://www.npmjs.com/package/@furlpay/furlpay-node) |
| Python | `furlpay` (PyPI) |
| Go | [`github.com/furlpay/furlpay-go`](https://github.com/furlpay/furlpay-go) |

## API reference

The full OpenAPI 3.1 specification lives at [furlpay/furlpay-openapi](https://github.com/furlpay/furlpay-openapi).

## Security

Report vulnerabilities to hello@furlpay.com — do not open public issues.

## License

MIT
