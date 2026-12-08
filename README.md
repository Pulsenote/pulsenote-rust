# pulsenote

Official Rust client for the [Pulsenote](https://pulsenote.eu) email API —
transactional email, templates and domains.

## Install

```toml
[dependencies]
pulsenote = "0.1"
tokio = { version = "1", features = ["full"] }
```

## Quick start

```rust
use pulsenote::{Pulsenote, SendEmailDto};

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    // Reads PULSENOTE_API_KEY (required) and PULSENOTE_BASE_URL (optional).
    let client = Pulsenote::from_env()?;

    let mut msg = SendEmailDto::new("greg@example.com".to_string());
    msg.from = Some("noreply@acme.com".to_string());
    msg.subject = Some("Welcome".to_string());
    msg.html = Some("<h1>Hi</h1>".to_string());

    let sent = client.send(msg).await?;
    println!("{} {:?}", sent.id, sent.status);
    Ok(())
}
```

`Pulsenote::new("pk_...")` builds a client directly from a key. Both constructors
default the API host to `https://api.pulsenote.eu`.

## Your first send probably will not be delivered

Pulsenote only sends from **your own** verified domain; there is no shared
sending address. **Until you verify a sending domain, a send is not delivered** —
it is accepted and fully rendered, but the API returns `status: SANDBOX` (with
`sandbox: Some(true)`) rather than failing:

```rust
let sent = client.send(msg).await?;
if sent.sandbox.unwrap_or(false) {
    // Rendered and stored for preview, not delivered.
    eprintln!("{}", sent.message.unwrap_or_default());
}
```

This lets you wire up the integration before pointing production DNS at an email
vendor. The `from` you pass is echoed back untouched, so **going live is just
verifying a domain — no code changes**. Verify one under Settings → Domains in the
dashboard, or through the `domains` API.

## Beyond `send`

`Pulsenote` wraps the send operation directly. Every other generated operation —
across the notifications, domains, templates, suppressions and destinations APIs —
is reachable with the underlying configuration:

```rust
let client = Pulsenote::from_env()?;
let domains = pulsenote::apis::domains_api::list_domains(client.configuration()).await?;
```

## How this crate is built

The data-plane client (`src/apis`, `src/models`) is generated from the Pulsenote
OpenAPI spec with [openapi-generator](https://openapi-generator.tech); only the
ergonomic wrapper in `src/client.rs` is hand-written. Regenerate it with
`scripts/generate.sh` when the spec changes.

## Scope

The client covers the **data plane** — the endpoints authenticated with your
`X-API-Key` (notifications, templates, domains, suppressions, destinations).
Account management (auth, team, billing) uses JWT auth and is deliberately out of
scope.

## Links

- Documentation: <https://pulsenote.eu/docs>
- Pricing: <https://pulsenote.eu/pricing>
- API reference on docs.rs: <https://docs.rs/pulsenote>

## License

[MIT](LICENSE) © GP IT-Tech
