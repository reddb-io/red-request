# Native Red Request preview

The native desktop app uses Rust, GPUI Kit, the RedDB design system, and embedded RedDB 1.52.0. It runs without a sidecar, webview, or Cloud account. It opens and edits a local workspace, sends HTTP and HTTPS requests, shows response headers and body, and stores named secrets encrypted with a key from the operating system's keychain.

## Run on Windows

Install Rust 1.100 or later, the MSVC C++ Build Tools and Windows SDK, CMake, and Protocol Buffers (`protoc`). Run from the repository root.

```powershell
cargo run --locked --bin red-request
cargo run --locked --bin red-request -- .
```

The optional directory selects a project. Its workspace is stored in `.red/request/native.rdb`. Without a directory, the app uses that location under the user's home directory.

The preview has its own RedDB file. In the existing version of Red Request, export the workspace as YAML. In the native app, choose **Import** and open the export folder. It imports compatible HTTP requests and their collections. Requests whose protocol, scripts, auth, or network behavior requires the existing client appear in the import results. Existing environment sets, encrypted secret values, and history remain in the original project. Add the variables and secrets you need under **Variables**.

## RedDB Cloud

Choose **Sign in**, complete authorization in your browser, and select a ready database in an organization where you are an owner or administrator. Both free and paid databases with a RedWire TLS endpoint are eligible. **Sync now** encrypts the workspace with your sync passphrase and writes it to the selected database. Use the same passphrase to restore or sync that workspace on another device. Sync is explicit in this preview. Access tokens and the sync passphrase are held for the app session. Reconnect to the same database and enter your passphrase on a later launch. Each sync uses the existing organization-authorized customer database credential endpoint, and Cloud sign-in expires according to Auth's session policy.

Concurrent nonoverlapping edits merge. If both devices changed or deleted the same item differently, the app reports a conflict and preserves both copies. The preview stores one workspace per selected database and accepts snapshots up to 1 MiB before encryption.

### Development and release environments

```powershell
cargo run --locked --features cloud-staging --bin red-request
cargo build --locked --release --bin red-request
```

The first command adds a **Sign in to staging** action for staff development. The second builds with production endpoints. Cargo rejects the staging feature when debug assertions are disabled. The manually dispatched GitHub **CI** workflow has a **Native Windows preview** option that builds a production-only executable artifact.

### Cloud registration

Register the following public native clients in the customer realm. The desktop app has no client secret.

| Environment | Issuer | API resource | Client ID |
| --- | --- | --- | --- |
| Production | `https://auth.reddb.io` | `https://api.reddb.io` | `red-request` |
| Staging | `https://auth.reddb.dev` | `https://api.reddb.dev` | `red-request-staging` |

Use native application type, authorization code flow, `token_endpoint_auth_method=none`, and S256 PKCE. Register the loopback redirect for `http://127.0.0.1/oauth/callback` with dynamic loopback port matching. The client requests `openid organization:read identity:read` and validates the returned ID token. The Cloud provider currently returns `invalid_client` for both proposed client IDs.

## Verification

```powershell
cargo fmt --package red-request-native --check
cargo test --locked --no-default-features --lib
cargo check --locked --features cloud-staging
```

The vendored GPUI design-system package matches the delivery published by Red UI at version `v2026.11.41`. Its receipt records the source revision and content hashes.
