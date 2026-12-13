# Maintaining Adaptive VM Policy Lab

This repository records a completed study of predictive page reads. Start with the [README](README.md), then use the [research report](docs/research-report.md) and [evidence index](docs/evidence-index.md) to trace a result to its measurements.

## Scope

Maintain the documentation and keep the published experiments reproducible. Start a new experiment only when the maintainer requests one.

## Check your changes

- Follow the [reproduction guide](docs/reproduce-c0d.md) for the result you changed or described. Check that relative links work from the file that contains them.
- Use the pinned Rust toolchain. Run `cargo fmt --check`, `cargo clippy --locked --all-targets -- -D warnings` and `cargo test --locked --all-targets`. Verify that each command actually ran.
- Keep the [CI checks](.github/workflows/ci.yml) and independent reference calculations separate from the implementation they check.

## Preserve the record

Keep original contracts, configurations, plans, measurements and reports intact. Write new output to a fresh directory. Preserve failures that affect how readers interpret a result. The [C0-D release](https://github.com/NoctilumeDev/AdaptiveVMPolicyLab/releases/tag/c0d-development-v1) keeps the full history of setup problems.

Use a short-lived branch and a pull request. After merge, verify the published files and CI on the exact `main` commit. Delete the branch only after checking that its tip matches the merged pull request.
