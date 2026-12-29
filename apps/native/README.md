# Native Red Request preview

The native desktop app uses Rust, GPUI Kit, the RedDB design system at Tiny density, and embedded RedDB 1.61.11. It runs without a sidecar, webview, or Cloud account. It opens and edits a local workspace, sends HTTP and HTTPS requests, shows response headers and body, and stores named secrets encrypted with a key from the operating system's keychain.

## Run on Windows

Install Rust 1.100 or later, the MSVC C++ Build Tools and Windows SDK, CMake, and Protocol Buffers (`protoc`). Run from the repository root.

```powershell
cargo run --locked --bin red-request
cargo run --locked --bin red-request -- .
```

The optional directory selects a project. Its workspace is stored in `.red/request/native.rdb`. Without a directory, the app uses that location under the user's home directory.

The preview has its own RedDB file. In the existing version of Red Request, export the workspace as YAML. In the native app, choose **Import** and open the export folder. It imports compatible HTTP requests and their collections. Requests whose protocol, scripts, auth, or network behavior requires the existing client appear in the import results. Existing environment sets, encrypted secret values, and history remain in the original project. Add the variables and secrets you need under **Variables**.

## RedDB Cloud

Choose **Sign in** and then **Sign in with RedDB**. Complete authorization in your browser and choose an organization where you are an owner or administrator. Search by database name or region. Both free and paid databases are eligible once their RedWire TLS endpoint is ready.

If you need a database, choose **Create database** to open the selected organization's Cloud form. Return to Red Request and choose **Refresh** once the database is ready. Changing organizations clears the database selection. Choosing a database does not upload anything.

**Sync now** encrypts the workspace with your sync passphrase and writes it to the selected database. Use the same passphrase to restore or sync that workspace on another device. Sync is explicit in this preview. Access tokens and the sync passphrase are held for the app session. Reconnect to the same database and enter your passphrase on a later launch. Each sync uses the existing organization-authorized customer database credential endpoint, and Cloud sign-in expires according to Auth's session policy.

Concurrent nonoverlapping edits merge. If both devices changed or deleted the same item differently, the app reports a conflict and preserves both copies. The preview stores one workspace per selected database and accepts snapshots up to 1 MiB before encryption.

### Release builds

```powershell
cargo build --locked --release --bin red-request
```

The app signs in to RedDB Cloud only. The manually dispatched GitHub **CI** workflow has a **Native Windows preview** option that builds an executable artifact.

### Cloud registration

The desktop uses the following public native registration in the customer realm. The desktop app has no client secret.

| Issuer | API resource | Client ID |
| --- | --- | --- |
| `https://auth.reddb.io` | `https://api.reddb.io` | `red-request` |

The registration uses authorization code flow, `token_endpoint_auth_method=none`, and S256 PKCE. The redirect uses `http://127.0.0.1/oauth/callback` with dynamic loopback port matching. The client requests `openid organization:read identity:read` and validates the returned ID token.

## Verification

```powershell
cargo fmt --package red-request-native --check
cargo test --locked --no-default-features --lib --tests
cargo test --locked --features ui-tests --bin red-request
```

The GPUI picker test uses synthetic data and runs without Cloud credentials. It exercises sign-in and retry actions, keyboard search across 28 databases, changing organizations, refresh and sign-out.

The vendored GPUI design-system package is the `ds-sync` delivery of `reddb-io/design-system` at `v2026.12.166`, with the `gpui-fast` feature. Its receipt records the source revision and content hashes, and `.gitattributes` keeps the vendored bytes identical to the receipt. The app opens dark, at Tiny density, with calm motion, and draws its own title bar with the design system `Navbar` and `WindowControls`. Colours come from the active palette through `apps/native/src/tones.rs`.

To update it, change `version` in `design-system.manifest.json` and run `ds-sync` from a design-system checkout. Then check the app against the synced rules in `.claude/rules/reddb-design-system.md`:

```powershell
node <design-system>/scripts/producer/node_modules/tsx/dist/cli.mjs <design-system>/scripts/producer/src/cli.ts
node <design-system>/scripts/producer/node_modules/tsx/dist/cli.mjs <design-system>/scripts/producer/src/lint-cli.ts apps/native/src
```
