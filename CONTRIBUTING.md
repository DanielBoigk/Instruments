# Contributing

Thank you for contributing to **Instruments**! Please follow these rules so that contributions stay reviewable and the project's workflow stays intact.

## Models

- Use a strong coding model for your work: **GLM 5.3** or better (Opus, Sonnet, Sol, ...).
- **Always state which model you used**, in the PR description (and in commit messages when it changes mid-task).

## Workflow

- **One PR per issue/task.** Do not bundle several backlog tasks into one PR.
- **Only pick tasks that have no dependencies.** A task listed in `docs/backlog/` as "after T-0xx" is only free once all tasks it depends on are done (and moved to `docs/backlog/done.md`).
- Follow the rules in [`AGENTS.md`](AGENTS.md). They are binding for human and model contributors alike: start from `docs/status.md`, follow the flow in `docs/backlog/backlog.md` (tests first, gates green, then vault), and update the vault pages the task touched.
- Do not start writing code unprompted; the maintainer decides when implementation begins. If a task has no page yet, write the page first and stop for review if it contains a real decision.

## Multiple tasks in a row

If you want to work on several tasks, do them **sequentially, not in parallel**: finish one task, open its PR, and wait until it is merged (or explicitly cleared by the maintainer) before starting the next task and its own PR. This keeps every PR a single task, and it also keeps `docs/status.md` and the backlog pages consistent — each PR's handover must build on the previous one, not race it.

If your next task genuinely does not touch the previous one and you don't want to wait, ask the maintainer first; only proceed with a second open PR on their go-ahead.

## Gates

Before you open the PR, the gates from `AGENTS.md` must be green: `cargo fmt --check`, `cargo clippy --all-targets -- -D warnings`, `cargo nextest run`, and `julia --project=training -e 'using Pkg; Pkg.test()'` — plus the plugin and GUI gates when relevant.
