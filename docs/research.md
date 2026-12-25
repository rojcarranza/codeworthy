# Research behind dod

Status: draft

Read on Dec 15 and 16, 2026, the testing section on Dec 18, and the last section on Dec 21 and 22, from each tool's own documents and source. Nothing here was run inside Copilot or Codex.
Star counts are as read and move daily. Each part lists what it could not verify.

## The check behind each control in Rust, Python, Swift, Go and Shell


All sources were read on 2026-12-15 from each tool's default branch. `gh:owner/repo/path` means `https://raw.githubusercontent.com/owner/repo/HEAD/path`. "Absence" means I searched the named file and found no such option, so there is no quote. Nothing was written to any repository.

### Rust

| Check | Tool | Command or setting | Default | Quote | Source |
|---|---|---|---|---|---|
| Format | rustfmt | `cargo fmt --check` | - | "exit with `0` if Rustfmt would not make any formatting changes to the input, and `1` if Rustfmt would make changes" | gh:rust-lang/rustfmt/README.md |
| Lint | clippy | `CARGO_BUILD_WARNINGS=deny cargo clippy` (older: `-- -D warnings`) | - | "Since Cargo 1.97, the recommended way to do this is by using the [`build.warnings`] config option." | gh:rust-lang/rust-clippy/book/src/usage.md |
| Types | compiler | `cargo check` | - | "Check a local package and all of its dependencies for errors." | doc.rust-lang.org/cargo/commands/cargo-check.html |
| Test skip | libtest | `#[ignore]`, `#[ignore = "reason"]` | - | "to tell the test harness to not execute that function as a test" | gh:rust-lang/reference/src/attributes/testing.md |
| Test retries | cargo-nextest | `--retries N` (libtest: absence in `library/test/src/cli.rs`) | 0 | "cargo-nextest supports _retrying_ failed tests with the `--retries` option." | gh:nextest-rs/nextest/site/src/docs/features/retries.md |
| Test focus | - | none in source (absence) | - | - | - |
| Coverage | cargo-llvm-cov | `--fail-under-lines <MIN>` (also `-functions`, `-regions`, `-file-lines`); writes `--json --lcov --cobertura --codecov --text --html` | none | "Exit with a status of 1 if the total line coverage is less than MIN percent" | gh:taiki-e/cargo-llvm-cov/README.md |
| Function length | clippy `too_many_lines` (pedantic, off by default) | `too-many-lines-threshold` | 100 | "The maximum number of lines a function or method can have" | gh:rust-lang/rust-clippy/book/src/lint_configuration.md |
| Complexity | clippy `cognitive_complexity` (restriction) | `cognitive-complexity-threshold` | 25 | "left in `restriction` so as to not mislead users into using this lint as a measurement tool" | gh:rust-lang/rust-clippy/clippy_lints/src/cognitive_complexity.rs |
| Audit | cargo-audit; `cargo deny check advisories` | RustSec; `db-urls = ["https://github.com/RustSec/advisory-db"]` | - | "crates with security vulnerabilities reported to the [RustSec Advisory Database]" | gh:rustsec/rustsec/cargo-audit/README.md; gh:EmbarkStudios/cargo-deny/docs/src/checks/advisories/cfg.md |
| Security | CodeQL; Semgrep CE; opengrep | - | - | "Rust analysis is now Generally Available (GA)." | gh:github/codeql/rust/ql/lib/CHANGELOG.md |

### Python

| Check | Tool | Command or setting | Default | Quote | Source |
|---|---|---|---|---|---|
| Format | ruff | `ruff format --check` | - | "exit with a non-zero status code upon detecting any unformatted files" | gh:astral-sh/ruff/docs/formatter.md |
| Lint | ruff | `ruff check` (no warning level; any violation fails) | exit 1 | "`1` if violations were found." | gh:astral-sh/ruff/docs/linter.md |
| Types | mypy; pyright; ty | `ty check` | - | ty 1.0.0, "Released on 2026-12-01": "This is the first stable release of ty". PyPI shows 1.4.0, "Production/Stable". | gh:astral-sh/ty/CHANGELOG.md; pypi.org/pypi/ty/json |
| Test skip | pytest | `@pytest.mark.skip(reason="...")`, `pytest.skip(reason)` | - | `@pytest.mark.skip(reason="no way of currently testing this")` | gh:pytest-dev/pytest/doc/en/how-to/skipping.rst |
| Test retries | pytest-rerunfailures (not in pytest core) | `--reruns N`, `@pytest.mark.flaky(reruns=5)` | - | "Several pytest plugins support this" | gh:pytest-dev/pytest/doc/en/explanation/flaky.rst; gh:pytest-dev/pytest-rerunfailures/README.rst |
| Test focus | - | none in source; CLI `-k`, `-m` | - | - | - |
| Coverage | coverage.py | `[report] fail_under`; writes html, xml ("compatible with `Cobertura`_"), json, lcov | none | "If the total coverage measurement is under this value, then exit with a status code of 2." | gh:nedbat/coveragepy/doc/config.rst |
| Coverage | pytest-cov | `--cov-fail-under MIN`; `--cov-report` term, html, xml, json, markdown, lcov | none | "Fail if the total coverage is less than MIN." | gh:pytest-dev/pytest-cov/docs/config.rst |
| Function length | ruff `PLR0915` (not in `DEFAULT_SELECTORS`) | `lint.pylint.max-statements` | 50 | "By default, this rule allows up to 50 statements" | gh:astral-sh/ruff/crates/ruff_linter/src/rules/pylint/rules/too_many_statements.rs |
| File length | pylint `max-module-lines`; ruff has none (no `C0302` in `codes.rs`) | - | 1000 | "Maximum number of lines in a module." | gh:pylint-dev/pylint/pylint/checkers/format.py |
| Complexity | ruff `C901` (not in default set) | `lint.mccabe.max-complexity` | 10 | `DEFAULT_MAX_COMPLEXITY: usize = 10` | gh:astral-sh/ruff/crates/ruff_linter/src/rules/mccabe/settings.rs |
| Audit | pip-audit | `-s pypi\|osv\|esms`; exits 1 on findings | pypi | "It uses the Python Packaging Advisory Database" | gh:pypa/pip-audit/README.md |
| Security | ruff `S`; bandit (Apache) | `select = ["S"]` (only S102, S110, S112 are in the default set) | - | "Bandit is a tool designed to find common security issues in Python code." | gh:PyCQA/bandit/README.rst; gh:astral-sh/ruff/crates/ruff_linter/src/settings/mod.rs |

### Swift

| Check | Tool | Command or setting | Default | Quote | Source |
|---|---|---|---|---|---|
| Format | swift-format (in toolchain since Swift 6) | `swift format lint --strict` | lenient | "lint warnings will cause the tool to exit with a non-zero exit code (failure)" | gh:swiftlang/swift-format/README.md |
| Format | SwiftFormat | `swiftformat --lint` (exit 1) | - | "will return a nonzero error code" | gh:nicklockwood/SwiftFormat/README.md |
| Lint | SwiftLint | `swiftlint lint --strict` | `strict: false` | "Upgrades warnings to serious violations (errors)." | gh:realm/SwiftLint/Source/swiftlint/Common/LintOrAnalyzeArguments.swift |
| Types | compiler | `swift build` | - | not verified (no warnings-as-errors source read) | - |
| Test skip | XCTest; Swift Testing | `throw XCTSkip(...)`; `@Test(.disabled("reason"))` | - | "The test will now always be skipped." | gh:swiftlang/swift-testing/Sources/Testing/Testing.docc/EnablingAndDisabling.md; gh:swiftlang/swift-corelibs-xctest/Sources/XCTest/Public/XCTSkip.swift |
| Test retries | swift test; xcodebuild | `--maximum-repetitions N --repeat-until pass`; `-retry-tests-on-failure` (max 3) | off | "Only supported for Swift Testing test suites." / "If specified, tests will retry on failure." | gh:swiftlang/swift-package-manager/Sources/Commands/SwiftTestCommand.swift; `xcodebuild -help` (Xcode 27.3) |
| Test focus | - | none in source; CLI `--filter` | - | - | - |
| Coverage | swift test | `--enable-code-coverage`, `--show-codecov-path`. On main: `--enable-coverage`, `--coverage-format json\|html\|lcov`, old flag marked deprecated. Read by `llvm-cov`; `xccov` reads Xcode results. No threshold (absence). | json | "Produce a JSON coverage report by executing 'llvm-cov export'." | gh:swiftlang/swift-package-manager/Sources/Commands/Coverage/CoverageOptions.swift |
| Function length | SwiftLint `function_body_length` (on by default) | warning / error | 50 / 100 | `SeverityLevelsConfiguration<Self>(warning: 50, error: 100)` | gh:realm/SwiftLint/Source/SwiftLintBuiltInRules/Rules/Metrics/FunctionBodyLengthRule.swift |
| File length | SwiftLint `file_length` | warning / error | 400 / 1000 | `(warning: 400, error: 1000)` | …/Rules/RuleConfigurations/FileLengthConfiguration.swift |
| Complexity | SwiftLint `cyclomatic_complexity` | warning / error | 10 / 20 | `(warning: 10, error: 20)` | …/RuleConfigurations/CyclomaticComplexityConfiguration.swift |
| Audit | osv-scanner | `Package.resolved`: source enables `packageresolved.Name` under "// Swift", but the documented lockfile table has no Swift row | - | - | gh:google/osv-scanner/internal/scalibrplugin/presets.go; …/docs/supported_languages_and_lockfiles.md |
| Security | CodeQL (Swift 5.4-6.3); Semgrep CE; opengrep | - | - | "Support for the analysis of Swift requires macOS." | gh:github/codeql/docs/codeql/reusables/supported-versions-compilers.rst |

### Go

| Check | Tool | Command or setting | Default | Quote | Source |
|---|---|---|---|---|---|
| Format | gofmt | `gofmt -l` exits 0 even when it lists files; only the `-d` path sets exit 1 (`errFormattingDiffers`). Gate on empty output or use `-d`. | - | "If a file's formatting is different from gofmt's, print its name to standard output." | gh:golang/go/src/cmd/gofmt/doc.go; …/gofmt.go |
| Lint | golangci-lint | `golangci-lint run`; `issues-exit-code`; default set `standard` = errcheck, govet, ineffassign, staticcheck, unused | 1 | "Exit code when at least one issue was found." | gh:golangci/golangci-lint/.golangci.reference.yml; …/pkg/lint/lintersdb/builder_linter.go |
| Types | compiler; `go vet` | `go build`, `go vet` | - | "Vet runs the Go vet tool (cmd/vet) on the named packages and reports diagnostics." | gh:golang/go/src/cmd/go/alldocs.go |
| Test skip | testing | `t.Skip()` | - | "Skip is equivalent to Log followed by SkipNow." | gh:golang/go/src/testing/testing.go |
| Test retries | gotestsum (none in `go test`: absence) | `--rerun-fails[=n]` | 2 | "Maximum attempts defaults to 2" | gh:gotestyourself/gotestsum/README.md |
| Test focus | - | none in source; CLI `-run`, `-skip` | - | - | - |
| Coverage | go test | `-coverprofile cover.out` (Go cover profile only); no threshold flag (absence in `alldocs.go`) | - | "Write a coverage profile to the file after all tests have passed." | gh:golang/go/src/cmd/go/alldocs.go |
| Coverage threshold | go-test-coverage (third party) | `threshold:` in config | - | "report issues when test coverage falls below a specified threshold" | gh:vladopajic/go-test-coverage/README.md |
| Function length | `funlen` (not in standard set) | `lines`, `statements` | 60, 40 | "The default limits are 60 lines and 40 statements." | gh:ultraware/funlen/README.md |
| Complexity | `gocyclo`; `cyclop`; `gocognit` | `min-complexity`; `max-complexity` | 30; 10; 30 | "Default: 30 (but we recommend 10-20)" | gh:golangci/golangci-lint/.golangci.reference.yml |
| Audit | govulncheck | exits non-zero on findings, but 0 with `-json`, sarif or openvex | - | "By default, govulncheck makes requests to the Go vulnerability database at https://vuln.go.dev." | gh:golang/vuln/cmd/govulncheck/doc.go |
| Security | gosec (Apache); CodeQL ("Go up to 1.27"); Semgrep CE | - | - | "Inspects source code for security problems by scanning the Go AST and SSA code representation." | gh:securego/gosec/README.md |

### Shell

| Check | Tool | Command or setting | Default | Quote | Source |
|---|---|---|---|---|---|
| Format | shfmt | `shfmt -d` | - | "Error with a diff when the formatting differs." | gh:mvdan/sh/cmd/shfmt/shfmt.1.scd |
| Lint | ShellCheck (GPLv3) | `shellcheck`; `--severity` | style (everything fails) | "1: All files successfully scanned with some issues." | gh:koalaman/shellcheck/shellcheck.1.md |
| Types | none | `bash -n` is syntax only | - | "Read commands but do not execute them." | bash `help set` |
| Test skip | bats | `skip` | - | "Tests can be skipped by using the `skip` command" | gh:bats-core/bats-core/docs/source/writing-tests.md |
| Test focus | bats | tag `bats:focus` | - | "the exit code of successful runs will be overridden to 1" | same |
| Test retries | bats | `BATS_TEST_RETRIES` | 0 | "The default of 0 means the test must pass on the first attempt." | same |
| Coverage | kcov | HTML, Cobertura XML, JSON; no threshold (`--limits` only sets report bands: "default: 25,75") | - | `--bash-handle-sh-invocation`: "Does not work well on some systems, so the default is not to use this." | gh:SimonKagstrom/kcov/doc/kcov.1 |
| Coverage | bashcov | HTML via SimpleCov; threshold via `.simplecov` (`minimum 90`, "fail the suite below 90% line coverage") | - | "This heuristic is susceptible to false positives" | gh:infertux/bashcov/USAGE.md; gh:simplecov-ruby/simplecov/README.md |
| Function length, complexity | none | absence in ShellCheck man page | - | - | - |
| Audit | none | no shell row in the osv-scanner table | - | - | - |
| Security | ShellCheck; Semgrep CE (Bash listed under experimental); opengrep lists Bash; CodeQL has no shell language | - | - | "gives warnings and suggestions for bash/sh shell scripts" | gh:koalaman/shellcheck/README.md |

### Cross-language

- **osv-scanner lockfiles (documented):** `Cargo.lock`; `go.mod`; `Pipfile.lock`, `poetry.lock`, `requirements.txt`, `pdm.lock`, `pylock.toml`, `uv.lock`. It reads OSV.dev: "The primary data source for vulnerability information."
- **Semgrep CE (LGPL-2.1):** Go, Python, Rust and Swift are each "Community supported • Limited to single-function analysis • Community rules" (semgrep.dev/docs/semgrep-ce-languages). Its README says "it can only analyze code within the boundaries of a single function or file".
- **opengrep (LGPL-2.1):** lists Bash, Go, Python, Rust and Swift and is "Compatible with Semgrep rules". It states no maturity levels.
- **CodeQL licence:** not authorised "in connection with any codebase that is not an Open Source Codebase (e.g., code in a private repo in GitHub)" unless under paid GitHub Advanced Security (gh:github/codeql-cli-binaries/LICENSE.md).

**Checks that can fail with no code change:**
- Advisory audits: cargo-audit, `cargo deny check advisories` ("fetched and checked by default"), pip-audit, govulncheck and osv-scanner all read a live database.
- Unpinned tool versions (my inference, not quoted): a new clippy, ruff, golangci-lint or ShellCheck release adds lints, and deny-warnings also picks up new rustc warnings.
- Tests that need retries.

**Gaps:**
- **Shell:** no type check, function length, complexity or dependency audit. kcov has no threshold; bashcov only through SimpleCov.
- **Go:** no built-in coverage threshold or retries, and `gofmt -l` does not fail by itself.
- **Swift:** no coverage threshold, and osv-scanner support is in source but undocumented.
- **Rust:** no libtest retries, and the complexity lint disclaims itself as a measure.
- **Python:** ruff has no file length rule, and pytest core has no retries.
- **Focus markers:** only bats has one.
- **Off by default:** the length and complexity rules in clippy, ruff and golangci-lint must be switched on; SwiftLint's are on.

**Not verified:**
- Swift compiler warnings-as-errors switch.
- Whether clippy has a file length lint.
- mypy and pyright strictness flags.
- cargo-audit exit codes.
- Which Go release made `gofmt -d` exit 1.
- Any Swift-native advisory tool.
- Whether Semgrep or CodeQL rule packs update without pinning.

## Agent harnesses: how Claude Code, Copilot and Codex take a guard, a deny rule, skills and session records

All facts below were read on 2026-12-15 from the vendors' raw docs or source; nothing was run. Codex docs at `developers.openai.com/codex/*` now redirect to `learn.chatgpt.com/docs/*`. VS Code docs have moved to `docs/agents/` and `docs/agent-customization/`, and VS Code now has a "Session Target" (Copilot, Claude, Codex, deprecated Local). Source tags are listed at the end.

### 1. Hook before a tool call

| Harness | Files (project / user) | Event and entry | Input | Refusal |
|---|---|---|---|---|
| Claude Code | `.claude/settings.json`, `.claude/settings.local.json` / `~/.claude/settings.json` [CC1] | `PreToolUse`: `{"matcher":"Bash","hooks":[{"type":"command","command":"…"}]}` | stdin JSON with `tool_name`, `tool_input.command` | "Exit with code 2 to block the action", or `hookSpecificOutput.permissionDecision:"deny"`. Exit 1 does not block: "To enforce a policy, use `exit 2`." |
| Copilot Chat, VS Code | Session Target "Copilot" reads the same files as the CLI: they "share this harness and its hook format" [VS1]. Claude and Codex targets use their own hook systems. | as CLI | as CLI | as CLI. Preview: "Visual Studio Code, where the hooks experience is in public preview" [GH2]. "repository hooks require a trusted working folder" [VS1]. |
| Copilot CLI | `.github/hooks/*.json`, `.github/copilot/settings.json`, plus "Cross-tool `.claude/settings.json`… also read" / `~/.copilot/hooks/*.json`, `~/.copilot/settings.json` [GH1] | `{"version":1,"hooks":{"preToolUse":[{"type":"command","bash":"…"}]}}` | camelCase: `"toolName":"bash","toolArgs":{"command":"ls"}` [GH10]. PascalCase `PreToolUse`: snake_case, and payloads "report `tool_name` as the Claude tool name (for example, `Bash`, not `bash`)" | top-level `permissionDecision:"deny"`; "exit `2` is treated as a deny"; other non-zero exits also deny; "Timeouts are always fail-open" [GH1] |
| Copilot cloud agent | Only `.github/hooks/*.json`: "the only hook configuration that exists by default is `.github/hooks/*.json` inside the cloned repository" [GH1]. `.claude/settings.json` hooks do not load there. | same; only `bash`/`command` honoured | same | same; `"ask"` "is treated as `"deny"`" |
| Codex CLI | `.codex/hooks.json` exists (or `[hooks]` in `.codex/config.toml`) / `~/.codex/hooks.json` [CX1] | `PreToolUse`, same nested shape as Claude, matcher `Bash` | "`Bash` and `apply_patch` use `tool_input.command`" | `hookSpecificOutput.permissionDecision:"deny"`, or "exit code `2` and write the blocking reason to `stderr`" |

- **Codex events:** `SessionStart`, `SessionEnd`, `SubagentStart`, `SubagentStop`, `PreToolUse`, `PermissionRequest`, `PostToolUse`, `PreCompact`, `PostCompact`, `UserPromptSubmit`, `PreModelRequest`, `PostModelRequest`, `Stop`, `Interrupt`.
- **Codex stability:** stable. "Hooks are enabled by default" [CX1]; the source has `key: "hooks", stage: Stage::Stable, default_enabled: true` [CX7].
- **Codex in an untrusted project:** project hooks do not run. Codex "loads hooks only from trusted project layers… User and system hooks can still load in untrusted projects."
- **Codex per-hook review:** even in a trusted project, "new or changed hooks are marked for review and skipped until trusted" (via `/hooks`).
- **Codex caveat:** "Treat tool hooks as a useful guardrail, not a complete enforcement boundary."
- **VS Code organisation control:** only partial. With the `ChatHooks` policy set to false, repository and custom-agent hooks stop, but "It does not stop user hooks, policy hooks, or hooks that the runtime loads from installed plugin folders" [VS2]. `ChatAllowManagedHooksOnly` restricts hooks to managed sources.

### 2. Deny rules without a hook

| Harness | Fact |
|---|---|
| Claude Code | `permissions.deny: ["Bash(git push *)"]`. "Bash rules match the whole command text, with `*` standing in for any text"; it "isn't a security boundary around the program" (`git -C . push` is not matched) [CC2]. |
| Copilot Chat, VS Code | No hard deny: in `chat.tools.terminal.autoApprove`, "`false` asks for confirmation rather than blocking it". Rules go "in User settings, not Workspace settings" [VS3], so a project file cannot carry them. |
| Copilot CLI | `--deny-tool='shell(git push)'`: "the AI model cannot use that tool at all" [GH3]. It is a per-session flag: "`permissions-config.json` doesn't support deny rules… or repository-local shared policy" [GH4]. Only enterprise-managed settings carry `permissions.deny`. |
| Copilot cloud agent | None: "The agent runs with all tool permissions pre-granted" [GH1]. The hook is the only gate. |
| Codex CLI | `approval_policy`: `on-request`, `never` or `granular`; "`untrusted` is unsupported, and `on-failure` is deprecated" [CX4]. `sandbox_mode`: `read-only`, `workspace-write`, `danger-full-access`. Rules live in `~/.codex/rules/*.rules` and `<repo>/.codex/rules/`. |

Codex can forbid `git push --no-verify` with `prefix_rule(pattern=["git","push","--no-verify"], decision="forbidden")`; `forbidden` means "Block the request without prompting" [CX2]. Three limits apply:
- "the `pattern` must be an exact prefix", so `git push origin --no-verify` would not match (my inference from that sentence).
- "Rules are experimental and may change."
- Project rules "load only when the project `.codex/` layer is trusted."

### 3. OS-level sandbox

| Harness | Default | Systems |
|---|---|---|
| Claude Code | "Sandboxing is off until you turn it on"; covers shell commands only | "macOS, Linux, and WSL2. On Windows, run Claude Code in WSL2 to use it" [CC3] |
| Copilot Chat, VS Code | `chat.agent.sandbox.enabled`: "The default is `off`" | macOS 15+, glibc Linux and WSL2, "Windows (Experimental)"; "WSL1 isn't supported" [VS4] |
| Copilot CLI | "Local sandboxing is turned off by default" | "macOS, on Linux, and on recent Windows 11 builds" (Seatbelt, bubblewrap) [GH5]; WSL not stated there |
| Copilot cloud agent | Always on: "ephemeral Linux sandbox that cloud agent provisions for each job" [GH1] | Linux only |
| Codex CLI | On: "The default permissions mode applies sandboxing automatically" [CX9] | macOS Seatbelt; "Linux uses `bwrap` plus `seccomp`"; native Windows; in WSL2 "Codex uses the Linux sandbox implementation" [CX3] |

### 4. Reading secret files

| Harness | Fact |
|---|---|
| Claude Code | "add a `Read` deny rule for its path, such as `Read(./.env)` or `Read(./secrets/**)`". Limit: "In Bash, some commands can still read or change a denied file" [CC2]. |
| Copilot (VS Code, CLI, cloud) | Content exclusion is marked Supported under "Chat and agent support" for all three. It "prevents the agent from accessing excluded files through Copilot tools and checks identifiable file paths in commands… but might not detect indirect file access" [GH6]. It needs Business or Enterprise and is set by repository admins or organisation owners, not by a repo file. |
| Copilot CLI, extra | `read(.env)` is a documented `--deny-tool` pattern [GH9]. Sandbox `deniedPaths` take absolute paths, in user settings only. |
| Codex CLI | Permission profiles: "glob subpaths such as `"**/*.env"` can deny reads with `"deny"`" [CX4]. I read only this reference entry, not an end-to-end example. |

### 5. Skills

| Harness | Project / user folders | Front matter |
|---|---|---|
| Claude Code | `.claude/skills/<name>/SKILL.md` / `~/.claude/skills/<name>/SKILL.md` [CC4]; `.agents/skills` does not appear in that doc | "All fields are optional. Only `description` is recommended" |
| Copilot Chat, VS Code | "Project: `.github/skills/` Personal: `~/.copilot/skills/`" (the table is "not every directory it recognizes") [VS5] | `name` and `description` required; `name` "Must match the parent directory name" |
| Copilot CLI and cloud agent | "`.github/skills`, `.claude/skills`, or `.agents/skills`" / "`~/.copilot/skills` or `~/.agents/skills`" [GH7]; cloud gets personal skills only through dotfiles | `name`, `description` required |
| Codex CLI | "scans `.agents/skills` in every directory from your current working directory up to the repository root"; `$HOME/.agents/skills`; `/etc/codex/skills` [CX5]. `~/.codex/skills` is not listed. | "must include `name` and `description`" |

- **Front matter:** a SKILL.md with a lowercase-hyphen `name` equal to its folder name, plus a `description`, satisfies every harness's documented rules.
- **Folder:** no single project folder is documented for all three. Claude Code documents `.claude/skills`, Codex `.agents/skills`, and Copilot reads both.
- **Codex selection:** "Starting in 0.176.0, the default list includes only names and locations", so Codex picks skills by name unless `omit_skill_descriptions = false`.

### 6. Transcripts on disk

| Harness | Path |
|---|---|
| Claude Code | `~/.claude/projects/<project>/<session>.jsonl`: "Conversation transcript: messages, tool calls, and tool results" [CC5] |
| Copilot Chat, VS Code | Not verified. The docs say only "Data is stored in a local SQLite database" [VS7]. |
| Copilot CLI | `~/.copilot/session-state/<session-id>/events.jsonl`: "Each session directory stores an event log (`events.jsonl`)" [GH4]; index in `~/.copilot/session-store.db` [GH8] |
| Copilot cloud agent | No local file: "On GitHub, session logs show the work and tools used" [GH11]; the sandbox filesystem is discarded. |
| Codex CLI | `$CODEX_HOME/sessions/YYYY/MM/DD/rollout-<timestamp>-<id>.jsonl`, possibly `.jsonl.zst`. Source comment: "Resolve ~/.codex/sessions/YYYY/MM/DD path" [CX8]. The docs name only `~/.codex/history.jsonl` [CX6]. |

### Summary

1. **Shared contract:** one guard script can read JSON on stdin and refuse with exit code 2 plus a reason on stderr; all five surfaces document that as a deny.
2. **Registration:** it needs three places. A `PreToolUse`/`Bash` entry in `.claude/settings.json` covers Claude Code, Copilot CLI and the VS Code Copilot target; `.github/hooks/*.json` covers the cloud agent; `.codex/hooks.json` covers Codex. Copilot CLI then runs both of its copies, so the script must tolerate running twice.
3. **Input and failure differ:** the script must accept both `tool_input.command` and `toolArgs.command`. A crash allows the call in Claude Code and denies it in Copilot; Copilot timeouts allow it; Codex continues on unsupported output.
4. **Trust differs:** Codex needs a trusted project plus re-review whenever the hook definition changes. Copilot needs a trusted folder. Claude Code runs project hooks even in `claude -p` with no trust step.
5. **Everything else stays per-harness:** declarative denies, secret-read rules, sandbox defaults, skills folders and transcript formats.

### Not verified

- The VS Code Copilot-harness transcript path.
- Whether Copilot accepts Claude's nested `hookSpecificOutput` deny; VS Code's migration doc says not to assume it.
- The exact shape of Copilot's `tool_input` for shell calls under PascalCase (documented as `unknown`).
- Whether Copilot reads `permissions.deny` from `.claude/settings.json`; the docs mention only hooks there.
- Copilot CLI sandbox on WSL.
- Whether a project `.codex/config.toml` may define the `.env` deny profile.

### Sources

- **Claude Code** (`https://code.claude.com/docs/en/` + page): CC1 `hooks`, CC2 `permissions`, CC3 `sandboxing`, CC4 `skills`, CC5 `claude-directory`.
- **GitHub** (`https://docs.github.com/en/copilot/` + path):
  - GH1 `reference/hooks-reference`
  - GH2 `concepts/agents/hooks`
  - GH3 `how-tos/copilot-cli/allowing-tools`
  - GH4 `reference/copilot-cli-reference/cli-config-dir-reference`
  - GH5 `concepts/about-cloud-and-local-sandboxes`
  - GH6 `concepts/context/content-exclusion`
  - GH7 `concepts/agents/about-agent-skills`
  - GH8 `concepts/agents/copilot-cli/chronicle`
  - GH9 `reference/copilot-cli-reference/cli-command-reference`
  - GH10 `how-tos/copilot-cli/customize-copilot/use-hooks`
  - GH11 `concepts/agents/cloud-agent/about-cloud-agent`
- **VS Code** (`https://github.com/microsoft/vscode-docs/blob/main/docs/` + path):
  - VS1 `agent-customization/hooks.md`
  - VS2 `enterprise/manage-ai-settings.md`
  - VS3 `agents/run/approvals.md`
  - VS4 `agents/run/agent-sandboxing.md`
  - VS5 `agents/reference/agent-skills-reference.md`
  - VS7 `agents/run/sessions/session-history.md`
- **Codex docs** (`https://developers.openai.com/codex/` + page): CX1 `hooks`, CX2 `rules`, CX3 `agent-approvals-security`, CX4 `config-reference`, CX5 `skills`, CX6 `config-advanced`, CX9 `concepts/sandboxing`.
- **Codex source** (`https://github.com/openai/codex/blob/main/codex-rs/` + path): CX7 `features/src/lib.rs`, CX8 `rollout/src/recorder.rs`.

## Coverage evidence: what projects and studies say about a 95 to 100% floor

The evidence supports a 95% floor on changed lines more than a 95% whole-project floor. Quotes are verbatim from pages and files read that day; counts are from each repository's head on that day.

### 1. Projects that enforce 95% or more

- **SQLite (C), 100% branch and MC/DC, whole core.** "The SQLite core, including the unix VFS, has 100% branch test coverage under TH3 in its default configuration as measured by gcov. Extensions such as FTS3 and RTree are excluded from this analysis." Defensive branches leave the measure through `ALWAYS()`/`NEVER()` macros. Its own verdict: "The level of effort needed to maintain full-coverage testing is probably not cost effective for a typical application." TH3 is proprietary, so the gate itself is not verified. https://www.sqlite.org/testing.html
- **attrs (Python), 100% branch, whole project.** The CI step "Combine coverage & fail if it's <100%." runs `coverage report --fail-under=100`, with `branch = true`. The only exclusion is `exclude_also = ["if PYPY:"]`; there are 0 `pragma: no cover` in `src`. https://github.com/python-attrs/attrs/blob/main/.github/workflows/ci.yml and https://github.com/python-attrs/attrs/blob/main/pyproject.toml
- **urllib3 (Python), 100% line, whole project.** CI runs `uv run -m coverage report --ignore-errors --show-missing --fail-under=100`; I found no `branch` setting. `.coveragerc` excludes by tagged comment (`.* # Defensive:`, `.* # Platform-specific.*`) and also `pass`, `import` and `raise NotImplementedError`. It has 0 `pragma: no cover` and about 20 tagged lines. https://github.com/urllib3/urllib3/blob/main/.github/workflows/ci.yml and https://github.com/urllib3/urllib3/blob/main/.coveragerc
- **trio (Python), 100% branch, project and patch.** `.codecov.yml` sets project `target: 100%` and patch `target: 100%  # require patches to be 100%`. Non-test source has 66 `pragma: no cover` (203 with tests); `exclude_also` adds `"raise NotImplementedError"`, `"@overload"` and `'pass'`. https://github.com/python-trio/trio/blob/main/.codecov.yml
- **Rust, two projects at 100%, whole crate.**
  - rust-asn1 runs `genhtml cargo-test.lcov --fail-under-lines 100` (line coverage); it ignores `/tests/` and dependencies and has no `coverage(off)`. https://github.com/alex/rust-asn1/blob/HEAD/.github/workflows/ci.yml
  - heroku/buildpacks-dotnet runs `cargo llvm-cov report --ignore-filename-regex "main\.rs|layers/.*\.rs" --fail-under-regions 100 --fail-under-lines 100`. https://github.com/heroku/buildpacks-dotnet/blob/main/.github/workflows/ci.yml
- **Go, two projects, whole project via Codecov, no patch rule.**
  - uber-go/zap sets `target: 95%` and ignores `internal/readme/readme.go`. https://github.com/uber-go/zap/blob/master/.codecov.yml
  - uber-go/atomic sets `target: 100` and ignores two generator packages. https://github.com/uber-go/atomic/blob/master/.codecov.yml
- **Not verified or not a gate:**
  - Whether the Codecov statuses for trio and uber-go are required checks: not verified.
  - coverage.py: `tools/metacov.ini` has `branch = true` and many custom pragmas, but I found no `fail_under`.
  - pydantic: no `fail_under` in `pyproject.toml` or `ci.yml`.
  - hypothesis and the Stripe SDKs: not verified.
  - Swift or Shell projects with a gate: not searched.

### 2. What respected sources say about the number

- **Google (2020), per commit versus project:** "While project wide goals above 90% are most likely not worth it, per-commit coverage goals of 99% are reasonable, and 90% is a good lower threshold." https://testing.googleblog.com/2020/08/code-coverage-best-practices.html
- **Google, diminishing returns:** "We should not be obsessing on how to get from 90% code coverage to 95%. The gains of increasing code coverage beyond a certain point are logarithmic." The guideline is "60% as “acceptable”, 75% as “commendable” and 90% as “exemplary.”" (same URL)
- **Google, in favour of gating:** "We should gate deployments that do not meet our code coverage standards." (same URL)
- **Fowler:** "I would expect a coverage percentage in the upper 80s or 90s. I would be suspicious of anything like 100%"; "high coverage numbers are too easy to reach with low quality testing." https://martinfowler.com/bliki/TestCoverage.html
- **SonarQube default gate:** "New code test coverage is greater than or equal to 80.0%"; "conditions on duplication and coverage are ignored until the number of new lines is at least 20." https://docs.sonarsource.com/sonarqube-server/2025.4/quality-standards-administration/managing-quality-gates/introduction-to-quality-gates
- **Codecov project status:** "`auto` will use the coverage from the base commit (pull request base or parent commit) coverage to compare against. This is the default." https://docs.codecov.com/docs/commit-status
- **Codecov patch status:** it "only measures lines adjusted in the pull request or single commit". The example shows `target: auto`, `threshold: 0%`; an explicit statement of the patch default is not verified. (same URL)

### 3. AI agents and coverage targets

- **Against (study of 33,596 agent pull requests, June 2026):** "80.2% of test patches contain weak or no explicit oracle signals"; "Test files lacking explicit assertions execute code without verifying behavior". https://arxiv.org/abs/2606.18168
- **Against (TestSuiteBench, October 2026):** frontier agents end up "achieving mutation scores below 60\%, despite their suites being largely valid". https://arxiv.org/abs/2610.13065
- **Mixed (July 2026):** "Agents include test changes in only 49.6% of PRs that change code under test files." The authors recommend "coverage feedback loops for coding agents", but did not measure a gate. https://arxiv.org/abs/2607.18057
- **For (engineering post, December 2025):** "We require 100% code coverage"; "At 95% coverage, you’re still making decisions about what’s “important enough” to test."; "The coverage report becomes a simple todo list of tests you still need to write." Its caveat: "isn’t strictly about bug prevention". This is a practitioner claim with no measurement. https://bits.logic.inc/p/ai-is-forcing-us-to-write-good-code
- **No measured effect found:** I found no study measuring whether a coverage gate improves agent-written code.
- **Mutation testing as the complement (Go, gremlins):** "Coding agents write tests quickly, and the tests they write compile, pass and push coverage up. None of that shows whether a test would fail if the code were wrong." https://github.com/go-gremlins/gremlins/blob/main/README.md
- **Mutation testing cost, by tool:**
  - cargo-mutants (Rust): build and test "are done once per viable mutant". https://mutants.rs/performance.html
  - cargo-mutants `--in-diff`: "can give much faster feedback on pull requests, but can miss some problems". https://mutants.rs/pr-diff.html
  - Stryker: "However, mutation testing still takes time." https://stryker-mutator.io/docs/stryker-js/incremental/
  - mutmut (Python): "Remembers work that has been done, so you can work incrementally". https://github.com/boxed/mutmut/blob/main/README.rst
  - Swift: muter, "Automated mutation testing for Swift", last pushed 2026-12-03. https://github.com/muter-mutation-testing/muter
  - Shell: none found; not verified.

### 4. Patch floor, project floor, ratchet

- **Google names both axes:** "gate on coverage for all code vs gate on coverage to new code only; gate on a specific hard-coded code coverage number vs gate on delta from prior version". (Google URL above)
- **Patch floor tools:** Codecov patch status, SonarQube new code, and diff-cover ("Automatically find diff lines that need test coverage.", `diff-cover coverage.xml --fail-under=80`). https://github.com/Bachmann1234/diff_cover/blob/main/README.rst
- **Whole-project floor tools:**
  - `coverage report --fail-under` (Python).
  - cargo-llvm-cov `--fail-under-lines` and `--fail-under-regions` (Rust). https://github.com/taiki-e/cargo-llvm-cov/blob/main/README.md
  - covdefaults ships `fail_under = 100`. https://github.com/asottile/covdefaults/blob/main/README.md
- **Ratchet implementations:**
  - Codecov `target: auto` compares with the base commit.
  - Vitest `coverage.thresholds.autoUpdate` (JavaScript only): "Update all threshold values `lines`, `functions`, `branches` and `statements` to configuration file when current coverage is better than the configured thresholds." https://vitest.dev/config/coverage
  - go-test-coverage has a `diff` threshold against the base branch, "preventing regressions in test coverage over time". https://github.com/vladopajic/go-test-coverage/blob/main/README.md
  - A built-in ratchet for Rust, Python, Swift or Shell: none found; not verified.

### Summary

1. A 95% floor on changed lines buys tested changes on any codebase, old or new, and sits inside Google's 90-99% per-commit range.
2. It costs noise on small diffs (one missed line in ten is 90%, which is why SonarQube ignores under 20 lines) and is blind to deleted tests and old untested code.
3. A 95% whole-project floor buys protection against erosion; at exactly 100% it also removes the "was that line mine?" ambiguity, which the Logic post argues is what helps agents.
4. It costs what Google calls "most likely not worth it" above 90% and SQLite calls "not cost effective for a typical application"; it blocks adoption on existing projects unless paired with a ratchet.
5. Honest projects exclude narrowly and by name: defensive and platform-specific branches, type-checking stubs, generated code and entry points, all countable in one config file.
6. Coverage shows execution, not checking: the 2026 studies report weak assertions and low mutation scores in agent-written tests, so a gate needs mutation testing on changed code alongside it.

## Coverage measured on baseline

- Coverage of baseline's last 13 Python changes, percent of changed lines run, with whether the unrun lines were real behavior: 32.3 no, 90.0 yes, 91.1 yes, 94.6 no, 95.4 yes, 96.8 yes, 98.4 no, and six at 100. A 95% floor refuses 4 of 13 and catches 2 of the 4 real gaps; 97% refuses 6 and catches 4 of 4; 100% refuses 7. A whole-project floor of 95% needs 99 more lines covered, and 100% needs 190.

## The outside look: 13 layers of practice in popular projects, read on Dec 15

A look that does not lean on today's baseline.
This is what was proposed on Dec 15. Where it differs from [standard.md](standard.md), the standard is current.
Method: notes from an earlier survey of 90 projects with three deep studies, plus six host reads and five README reads done on Dec 15.

| Layer | What popular, credible projects do | Verdict | What dod does |
|---|---|---|---|
| The written standard | OpenSSF's security baseline lists 63 requirements in 3 levels, each with an ID. agentready lists 30 attributes in 4 tiers. Neither covers tests, limits and agents together. | adapt | One list of its own. Each control cites the outside ID behind it, and results are levels, never a score. |
| The checker and its report | agentready and Scorecard score a different list. Minder and CLOMonitor need a server. exadel's assessment and shipshape are prompts an agent runs, so two runs can differ. | build | A small program, because a gate must answer the same way twice. It borrows four results: pass, fail, does not apply, not run. It adds stated, for a line only an agent wrote. |
| Lint, format and types | Every language has maintained tools of its own. hk carries 204 ready steps, and megalinter covers 67 languages. | adopt | dod runs each language's own formatter, linter and type checker. It writes none. |
| Known findings that may only shrink | PHPStan's baseline file, ESLint's suppressions file and golangci-lint's new-from-merge-base do this. SonarQube judges new code only. | adopt | The tool's own list where it has one. dod keeps no list of its own, and judges only the changed lines. |
| Secrets | gitleaks ships 222 rules, and betterleaks continues it. GitHub blocks pushes of known token formats to public projects for free. | adopt | A dedicated scanner, as answered in question 10. It replaces an earlier choice against a second one. |
| Coverage of a change | diff_cover refuses a change under a set percent of its lines. SonarQube asks 80% on new code. Google calls 90% per commit a good lower threshold. | adopt | The same method at 95%. Each language's own tool writes the coverage file. |
| Dependencies and workflows | osv-scanner reads lockfiles against the OSV database, and zizmor audits workflow files. Scorecard rates both checks high or critical. | adopt | osv-scanner and zizmor, chosen earlier. |
| Host settings | Git's own FAQ says only the server is a safe place for policy. GitHub rulesets are free on public projects. Bitbucket blocks a merge only on paid plans. | adopt | The host's own rules where the plan has them. The report says where the local gate is the only line. |
| Agent instructions | AGENTS.md is the shared convention, read by Codex and Copilot. The vision skill drafts a vision from merged work. agnix lints agent files with 788 rules. | adopt | AGENTS.md, the vision skill as the owner ruled, and the budget from [Your AGENTS.md is a neural net](https://blog.kunchenguid.com/p/your-agentsmd-is-a-neural-net). |
| How the agent works | superpowers has 338,162 stars and spec-kit 155,619. Both are methods in words, with no program check. Both demand a failing test first. | adapt | Four lines in the skill: a failing test first, evidence before done, a root cause before a fix, and a lesson becomes a check before a written rule. |
| Agent guard | cc-safety-net parses commands for 16 agent programs. It refuses destructive commands and secret reads, and needs Node 22. | adapt | One guard for the three agents. It uses cc-safety-net where installed, and adds who may push. |
| Fixing the gaps | exadel's assessment hands over a ranked backlog with evidence on every line. megalinter's skills offer three answers: fix, accept as debt, or report. | adapt | A hand-over of ordered fixes, a done-when check and a never list. |
| Installing and updating | Skills ship in the Agent Skills format through the skills installer, which has 43,743 stars. hk and prek register one hook per computer on Git 2.54. | adopt | The skill in the Agent Skills format, and one hook per computer. Tool pins live in each project, as answered in question 12. |

Verdicts: adopt 8, adapt 4, build 1.

### The closest projects to the idea

| Project | Stars, licence | What it is | Why not adopt it whole | What to take |
|---|---|---|---|---|
| ambient-code/agentready | 158, MIT | Scores a repository on 30 attributes for agent readiness, and can write missing files. | It scores, so a project can pass with a core check failing. It knows GitHub and GitLab only. | Tiers, and one page per control with a measurable pass line. |
| exadel-inc/agentic-readiness-assessment | 25, Apache-2.0 | An agent skill that audits a repository in 14 areas and writes one report with a ranked fix backlog. | An agent runs it, so two runs can differ. It reports and never gates. | Gates above the score, and its rule that a command not run is only a claim. |
| dcotelo/shipshape | 0, Apache-2.0 | An agent prompt that audits or sets up a repository against OpenSSF's baseline, with house rules kept in YAML. | No stars and one author. It is a prompt, not a program. | Policy kept as data, a pinned standard version, and not run is never pass. |
| LeeYudok/agents-scaffold | 42, MIT | One command installs a rule file, skills, hooks and a commit gate. | It copies 60 to 190 files into each project and has no report. | Nothing. It shows that others want this shape. |
| oxsecurity/megalinter | 2,677, AGPL-3.0 | Runs linters for 67 languages, with scanners, a count that may only fall, and agent skills. | Docker by default, and its licence forbids copying into an MIT project. It has no tests, coverage or report per control. | Security findings are never accepted as debt. |
| ossf/scorecard | 5,925, Apache-2.0 | 20 security checks, each with a risk level. | Public GitHub and GitLab projects only, and it gives a score. | Its branch protection tiers, and its free action on public projects. |
| mindersec/minder | 447, Apache-2.0 | A platform that enrolls repositories and holds them to a profile, by alert or by fix. | It needs a server or its hosted service. | Each rule is set to alert only or to fix. |
| qltysh/qlty | 3,247, BSL 1.1 | One command for linting, new findings only, secrets, and total and changed-line coverage. | Its own licence says it is not open source. | Nothing copied. It shows the one-command shape works. |
| kunchenguid/no-mistakes | 9,405, MIT | A pipeline before the push: AI review, tests, lint, documents, pull request and CI. | It starts a model, and dod calls none. | No file, as answered in question 5. A project may still use it. |

### Where today's baseline loses to an existing tool

| Part | Today's baseline | The existing tool |
|---|---|---|
| Secret scanner | 8 secret formats | gitleaks ships 222 rules and scans every pushed commit |
| Agent guard | one deny rule on a personal project | cc-safety-net parses commands for 16 agent programs |
| Proof of a passed gate | a record on one computer | a check the host can require before a merge. On a private project the record is kept, as answered in question 16 |
| Installer | 478 lines across four schedulers | a pinned release, and one hook per computer on Git 2.54 |
| Windows | needs a Python that Git Bash can find, with 3 open defects | hk, prek, lefthook and both scanners ship Windows programs |
| Test picker | matches tests by file name | pytest-testmon and vitest follow imports or coverage |

### Read first-hand on Dec 15

- kunchenguid/vision: an Agent Skill. "The vision goes in VISION.md when your repo already has one. Otherwise it goes in a Vision section of STRATEGY.md". It reads merged pull requests, or the commit history without them. "If your history is unreadable, the skill refuses rather than inventing your values". Its review board runs on lavish-axi.
- exadel-inc/agentic-readiness-assessment (25 stars, Apache-2.0): 14 areas, at most 105 points. "Three gates sit above the score ... a high average can never hide a failed gate". "A command that was not executed is a claim". It writes one report with a ranked backlog and evidence.
- dcotelo/shipshape (0 stars, Apache-2.0): an agent prompt that audits against the OpenSSF security baseline, with policy in standard.yml. Results are pass, fail, n/a and not_run. "A missing scanner is not_run, never pass".
- mindersec/minder (447 stars, Apache-2.0): a platform with profiles that alert or remediate. It needs a server or a hosted instance.
- cncf/clomonitor (152 stars) and scientific-python/repo-review (94 stars, BSD-3): a hosted checker and a framework for checks with plugins.
- kunchenguid/no-mistakes (9,405 stars, MIT): a gate reached with a git push to its own remote, which starts a model.

### A trial of scanners on Dec 14

On nine existing projects: osv-scanner found 5 known vulnerabilities, zizmor 44 workflow findings, gitleaks 49 hits with none real, betterleaks hits in the same files with none real, and baseline's own scan 0 on all nine.
baseline's scanner knew 8 of the 23 secret formats checked. Trivy was left out after a malicious release.

### On eight kinds of check

- The Practical Test Pyramid, Ham Vocke, on martinfowler.com, 26 February 2018. Its layers: unit, integration, contract, UI, end-to-end and acceptance tests. On names: "Some call them integration tests, some refer to them as component tests, some prefer the term service test" and the community "hasn't managed to settle on well-defined terms around testing". Its shape: "Write lots of small and fast unit tests. Write some more coarse-grained tests and very few high-level tests that test your application from end to end."
- Host records read on Dec 15, stars and licence: bufbuild/buf 11,563, Apache-2.0; github/codeql 10,499, MIT for the queries; bridgecrewio/checkov 9,225, Apache-2.0; schemathesis/schemathesis 3,900, MIT; open-policy-agent/conftest 3,319; pact-foundation/pact-js 1,827; obi1kenobi/cargo-semver-checks 1,714, Apache-2.0; oasdiff/oasdiff 1,516, Apache-2.0.
- From the earlier notes: Google suggests about 80% unit, 15% integration and 5% end-to-end tests; Scorecard rates its SAST check medium; the OpenSSF baseline asks for static security analysis at level 3 (OSPS-VM-06.02); the CodeQL program is licensed for open source codebases only unless paid, and reads no Shell.
- Not done: none of these tools was run, and no projects were searched for infrastructure files.

### On who installs the tools and holds their versions (question 12)

- mise, lock file page: mise.lock "records the exact versions that the requests in mise.toml resolved to, with download URLs and checksums where the backend provides them. Commit it next to mise.toml so every machine and CI job installs the same tools." Also: "mise install --locked fails instead of resolving a version when the lockfile has no matching entry", and "mise upgrade --pr upgrades the project's tools and opens a GitHub pull request with the result", marked experimental.
- mise, install page: release builds exist for windows-x64 and windows-arm64, and "The PowerShell script is the recommended method on Windows". Git Bash is not named there.
- Host records: jdx/mise 37,074 stars, MIT, with 7,003 contributions by its first author and 669 by the next person; pre-commit/pre-commit 15,734 stars, MIT; aquaproj/aqua 1,913 stars.
- pre-commit, front page: "pre-commit manages the installation and execution of any hook written in any language", each hook pinned by a rev.
- ruff, versioning page: a minor version increases when "The behavior of a stable rule is changed" or "Stable rules are added to the default set".
- OpenSSF Scorecard, check list, Pinned-Dependencies, risk medium: pins "ensure that checking and deployment are all done with the same software, reducing deployment risks, simplifying debugging, and enabling reproducibility", and help when "a later version is released that is compromised". It also warns that "pinning dependencies can inhibit software updates" and advises automated update tools.
- Renovate, mise manager page: "Renovate supports updating mise-en-place dependencies" and "Renovate supports mise lock files (mise.lock)".
- hk, getting started page: "hk init --mise" merges hk and linter tool entries into an existing mise.toml.
- Not done: none of these tools was run. mise was not tried in Git Bash or on a locked-down computer. How a Swift app's toolchain is pinned was not read. golangci-lint's install page did not render as text.

### On whether the program writes files (question 13)

- copier, updating page: an update needs that "The template is versioned with Git (with tags)", "The destination folder is versioned with Git" and "The destination folder includes a valid .copier-answers.yml". Conflicts: "--conflict inline (default): Updates the file with conflict markers", and "If the update results in conflicts, you should review those manually".
- copier, comparisons page: template updates are marked yes for Copier and no for Cookiecutter and Yeoman.
- Host records: copier-org/copier 3,786 stars, MIT; cookiecutter/cookiecutter 25,201 stars, BSD-3-Clause; ambient-code/agentready 158 stars, MIT.
- ruff, linter page: "Ruff labels fixes as "safe" and "unsafe". The meaning and intent of your code will be retained when applying safe fixes, but the meaning could change when applying unsafe fixes." and "Ruff only applies safe fixes by default."
- agentready, README: it assesses and reports, with "Actionable Remediation: Specific tools, commands, and examples to improve each attribute". Its README names no command that writes a project's files.
- Not done: none of these tools was run, and copier was not tried on an existing project. Minder's page on remediation did not load.

### On tests and merging

- Software Engineering at Google, chapter 14, kinds of larger test: functional testing of one or more interacting binaries; browser and device testing; performance, load and stress testing; deployment configuration testing; exploratory testing; A/B diff regression testing; user acceptance testing; probers and canary analysis; disaster recovery and chaos engineering; user evaluation. "At Google, configuration changes are the number one reason for our major outages." On a configuration test: "If the SUT starts successfully, the test passes. If not, the test fails."
- The same book, chapter 11: about 80% unit tests, 15% integration tests and 5% end-to-end tests. On coverage floors: "instead of treating 80% like a floor, engineers treat it like a ceiling".
- OpenSSF Best Practices badge, silver: "The project MUST add regression tests to an automated test suite for at least 50% of the bugs fixed within the last six months", 80% statement coverage, and a dynamic tool for languages without memory safety. Gold: 90% statement and 80% branch coverage.
- OSPS-QA-06: "The project MUST use at least one automated test suite".
- SQLite, How SQLite Is Tested: out-of-memory, I/O error, crash, fuzz, boundary value, regression, MC/DC, mutation and soak tests. Its test code is 590 times the size of its product code.
- Go: native fuzzing since Go 1.18, the race detector as go test -race, and -shuffle, which is off by default. Rust runs tests in parallel by default. Hypothesis: property-based tests for Python. Scorecard rates its Fuzzing check medium.
- GitHub, About protected branches: without the up-to-date rule, "Status checks may fail after you merge your branch if there are incompatible changes with the base branch." Protected branches need a public repository on the free plan. Merge queues need a repository owned by an organization.
- GitHub refuses a merge rule on a private repository on the free plan: "Upgrade to GitHub Pro or make this repository public to enable this feature." Neither baseline nor roj had an active rule or a required check on main on Dec 16.
- diff_cover's README: diff-quality judges lint findings on changed lines only, for pycodestyle, pyflakes, flake8, pylint, checkstyle, ruff and clang. The other linters need an adapter.
- baseline's history on main: 26 commits named fix change code, and all 26 also change a file under tests/.
- TLC 2.19 (tla2tools 1.7.4) ran the three models. Version 1.8.0 was hours old that day, so it was not used.
- EveryInc/compound-engineering-plugin, skill ce-compound: it captures a lesson "in its cheapest durable form, a test or lint rule, a coding standard, or a repo learning". That backs guidance line A4.
- A review on Dec 15 found both ways to read settings in use: some tools read them from the default branch, and others from the change. The settings model shows that each way alone breaks one promise, and that the stricter of both keeps both.
- Not done: no merge rule was set or tested on GitHub, diff_cover was not run, and AWS's article on formal methods did not load.

### Not verified

- Nothing was run in Copilot or Codex. The vision skill was not run.
- cc-safety-net's handling of a skipped push hook, and GitHub rulesets on the owner's plan, were not tested.
- hk, megalinter, agentready, Scorecard and cc-safety-net were not read again on Dec 15: their facts come from the earlier research notes.
- Star counts are as read on Dec 15 and move daily.

### Names checked on Dec 16 for the new project

87 names were checked on PyPI, npm, crates.io and Homebrew (formulas and casks). Those kept, and those that came close, were searched on GitHub by repository name.

- Free on every index: guildmark, codeworthy, levelset, trueup, uptospec, trysquare, holdtrue, roadworthy, goodstanding, wellbuilt, measureup, mergeworthy.
- guildmark: 29 repositories hold the word, none of the same kind. The closest by name is a B2B IT asset marketplace's website.
- codeworthy: 5 repositories, none with a description of a similar tool.
- levelset: 241 repositories, mostly the level set method in image segmentation.
- trueup: vismek-solutions/trueup, 1 star, Apache-2.0, pushed Dec 12: "Checks that a TypeScript codebase still has the shape you meant it to have, and blocks an edit that would change it".
- plumbline: nickyfactz/plumbline, 30 stars, MIT, a workflow plugin for Codex and Claude Code. Taken on PyPI, npm and crates.io.
- hallmark: Nutlope/hallmark, 70,736 stars, a design skill for coding agents.
- uptocode: a PyPI package of July 2026, "Evidence-backed architecture-quality analysis for Python agent applications".
- groundrules, houserules, trysquare, holdtrue, shipworthy, roadworthy: each has a small project that guides or checks coding agents.
- Not done: no trademark search and no domain search.
- codeworthy was picked on Dec 16 and renamed dod on Dec 20, 2026. The name codeworthy is also a GitHub account, which does not affect a repository under another account.

### Names checked on Dec 20 for the rename

The owner asked for a three-letter name with a meaning behind it. The shortlist was qed, dod, aye, mot and ump. The owner chose dod, short for definition of done. It matches the done-when check each fix carries in the hand-over, and it is the easiest of the five to type.

- dod on other indexes: npm has a command-line tool of 2024 with that name, and PyPI has a library of 2020. crates.io, Homebrew and Linux package lists have none.
- dod on GitHub: a web framework with 186 stars. None of the repositories checked is a code-quality or agent tool.
- Search results mix the name with the US Department of Defense.
- Every three-letter name is taken on npm, so a package published there would need a longer name.
- Not done: no trademark search and no domain search.

### On private projects (question 16)

- GitHub, About rulesets: "Rulesets are available in public repositories with GitHub Free and GitHub Free for organizations, and in public and private repositories with GitHub Pro, GitHub Team, and GitHub Enterprise Cloud."
- GitHub, GitHub's plans: Pro adds protected branches in private repositories, and includes 18 USD of compute usage a month against 12 USD on Free.
- GitHub, Actions billing: Linux 2-core 0.006 USD a minute, Windows 0.010, macOS 0.062. Standard runners in public repositories and self-hosted runners are free.
- The price of GitHub Pro, 4 USD a month, comes from third-party price guides. GitHub's own pricing page shows Free, Team and Enterprise only.
- Not done: no plan was changed, no rule was set on a private repository, and no self-hosted runner was tried.

### On what a pack may hold (question 17)

- Renovate, shareable config presets: "Shareable config presets must use the JSON, JSONC or JSON5 formats, other formats are not supported."
- ESLint, share configurations: "Shareable configs are simply npm packages that export a configuration object or array." A plug-in is a separate thing there, and brings rules as code.
- pre-commit, front page: it "manages the installation and execution of any hook written in any language". A shared repository lists its hooks, each with a command.
- repo-review, plugins page: a plug-in names Python entry points for its fixtures, checks and families.
- golangci-lint, module plugin system: golangci-lint custom builds the plug-in in, and "Run the resulting custom binary of golangci-lint".
- Not done: no pack was written or tried. What a pack holds comes from today's baseline rules and the answer to question 1.
- Read after plug-ins were chosen. Terraform: plug-ins "are executed as a separate process and communicate with the main Terraform binary over an RPC interface". golangci-lint's Go plug-ins are loaded into the program, and all shared libraries "MUST be set to the same version as golangci-lint".

### On where a report lives (question 18)

- GitHub, workflow commands: job summaries "are shown on the workflow run summary page", so a reader "doesn't need to go into the logs". Each step may add up to 1 MiB, and summaries mask secrets.
- agentready, README: it writes .agentready/report-latest.html and .agentready/report-latest.md into the project, and the folder can be changed.
- exadel-inc/agentic-readiness-assessment, README: "It writes exactly one file: reports/agentic-readiness.md".
- OpenSSF Scorecard's action, README: it can publish each result to a service, which feeds a badge, a REST API and GitHub's code scanning page.
- Today's baseline prints its compliance report and keeps none. Its fleet command checks a list of projects again each time.
- Not done: none of these was run, and roj's ledger was not read for a place to keep reports.

### On a PRD, an architecture file and a decision log (question 19)

- OpenSSF security baseline, OSPS-SA-01.01, levels 2 and 3: "When the project has made a release, the project documentation MUST include design documentation demonstrating all actions and actors within the system."
- OpenSSF badge, silver: "The project MUST include documentation of the architecture (aka high-level design)", and a documented roadmap for at least the next year.
- agentready, attributes page: Architecture Decision Records are tier 3 with a weight of 1%. "Without ADRs, agents confidently suggest changes that were already tried and rejected."
- Michael Nygard, 2011: "Large documents are never kept up to date. Small, modular documents have at least a chance at being updated."
- matklad, ARCHITECTURE.md: for projects "in the range of 10k-200k lines of code". "Keep it short", and "revisit it a couple of times a year".
- None of OpenSSF's security baseline (all levels), its badge criteria (all three levels), agentready's attributes or exadel's README names a PRD. I searched those pages for the word and for "product requirement".
- roj's public repo, commits from Dec 12 to 15: 10 touch crates/, 3 touch docs/prd.md, 5 touch docs/architecture.md and 5 touch docs/adr/. The PRD and the architecture file are dated Dec 11 and still say "Nothing is built." docs/adr/ holds records 0001 to 0036.
- Not done: no other project's documents were compared with its code, so roj is one example.

### On .no-mistakes.yaml (question 5)

- no-mistakes, README: "Push to no-mistakes instead of origin", and it "runs an AI-driven validation pipeline, forwards the branch to the configured push target only after every check passes". Its steps are review, test, docs, lint, push, PR and CI, and "every gate requires a runnable configured pipeline agent".
- roj's .no-mistakes.yaml, 295 bytes: every auto-fix count is 0. Its lint command and its extra gate call today's baseline.
- OpenSSF security baseline, OSPS-QA-07.01, level 3: "at least one non-author human approval of the changes before merging". Scorecard, Code-Review: risk High.
- Not done: no run of no-mistakes was compared with another review for what it finds.

## Testing layers for coding agents: the article, porism and the surveyed projects, read on Dec 18

Why it was read: the owner asked what tests every project should have. On Dec 19, 2026 the owner chose a fixed rule of all six layers, which changes questions 11 and 3 of [idea.md](idea.md) and adds T13 to T15, G3 and G4 to [standard.md](standard.md). Star counts are GitHub's on Dec 18 and move daily. This section keeps what was read, and what was not.

### The article

"Testing for coding agents", Addy Osmani, https://x.com/addyosmani/status/2133821323004760171, Dec 18, 2026. About 2,500 words and eight pictures, read in full without a sign-in.

- Claim: the best way to improve an agent's work is to give it a way to check that work, and the quality of the suite decides how much can be handed over.
- Five needs of a check: one step with no manual login or service; a clear pass or fail; useful words on failure; deterministic; fast enough to run many times. Four map to controls T1, T9, F7, T3, T4 and T5. The third, useful failure words, no program can judge without a model, so it stays guidance.
- Six layers: types, lint and build; unit; integration on real services; end-to-end, one per critical journey, with the contract "don't change the test, just make this pass"; property-based tests; TLA+ specs, "probably not necessary for most apps", only where several things touch the same state and a mistake is costly.
- Its end-to-end steps end with two hooks: one stops the agent changing tests without asking, one runs the test command when a turn ends. The first covers only the agent's editing tools, so the suite must also run in CI. G3 and G4 take these.
- What a suite cannot do: say whether a feature is worth building, looks right, stays maintainable or is secure.

### porism

https://github.com/yusuftayman/porism, MIT, JavaScript. Created Dec 18, 2026, one commit, 3 stars. Its README says its workflows "have not yet run with real agents end to end", so it is an idea to learn from, not a tool to depend on. README, method, contract, the shop example and its scripts were read. None of it was run.

| Idea | Taken? | Why |
|---|---|---|
| Each model run has a declared verdict (`must-hold`, `current`, `negative-control`, `goal`), and a script fails on another verdict | Yes, T14 | Checkable by exit status |
| Each property has a negative control the checker must reject | Yes, T14 | The article's advice: a model that never fails proves nothing |
| A known violation runs as an expected failure | Yes, T2 | Passes while the bug is there, fails the day it is fixed |
| Each rule names the test that pins it | In the skill only | The owner chose the fixed rule, so the standard does not check it |
| A rule table with rows on both sides of every limit | In the skill | The article's "$100 and $101" as a habit |
| A change to code a model owns must change the model | Later | Adds a program job |
| Sealed hashes and committed results; Lean 4 proofs; workflows of up to 10 agents | No | dod keeps no result in the project and adds no second toolchain. porism's own claim is about 100 M subagent tokens for 75 components, and more than 5 agents at once needs the owner's yes |

### The surveyed projects

More than 80 repositories were looked at; the files read are listed under Read in part. What each gave, by kind.

- **Specs and test IDs.** github/spec-kit (156,193 stars), Fission-AI/OpenSpec (77,386), bmad-code-org/BMAD-METHOD (56,993) and duckduckgo/apple-browsers (287): none proves with a program that an ID has a passing test. spec-kit calls tests "OPTIONAL", OpenSpec validates the spec's shape only, BMAD's mapping is written by a model, and apple-browsers lists tests and not journeys. No project does this mapping, so the fixed rule does not need it; a list could be added later.
- **Runner reports.** Playwright (102,849) writes JSON with each test's tags and status; Maestro (16,770) JUnit with `junitId`; Xcode's `xcresulttool` JSON with names, tags and counts of skipped and expected failures; nextest (3,465) JUnit with `--no-tests=fail` and `flaky-result = "fail"`; pytest (14,914) JUnit with `xfail_strict`. This is what lets a program read "at least one test passed" for each layer.
- **End-to-end that does not flake.** Playwright's `forbidOnly`, `failOnFlakyTests`, retries at 0 and one `webServer` command; mskelton/eslint-plugin-playwright (401) rules such as `no-wait-for-timeout` and `no-focused-test`; testing-library (3,350) queries by role; firefox-ios (13,087) seeded state through launch arguments; jj (32,945), uv (93,439) and cargo (15,944) with a cleared environment, a fake home, a fixed seed and no network; ripgrep (71,115) naming regression tests after the issue; insta (3,005) never rewriting snapshots in CI; swift-testing (2,182) `.disabled("reason")` and `withKnownIssue`.
- **Integration on real services.** testcontainers-rs (1,161), sqlx (17,886) a fresh database per test, vapor (26,229) migrating before and reverting after, docker/compose (39,340) `up --wait`. stripe-mock (1,669) says it is "meant for basic sanity checks". localstack (65,077) and minio (61,217) are archived, so a standard names no stand-in service.
- **Property tests.** proptest (2,332) saves failures to a committed folder and replays them first (T13); Hypothesis (9,425) has a CI profile with no randomness; fast-check (5,451) replays by seed and path; black (42,329) checks two properties on every run; tigerbeetle (17,636) replays by seed and commit and has one fuzzer that fails on purpose. Scorecard (5,942) finds fuzzing by library name and misses Hypothesis and proptest, so the program reads the runner's report instead. typelift/SwiftCheck (1,428) has had no release since March 2019, and no credible Swift property-testing library was found.
- **Models.** tlaplus/Examples (1,656) keeps a manifest of each run's expected result and CI fails on any other (T14); tlaplus/tlaplus (3,441) ships TLC as one 4.5 MB Java file whose exit status separates success, safety failure and liveness failure; p-org/P (3,781) passes only when exactly three planted-bug cases fail; etcd (52,759) keeps a ledger of past bugs with a command that must still reproduce each; stateright (2,205), loom (2,916) and shuttle (1,161) check models inside Rust's own runner; Specular (918) has agents write TLA+ from code; quint (2,394) needs Node; microsoft/CCF (885) deleted its TLA+ specs on Nov 5, 2026 for models an agent writes in Lean. The tool is not settled, so T14 names none and reads each run's declared verdict.
- **Guarding tests.** Claude Code, OpenAI Codex (139,070) and GitHub Copilot CLI (11,595) all have a hook that can refuse an edit and one that can force another turn at turn end. Claude Code's guide says the agent "can still change the protected files with shell commands", so a hook is early warning, not proof. GitHub's documentation says "Pull request authors cannot approve their own pull requests", so a code-owner rule does not suit an owner whose agents open pull requests in the owner's name. nizos/tdd-guard (2,411) uses a model to judge, so it does not fit.
- **Proving a test can fail.** SWE-bench (6,349) counts a fix only when the tests that failed before now pass (T15); cargo-mutants (1,447) runs on changed lines with an exit status per outcome (T8); Google's testing blog of April 2021 shows mutants on changed and covered lines. No popular tool was found that runs a change's tests against main's code; it is a short script.
- **Agent skills.** obra/superpowers (340,403) "Verify RED - Watch It Fail. MANDATORY"; mattpocock/skills (351,975) names tests that repeat the code and mocks that drift; addyosmani/agent-skills (125,636) reproduce a bug with a failing test first; anthropics/skills (209,460) tells the agent to wait for `networkidle`, which the Playwright lint rule bans. Advice in a skill can be wrong or skipped, which is the vision's reason to hold a rule in a program.

### Read in part

Models: tlaplus/Examples, tlaplus/tlaplus, microsoft/CCF, etcd-io/raft and etcd, mongodb/mongo, quint, apalache, P, fizzbee, Specular, tlaplus/AgentSkills, loom, shuttle, stateright, turmoil, madsim, tigerbeetle, foundationdb, jepsen. Property tests: fast-check, jest, Hypothesis, black, proptest, nom, quickcheck, cargo-fuzz, SwiftCheck, swift-testing, Scorecard. End-to-end: Playwright, eslint-plugin-playwright, Cypress and testing-library documentation, firefox-ios, apple-browsers, Maestro documentation, swift-snapshot-testing, Detox, Xcode's own help for `xcodebuild` and `xcresulttool`. Command-line tools: assert_cmd, snapbox, insta, cargo, ripgrep, jj, uv, nextest. Integration: testcontainers-rs, sqlx, compose, vapor, hummingbird examples, pglite, neondatabase/create-branch-action, localstack, stripe-mock, Apple's StoreKitTest documentation. Lists and specs: pytest, cucumber-js, spec-kit, OpenSpec, BMAD. Guards: the hooks documentation of Claude Code, Codex and Copilot, GitHub's documentation on code owners and rulesets, cc-safety-net, tdd-guard. Proving a test can fail: SWE-bench's `grading.py`, cargo-mutants, stryker-js, muter, Google's blog. Skills: addyosmani/agent-skills, superpowers, anthropics/skills, mattpocock/skills, and chapter 11 of "Software Engineering at Google". Stars, licence and last push came from GitHub's API on Dec 18, 2026.

### Pilot repository, read only

roj was searched on its main branch on Dec 18. It lacks an integration layer of its own, property tests and a model, so it does not yet have all six layers. Nothing in it was changed or run. Swift joins next. The pilot order changed on Dec 20, 2026: PraiseLineup is piloted first and roj follows it. On Dec 21, 2026 the owner said the first pilot project may still change. On Dec 22, 2026 the owner chose roj as the first pilot, and PraiseLineup follows with Swift, after the first version. On Dec 25, 2026 the six layers were tried on roj by hand, as the [layers trial](prototype/layers/README.md) records. It has had models since Dec 19, and it still lacks property tests and an integration layer of its own.

### Not verified

- No test, model or tool was run, in any project. Every count for roj is a search count, and the line between shared state and plain logic is a reader's judgment.
- porism's own claims: its cost figure and what its workflows find.
- The AWS and MongoDB papers on formal methods. Their pages refused the read, so nothing here rests on them.
- That Swift Testing's tags reach Xcode's result file in practice. The file's schema has the field, and no test was run.
- That no tool exists to run a change's tests against main's code. The search was not exhaustive.
- The exact setting that requires a code owner's review in a GitHub ruleset, and whether path rules need a paid plan.
- [NEEDS CLARIFICATION] The property-testing tool for Swift, and how the model checker is pinned. The research does not settle them. Where the end-to-end and model layers run was open here too, until the owner answered on Dec 21, 2026 that each project's owner decides.

## Read for the owner's answers of Dec 22, 2026

Read on Dec 21 and 22, 2026, for the twelve questions of the [product requirements](PRD.md) and for the pre-production list of tests. Each line says what a project's own documents or source say. Nothing was run, except the small diff-cover trial in the [coverage notes](prototype/coverage/README.md).

### On when a new check may refuse (question 21)

- [Kubernetes](https://github.com/kubernetes/sig-release/blob/master/release-blocking-jobs.md) lets a new job block a release only after a week of runs, and a person decides.
- [Kubernetes conformance tests](https://github.com/kubernetes/community/blob/master/contributors/devel/sig-architecture/conformance-tests.md) must run with no flake for two weeks first.
- [Ruff](https://github.com/astral-sh/ruff/blob/main/docs/versioning.md) keeps a new rule in preview for one minor release or more.
- [LLVM](https://llvm.org/docs/HowToAddABuilder.html) asks a new builder for several days of green history.
- [Google](https://abseil.io/resources/swe-book/html/ch20.html) lets a check stop the build only when it never refuses correct code.
- [golangci-lint](https://github.com/golangci/golangci-lint) asks an adopting project to pass on new code only.
- None of them counts changes. They count days or weeks without a failure.
- The limit behind 30 changes is the rule of three: after N right verdicts in a row, at most about 3 in N are wrong, at 95% confidence.

### On Swift

- [SwiftCheck](https://github.com/typelift/SwiftCheck), the best known property library, had its last release in March 2019.
- [Swift Testing](https://github.com/swiftlang/swift-testing/issues/25) generates no inputs. The request for it has been open since September 2023.
- [Exhaust](https://github.com/nesevis/exhaust) and [PropertyBased](https://github.com/x-sheep/swift-property-based) are the live libraries. Each has 27 stars and one author.
- [diff_cover](https://github.com/Bachmann1234/diff_cover) reads Swift coverage through lcov, so changed-line coverage needs no new tool.

### On what holds a gate without the host

- [Git's own FAQ](https://git-scm.com/docs/gitfaq) says a hook on a developer's computer is not effective as a policy control.
- [git-test](https://github.com/mhagger/git-test) and [git-branchless](https://github.com/arxanas/git-branchless) store a check's result by the tree it ran on. Neither stops a merge on the website.
- [gittuf](https://github.com/gittuf/gittuf) aims to hold rules without the host. It calls itself beta and advises use beside host rules.
- [GitHub](https://docs.github.com/en/repositories/configuring-branches-and-merges-in-your-repository/managing-rulesets/about-rulesets) gives a private project a merge rule only on its Pro, Team or Enterprise plans.

### On what was asked for and the release

- That a change names its issue is cheap to check: [GitHub](https://docs.github.com/en/issues/tracking-your-work-with-issues/using-issues/linking-a-pull-request-to-an-issue) links them from words such as Closes.
- [reqstool](https://github.com/reqstool/reqstool-client), [APISnoop](https://github.com/cncf/apisnoop) and [Ferrocene](https://github.com/ferrocene/ferrocene) tie a requirement to a passed test by program. None reads a GitHub issue, so dod would build this check itself.
- [Cucumber](https://github.com/cucumber/cucumber-js) and [OpenFastTrace](https://github.com/itsallcode/openfasttrace) show that a program can tie a written line to a test.
- [towncrier](https://github.com/twisted/towncrier) and [changesets](https://github.com/changesets/changesets) can refuse a change with no changelog entry. Each has a way past, which dod does not allow.
- [release-please](https://github.com/googleapis/release-please) and [cargo-release](https://github.com/crate-ci/cargo-release) make a release and check little. A tag and a changelog heading exist at release time, not when a change merges.
- For a way to roll back and for crash reports no program check was found. [Kubernetes](https://github.com/kubernetes/enhancements) keeps rollback as written answers that a person approves.

### On a verdict that covers part of a standard

- No checker read for this prints a plain done or compliant while it judges only part of a standard.
- [OpenSCAP](https://github.com/OpenSCAP/openscap)'s best verdict reads "There were no failed or uncertain rules."
- [repo-review](https://github.com/scientific-python/repo-review) prints "All checks passed (with some skips)" on one line.
- [GitHub code scanning](https://docs.github.com/en/code-security/concepts/code-scanning/codeql/codeql-code-scanning) analyses the languages it knows and calls the result "incomplete analysis".
- [InSpec](https://github.com/inspec/inspec) keeps an exit code of its own for a run where nothing failed and something was skipped.
- The [OSPS Baseline](https://github.com/ossf/security-baseline) asks for a dated claim that names the standard's version and the level reached.

### On the score and the badge

- [Lighthouse](https://github.com/GoogleChrome/lighthouse) and OpenSCAP leave a rule that does not apply out of the count and the total. A program decides it there.
- The [OpenSSF Best Practices badge](https://github.com/ossf/best-practices-badge) and [CLOMonitor](https://github.com/cncf/clomonitor) count it as met. A person declares it there, with a written reason.
- The [XCCDF standard](https://nvlpubs.nist.gov/nistpubs/Legacy/IR/nistir7275r4.pdf) names the cost of leaving rules out: scores "may not be directly comparable because the maximum score can vary".
- [GitHub's workflow badge](https://docs.github.com/en/actions/how-tos/monitor-workflows/add-a-status-badge) stores nothing and shows passing or failing. For a private project it is "not accessible externally".
- [Scorecard](https://github.com/ossf/scorecard-action) keeps its number on its own server. [python-coverage-comment-action](https://github.com/py-cov-action/python-coverage-comment-action) commits its number to a side branch, and [dynamic-badges-action](https://github.com/Schneegans/dynamic-badges-action) writes it to a gist with a personal token.

### On proof that a rule does not apply, and on rules no program can check

- In Lighthouse, OpenSCAP and InSpec the proof is a condition in the rule, tested on the target. OpenSCAP says a rule that names no such condition "is considered always applicable".
- None of the three calls a missing tool does not apply. The XCCDF standard has a separate result for it, not checked, and [kube-bench](https://github.com/aquasecurity/kube-bench) reads a scored check it could not run as failed.
- The OSPS Baseline holds its first level for "any code or non-code project".
- [shfmt](https://github.com/mvdan/sh) prints a script's syntax tree with its `--to-json` option, so a program can count a Shell function's lines. The count was not tried.
- Lighthouse lists rules no program can check under "Additional items to manually check", with no weight in the score. kube-bench prints them as warnings and says "[WARN] is not [FAIL]".
- [CIS](https://www.cisecurity.org/insights/blog/changes-to-cis-benchmark-assessment-recommendation-scoring) renamed "Not Scored" to "Manual", and says manual items "are equally important to automated".
- [MITRE SAF](https://github.com/mitre/saf) is the exception: an unreviewed item counts against the total until a person attests to it.

### On one verdict across systems, and code that no build holds

- [trio](https://github.com/python-trio/trio) and [cargo](https://github.com/rust-lang/cargo) gather every system's jobs into one job that fails when any of them fails.
- trio and [urllib3](https://github.com/urllib3/urllib3) judge coverage once, on data joined from all systems. [starship](https://github.com/starship/starship) joins three systems for Rust.
- [uv](https://github.com/astral-sh/uv) and [rustls](https://github.com/rustls/rustls) do not make a merge wait for macOS.
- diff_cover says it "does not report lines that appear in one and not in the other".
- [Rust](https://doc.rust-lang.org/rustc/instrument-coverage.html) and [Go](https://go.dev/blog/cover) put counters in compiled code only, so no tool of theirs counts a line that no build holds. [coverage.py](https://github.com/coveragepy/coveragepy) reads all the source, so in Python such a line counts as untested by default.
- [cargo-llvm-cov](https://github.com/taiki-e/cargo-llvm-cov) can join one run for each build option, so code behind an option can be built and measured.

### On a fixed coverage floor

- The OpenSSF Best Practices badge fixes its number: 80% for silver and 90% for gold, with no setting.
- [SonarQube](https://github.com/SonarSource/sonarqube)'s built-in gate is read-only at 80% on new code. A custom gate may lower it.
- [Codecov](https://docs.codecov.com/docs/commit-status), coverage.py and diff_cover leave the number to each project. Codecov by default reads the settings of the branch under test, so a change can lower its own target.

### On the pre-production kinds a program can run

- **Fuzz tests.** rustls fuzzes each target for 10 seconds on pull requests, and [systemd](https://github.com/systemd/systemd) for 600 seconds. [ruff](https://github.com/astral-sh/ruff) and [rust-bitcoin](https://github.com/rust-bitcoin/rust-bitcoin) run their long fuzzing daily, outside pull requests. [OSS-Fuzz](https://github.com/google/oss-fuzz) passes a run that finds no crash in its time.
- **Smoke tests.** [Homebrew/install](https://github.com/Homebrew/install), a Shell project, runs its install script on every pull request and then installs one package. [Software Engineering at Google](https://abseil.io/resources/swe-book/html/ch14.html) defines the kind: "If the SUT starts successfully, the test passes."
- **Contract tests.** rustls, [tokio](https://github.com/tokio-rs/tokio) and rust-bitcoin run [cargo-semver-checks](https://github.com/obi1kenobi/cargo-semver-checks) on pull requests, and a break fails the job. That tool serves a published Rust library. [buf](https://github.com/bufbuild/buf) and [oasdiff](https://github.com/oasdiff/oasdiff) do the same for Protobuf and OpenAPI.
- **Mutation tests.** Of the projects read, only [cargo-mutants](https://github.com/sourcefrog/cargo-mutants)' own repository runs them on pull requests. rust-bitcoin and [librustzcash](https://github.com/zcash/librustzcash) run them weekly. [Stryker](https://github.com/stryker-mutator/stryker-js) can fail a build under a set score, and that setting is off by default. [Google](https://testing.googleblog.com/2021/04/mutation-testing.html) shows mutants as opt-in review findings.
- **Benchmarks.** [criterion.rs](https://github.com/bheisler/criterion.rs) says of running them in CI, "You probably shouldn't (or, if you do, don't rely on the results)." [Bencher](https://bencher.dev/docs/explanation/continuous-benchmarking/) reports "greater than 30% variance between runs" on GitHub's runners. rustls counts CPU instructions in place of time.
- **UI/UX tests.** [pa11y-ci](https://github.com/pa11y/pa11y-ci) and [Playwright](https://github.com/microsoft/playwright)'s screenshot check each end in a pass or a fail. [axe-core](https://github.com/dequelabs/axe-core) says it finds "on average 57% of WCAG issues automatically". [W3C](https://www.w3.org/WAI/test-evaluate/tools/selecting/): "Tools cannot check all accessibility aspects automatically. Human judgement is required." A screenshot check needs the environment that made its reference pictures, as Playwright and [swift-snapshot-testing](https://github.com/pointfreeco/swift-snapshot-testing) both say.

### On the pre-production kinds that lean on people

- **Threat modeling.** The [OpenSSF baseline](https://baseline.openssf.org/versions/2026-08-28) asks for it only at level 3, its highest. [Node.js](https://github.com/nodejs/node) and [Envoy](https://github.com/envoyproxy/envoy) each keep their threat model as a tracked file.
- **Penetration tests.** The [OpenSSF gold badge](https://www.bestpractices.dev/en/criteria/2) asks for a security review "within the last 5 years". [curl](https://curl.se/docs/audits.html) and [Linkerd](https://github.com/linkerd/linkerd2) publish the reports of outside audits. The [ZAP baseline scan](https://www.zaproxy.org/docs/docker/baseline-scan/) scans passively and attacks nothing, so it is no penetration test.
- **Usability tests.** [NN/g](https://www.nngroup.com/articles/usability-testing-101/) names what such a test needs: "a facilitator, tasks, a design, and a participant". [Drupal](https://classic.drupal.org/about/core/policies/core-change-policies/core-gates/usability) holds usability as a review by people, asked for with a label on the issue.

### Not verified

- Which jobs each project requires before a merge. That setting is private, so a failing job read here is not proof of a refused merge.
- No Swift tool, badge, merge rule or runner was tried.
- No Swift or Python project was read for the pre-production kinds. One search found no mutation or fuzz tool for Shell, and the search went no further.
- No project was found that lets a ZAP scan refuse a merge.
