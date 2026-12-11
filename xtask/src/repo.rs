//! The tasks of this repository. Each CI step runs one of them.

use crate::{SELF_CHECK, Step, Task};

mod bundle;

/// The tasks, in the order of `cargo xtask list`.
pub const TASKS: &[Task] = &[
    Task {
        name: "fmt",
        about: "Check the format of each crate.",
        steps: &[Step::Cargo(&["fmt", "--all", "--", "--check"])],
    },
    Task {
        name: "clippy",
        about: "Lint the workspace with all features, the client for wasm, then the workspace with default features, warnings denied.",
        steps: &[
            Step::Cargo(&[
                "clippy",
                "--locked",
                "--workspace",
                "--all-targets",
                "--all-features",
                "--",
                "-D",
                "warnings",
            ]),
            Step::Cargo(&[
                "clippy",
                "--locked",
                "-p",
                "autumn-plugin-leptos-client",
                "--target",
                "wasm32-unknown-unknown",
                "--",
                "-D",
                "warnings",
            ]),
            Step::Cargo(&[
                "clippy",
                "--locked",
                "--workspace",
                "--all-targets",
                "--",
                "-D",
                "warnings",
            ]),
        ],
    },
    Task {
        name: "self-check",
        about: "Lint and test the xtask crate: the task table and the CI guards.",
        steps: SELF_CHECK,
    },
    Task {
        name: "doc",
        about: "Build the API docs with warnings denied.",
        steps: &[Step::CargoEnv(
            &[("RUSTDOCFLAGS", "-D warnings")],
            &[
                "doc",
                "--locked",
                "--workspace",
                "--no-deps",
                "--all-features",
            ],
        )],
    },
    Task {
        name: "test",
        about: "Run the workspace tests with all features, then with default features.",
        steps: &[
            Step::Cargo(&["test", "--locked", "--workspace", "--all-features"]),
            Step::Cargo(&["test", "--locked", "--workspace"]),
        ],
    },
    Task {
        name: "browser",
        about: "Run the Chromium loader and end-to-end tests against the committed bundle.",
        steps: &[Step::Cargo(&[
            "test",
            "--locked",
            "--all-features",
            "--test",
            "browser",
            "--test",
            "e2e",
            "--",
            "--ignored",
            "--test-threads=1",
        ])],
    },
    Task {
        name: "bundle-check",
        about: "Fail when the demo bundle sources changed after the last `cargo xtask bundle`.",
        steps: &[Step::Run("bundle-check", bundle::check)],
    },
    Task {
        name: "bundle-setup",
        about: "Install the demo toolchain (1.97.0, wasm32) and wasm-bindgen-cli 0.2.129.",
        steps: &[
            Step::Cmd(
                "rustup",
                &[
                    "toolchain",
                    "install",
                    "1.97.0",
                    "--profile",
                    "minimal",
                    "--target",
                    "wasm32-unknown-unknown",
                    "--component",
                    "clippy,rustfmt",
                ],
            ),
            Step::Cargo(&[
                "install",
                "wasm-bindgen-cli",
                "--version",
                "0.2.129",
                "--locked",
            ]),
        ],
    },
    Task {
        name: "demo-lint",
        about: "Check the format of the demo wasm crate and lint it for wasm.",
        steps: &[Step::Run("demo-lint", bundle::lint)],
    },
    Task {
        name: "bundle",
        about: "Build examples/islands/ from source and write its source hash. Run bundle-setup first.",
        steps: &[Step::Run("bundle", bundle::build)],
    },
    Task {
        name: "coverage",
        about: "Run the workspace with coverage. Fail under 85% of the lines.",
        steps: &[Step::Cargo(&[
            "llvm-cov",
            "--locked",
            "--workspace",
            "--exclude",
            "xtask",
            "--all-features",
            "--all-targets",
            "--summary-only",
            "--fail-under-lines",
            "85",
        ])],
    },
    Task {
        name: "msrv",
        about: "Check both libraries on the MSRV toolchain (1.97).",
        steps: &[Step::Toolchain(
            "1.97",
            &[
                "check",
                "--locked",
                "--lib",
                "-p",
                "autumn-plugin-leptos",
                "-p",
                "autumn-plugin-leptos-client",
                "--all-features",
            ],
        )],
    },
    Task {
        name: "pre-commit",
        about: "Run fmt, clippy and test. The git hook runs this task.",
        steps: &[Step::Task("fmt"), Step::Task("clippy"), Step::Task("test")],
    },
];

/// The tasks of `cargo xtask ci`, in the order of the CI jobs.
pub const CI: &[&str] = &[
    "fmt",
    "clippy",
    "self-check",
    "doc",
    "test",
    "browser",
    "bundle-check",
    "bundle-setup",
    "demo-lint",
    "bundle",
    "coverage",
    "msrv",
];

/// The tasks that only run locally. CI does not run them.
pub const LOCAL: &[&str] = &["pre-commit"];
