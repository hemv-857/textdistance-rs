# Contributing

Thanks for your interest in improving `textdistance-rs`! This project participates in **Winter of Code Social (WOCS) 2026**, and contributions of every size and experience level are welcome — including first-time open-source contributors.

## Contents

- [Requirements](#requirements)
- [Local setup](#local-setup)
- [Checks to run before opening a PR](#checks-to-run-before-opening-a-pr)
- [Issues and claiming work](#issues-and-claiming-work)
- [Pull request process](#pull-request-process)
- [Code style and project conventions](#code-style-and-project-conventions)
- [AI policy](#ai-policy)
- [Communication](#communication)
- [Ground rules](#ground-rules)

## Requirements

- **Rust stable** with Cargo (install via [rustup](https://rustup.rs/) if you don't have it). This is all you need for the library, CLI, and `cargo test`.
- **Python 3 + `textdistance==4.6.2`** — optional, only needed to run the parity adapter (`adapter/test_adapter.py`) and differential fuzzer (`fuzz/fuzz_harness.py`).
- **Docker** — optional, only for building/running the container image.
- `git` and a GitHub account.

## Local setup

```bash
# 1. Fork the repository on GitHub, then clone your fork
git clone https://github.com/<your-username>/textdistance-rs.git
cd textdistance-rs

# 2. Add the upstream remote (so you can rebase on latest master)
git remote add upstream https://github.com/hemv-857/textdistance-rs.git
git fetch upstream

# 3. Build and run the existing tests
cargo build
cargo test --all-features
```

Optional parity checks against the Python original:

```bash
python3 -m venv .venv && source .venv/bin/activate
pip install "textdistance==4.6.2"
cargo build --release
PYTHON_BIN=python3 RUST_BIN=./target/release/textdistance \
  python3 adapter/test_adapter.py --verbose
python3 fuzz/fuzz_harness.py --duration 60
```

## Checks to run before opening a PR

CI runs these on every pull request, so make sure they pass locally:

```bash
cargo fmt --all -- --check
cargo clippy --all-targets --all-features
cargo test --all-features
cargo test --no-default-features
cargo publish --dry-run
```

Run the packaging check from a clean working tree. It packages and verifies the
crate locally without publishing to crates.io or needing a crates.io token.

If your change touches feature gating, also run:

```bash
cargo build --all-features
```

If you could not run a check (for example the Python adapter on a machine without Python), say so in the PR description.

## Issues and claiming work

Browse the [open issues](https://github.com/hemv-857/textdistance-rs/issues?q=is%3Aissue+is%3Aopen) and filter by:

- [`good first issue`](https://github.com/hemv-857/textdistance-rs/issues?q=is%3Aissue+is%3Aopen+label%3A%22good+first+issue%22) — beginner-friendly tasks
- [`level 1`](https://github.com/hemv-857/textdistance-rs/issues?q=is%3Aissue+is%3Aopen+label%3A%22level+1%22) — small / beginner-friendly (WOCS: 2 points)
- [`level 2`](https://github.com/hemv-857/textdistance-rs/issues?q=is%3Aissue+is%3Aopen+label%3A%22level+2%22) — moderate implementation or understanding (WOCS: 5 points)
- [`level 3`](https://github.com/hemv-857/textdistance-rs/issues?q=is%3Aissue+is%3Aopen+label%3A%22level+3%22) — complex / substantial contributions (WOCS: 11 points)

**How to claim an issue:**

1. Read the issue description, scope, and acceptance criteria carefully.
2. Comment on the issue saying you'd like to work on it (mention any relevant context or ask clarifying questions).
3. **Wait until a maintainer/mentor assigns the issue to you before starting work.** This avoids duplicate effort.
4. If you can no longer work on an assigned issue, comment on it so it can be reassigned.

Difficulty labels (`level 1`, `level 2`, `level 3`) are assigned by project admins/mentors and are final once your PR is merged. If an issue is unassigned and inactive for a while, it may be reassigned to another contributor.

**Opening a new issue:**

- Use a descriptive title and explain the problem or task clearly.
- Include expected outcome, relevant files/areas of the project, and (for bugs) steps to reproduce with expected vs actual behavior and environment details.
- Feature ideas: open an issue to discuss scope before writing a large PR.
- Security issues: see [SECURITY.md](SECURITY.md) — do not open public issues.

Please avoid opening unnecessary or duplicate issues just to generate activity.

## Pull request process

1. Create a branch from the latest `master` (the repository's default branch), for example:
   ```bash
   git checkout -b fix/sorensen-empty-strings
   ```
2. Make a focused change; keep unrelated refactors out of the PR.
3. Add or update tests for behavior changes.
4. Run the checks listed above.
5. Commit using clear conventional prefixes: `feat:`, `fix:`, `docs:`, `test:`, `chore:`, `ci:`, `refactor:`.
6. Push your branch to your fork and open a pull request against `hemv-857/textdistance-rs` `master`.
7. In the PR description, include:
   - What changed and why
   - `Closes #<issue-number>` (or `Fixes #<issue-number>`)
   - How you tested it (commands run and results)
   - Any checks you couldn't run
   - AI disclosure if you used AI tools (see [AI policy](#ai-policy))
8. Respond to review feedback and keep the branch up to date with `master` if asked.

**WOCS labels:** Every eligible PR needs the `wocs` label and one of `level 1`, `level 2`, or `level 3` (exact lowercase spelling). **Project admins/mentors add these labels before merging** — contributors do not need to add them, and labels cannot be changed once the PR is merged. Only merged PRs with the correct labels, an active webhook on the repository, and a WOCS registration count toward the leaderboard.

## Code style and project conventions

- **Formatting:** run `cargo fmt --all` before committing; CI enforces `cargo fmt --all -- --check`.
- **Lint:** keep `cargo clippy --all-targets --all-features` warning-free. Fix warnings instead of adding `#[allow]` unless discussed.
- **No `unsafe`:** the crate currently has zero `unsafe` blocks; keep it that way unless an issue explicitly requires otherwise.
- **No external algorithm crates:** algorithms are implemented from scratch in `src/algorithms/` and exposed through the `Distance`, `Similarity`, and `VectorDistance` traits. Don't add new dependencies unless an issue asks for it or a maintainer agrees first.
- **Python parity:** behavior should match Python `textdistance` 4.6.2, including edge cases. Check `DECISIONS.md` for documented intentional divergences, `adapter/test_adapter.py` for parity expectations, and `README.md` for the distance-vs-similarity CLI note.
- **Unicode correctness:** string algorithms should use character counts (`.chars().count()`) rather than byte length (`.len()`) unless an algorithm specifically operates on bytes.
- **Tests:** add unit tests under the relevant `src/algorithms/` module, and integration tests in `tests/` for CLI behavior. Property tests use `proptest`. Make sure new tests fail without your fix and pass with it.
- **Docs:** update `README.md` / rustdoc when public behavior, CLI usage, or counts change. Do not invent benchmark or test numbers — reference existing artifacts under `bench/` or test output.
- **Repository hygiene:** don't commit `target/`, `__pycache__/`, `.pyc` files, editor/OS files, secrets, or unrelated `Cargo.lock` churn. Don't commit `.env` files or credentials.
- **One concern per PR:** keep diffs minimal and focused on the linked issue.

## AI policy

AI usage is decided at the project level. For `textdistance-rs`, **AI-assisted contributions are allowed with restrictions**:

- **Allowed:** using AI tools to learn, explore the codebase, draft code, tests, or documentation, and debug issues.
- **Required:**
  - **Disclose** AI assistance in the pull request description — name the tool(s) and what they were used for (for example, "Generated with Claude Code" or "AI used for drafting tests; reviewed and verified manually").
  - **Understand every line you submit.** You must be able to explain your changes and reasoning to a reviewer. Don't submit code you can't explain.
  - **Verify everything yourself:** run the checks locally, make sure tests actually exercise the fix, and never submit unverified claims or made-up results.
- **Not allowed:**
  - Fully automated low-effort PRs or issue spam, or AI-generated PRs you cannot maintain or explain.
  - Submitting AI-generated code without disclosure or without running the checks.
  - Sharing secrets, credentials, or private data with AI tools.
  - Using AI to impersonate another contributor, bypass review, or solve an issue assigned to someone else.
  - AI-generated benchmark/test numbers that were not actually produced by running the code.

Reviewers may ask you to explain any part of your PR. PRs that violate this policy — or contributions using AI where prohibited — may be closed without merging. Under WOCS rules, unauthorized AI usage can result in points being reset to zero. The goal is to learn and build real open-source skills, not just collect points.

## Communication

- Prefer GitHub issues and pull request comments for technical discussion so everyone can learn from it and decisions stay visible.
- For WOCS, use this project's forum in the Code Social Discord server (`https://discord.gg/MSTNyRSPYW`) or the `#wocs-help` channel for program questions.
- Avoid moving project discussions into private DMs or separate group chats.
- Be responsive and patient: maintainers review PRs as time allows. If a PR can't be merged, we'll explain why and what needs to change.

## Ground rules

- Be respectful, welcoming, and constructive — many participants are making their first open-source contribution.
- Keep changes focused: one concern per pull request.
- Follow the existing code style; fmt, Clippy, and tests must pass.
- Add or update tests for behavior changes.
- Never commit secrets, `.env` files, or credentials.
- By contributing, you agree your work is released under the repository's license (MIT unless stated otherwise).
