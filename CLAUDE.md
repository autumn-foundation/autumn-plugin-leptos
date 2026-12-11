# CLAUDE.md - autumn-plugin-leptos

Leptos (wasm) islands for Autumn 0.11 apps, served through the
`plugin_assets` API. Read `docs/plan.md` and `docs/adr/` first.

## Layout

| Path | Content |
| --- | --- |
| `assets/leptos-islands.js` | The loader. The only file in `LEPTOS_ASSETS`. |
| `src/plugin.rs` | `LeptosPlugin` and the wasm-bindgen pair check. |
| `src/island.rs` | `Island`, `MountWhen`, `PropsError`, `AttrError`, `props_json`, `fallback_view` (`ssr`). |
| `src/update.rs` | `PropsUpdate`: ASCII-safe `HX-Trigger` header. |
| `src/tags.rs` | `leptos_script()`, `leptos_bundle()`. |
| `src/csp.rs` | `wasm_csp()`, `add_wasm_unsafe_eval()`, `WasmCspLoader`. |
| `client/` | `autumn-plugin-leptos-client`: `register` and the wasm ABI. |
| `tests/browser.rs` | Loader tests in Chromium: fake ABI bundles and the real bundle. |
| `tests/e2e.rs` | The demo in Chromium with real htmx. |
| `tests/fixtures/` | Fake glue modules and the test probe. |
| `examples/leptos_demo.rs` | Demo app (`ssr` feature). |
| `examples/islands-app/` | Demo wasm crate (own workspace). `xtask/src/repo/bundle.rs` builds it. |
| `examples/islands/` | Committed demo bundle and `SOURCE.sha256`. |

## Commands

CI runs each gate through `cargo xtask <task>` (`xtask/src/repo.rs`). `cargo xtask list` shows the commands. `cargo xtask ci` runs all CI tasks in order. A new CI step is a task plus one `run: cargo xtask <task>` line. Do not put logic in the YAML.

- Lint: `cargo fmt --all && cargo xtask clippy`
- Tests: `cargo xtask test`
- Browser tests: `cargo xtask browser`
- Coverage: `cargo xtask coverage` (keep ≥ 85%)
- Rebuild the demo bundle: `cargo xtask bundle-setup && cargo xtask bundle` (commit the output)
- Check the bundle: `cargo xtask bundle-check`

## Rules

- README Rust snippets are doctests. Make them compile; use `no_run`, not `ignore`.
  `tests/doc_snippets.rs` checks the TOML snippets and the version pins in the docs.
- A change to `client/src/lib.rs`, `examples/islands-app/` or the root
  `Cargo.toml` needs a bundle rebuild. CI checks `SOURCE.sha256`.
- CI lints with stable Rust. Run `cargo +stable clippy` before a push.
- The loader must not use `eval`, `new Function`, `innerHTML`,
  `outerHTML`, `insertAdjacentHTML` or `document.write`. It has one
  `import()`: the glue URL. `tests/loader_source.rs` checks this.
- The loader makes no call into a crashed bundle, and keeps its handles
  alive (the glue frees a lost handle with a call into wasm).
- The panic signal is the private callback of `autumn_leptos_start`,
  never a DOM event.
- The loader imports only same-origin `modulepreload` bundle links with
  SRI hashes, outside `[data-leptos-ignore]` and islands.
- The loader never throws out of a scan. One bad island or bundle must
  not stop the others.
- DOM calls in the loader use prototype methods and getters, so an
  element cannot clobber them.
- Props are always a JSON object. `Island` and `PropsUpdate` share
  `props_json`. The client checks it too.
- A change to the ABI, the attribute names or the events is a breaking
  change. Change `ABI_VERSION`, `const ABI` and the README together.
- A new loader branch needs a browser test that fails without it.
- Native client code must not call `web_sys` outside `wasm32`.
- Write docs and comments in ASD-STE100: short sentences, active voice.
- Never bump the crate version unless the user asks for a release.
