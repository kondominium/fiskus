# Contributing

> **Build notice.** This section is for people and agents building fiskus. It describes how the code, docs, and guide are changed. A build of fiskus is not a tax assessment, must not be used to file a return, and is not official software of the Federal Ministry of Finance (Bundesministerium der Finanzen, BMF) or ELSTER. Nothing here is tax advice.

Start with [Workflow](workflow.md), then read the page for the part you are touching. Agents start with `.agents/AGENTS.md`.

| Page | Read it for |
|---|---|
| [Reporting](reporting.md) | Reporting a wrong figure, an inconsistency or a missing rule, with no code |
| [Workflow](workflow.md) | Branches, rebasing, commits, handover |
| [Releasing](releasing.md) | Cutting a release, version policy, recovery |
| [Code](code.md) | Gates, code rules, style, examples |
| [Tests](tests.md) | Which test layer proves a claim, benchmarks |
| [Guide](guide.md) | Changing `docs/guides/`, its charts and icons |
| [Language](language.md) | Writing docs and doc comments |
| [Design](design.md) | The wordmark, colors, typography |

## Repository layout

| Path | What it holds |
|---|---|
| `packages/rust/` | The `fiskus` crate: source, build script, tests, benchmarks, examples, and the guide and conformance scripts. Its gates are the `make rust-*` targets |
| `data/` | Data shared by the packages: the tax-year rules in `data/rules/` and the BMF conformance fixtures in `data/conformance/`. Each package reaches them through a symlink or a relative path |
| `docs/` | The docs book, the guide and these contributing pages, shared by every package |
| `scripts/release/` | Release tooling for the whole repository: one version, one changelog, one tag |

Each package has its own target directory and lockfile. Shared targets, such as `make docs` and `make gates`, run from the repository root.

For how fiskus is built, tested and measured, see [Build](../internal/build/README.md), [Testing](../internal/testing/README.md) and [Benchmarks](../internal/benchmarks.md). Those pages describe the model. These pages say what to do.
