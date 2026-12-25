# Lean Contribution Harness (LCH): Specification v0.3 (draft)

## 1. Goals

1. **Contribute:** get small, useful contributions merged into Mathlib.
2. **Learn:** understand Lean 4 and Mathlib well enough to write and defend those contributions.

The two are measured separately. Merged PRs measure contribution. Explain-backs (section 5) are the evidence of learning. Lines of code, completed phases and proof success rates measure neither.

**Tooling principle:** build nothing until real work shows the need.

LCH is standalone. It does not depend on Math_harness. Math_harness may call the `lch` CLI, never the reverse.

**Non-goals:** agent orchestration, multiple agent roles, workflow state machine, database, declaration index, web UI, domain packs.

## 2. Ground rules (Mathlib AI policy)

Source: https://mathlib.org/contribute/index.html (read 2026-12-25). Re-read it before every PR; upstream wins over this file.

- The author writes PR descriptions, issues and all Zulip/GitHub comments. LCH never drafts them. (This is stricter than upstream in places.)
- AI use is disclosed in the PR description: which tools and how.
- Substantial LLM-generated code gets the `LLM-generated` label.
- The author understands all submitted code and can justify each design decision without AI.
- For the first three PRs, the author writes the initial proof; an agent may explain concepts, suggest lemmas and comment on drafts, but it does not generate the submitted proof as a replacement for the author's work.
- Discuss on Zulip before opening a PR. Low-quality LLM-produced PRs may be closed without comment, and repeat cases can lead to a ban.
- Nothing is pushed or submitted automatically.

## 3. Mathlib workflow (no custom tooling)

Contributions to Mathlib are developed **directly in a Mathlib fork**, in the target file, with that file's imports. This avoids import cycles and avoids translating a proof from a separate layout.

| Need | Choice |
|---|---|
| Goals, diagnostics, lemma search | `lean-lsp-mcp` |
| Verification | Local build of the changed modules, `#print axioms`, then Mathlib CI |
| History | Git |

**AI use while learning:** for the first three PRs the author writes the proof. An agent may explain concepts, suggest lemmas and comment on drafts.

## 4. `lch verify` (conditional)

### 4.1 When to build it

Build it only when at least one of these has happened twice:

- A proof from an untrusted agent needed to be accepted and manual checking was not enough.
- Work in a separate repository (outside Mathlib) needed a repeatable verification record.

Until one of these conditions is met, this section is a design note and `lch verify` is not an implementation milestone.

### 4.2 Threat model

`Solution.lean` is **untrusted and possibly adversarial**: it may try to change the statement, add axioms, bypass the kernel, or write files during the build. The author, the pinned toolchain, the pinned dependencies, the checker and the operating system are trusted.

### 4.3 Layout

```text
items/<name>/
  item.md          source, informal statement, assumptions
  Challenge.lean   trusted: definitions and theorems ending in sorry
  Solution.lean    untrusted: the same theorems with proofs
  config.json      trusted: theorem names, permitted axioms
```

`Challenge.lean` imports only Mathlib. The author writes or reviews it.

### 4.4 Trusted base

`lch verify <item> --base <commit>`

- `Challenge.lean`, `config.json`, `lakefile`, `lean-toolchain` and the Lake manifest are read from `<commit>`, not from the working tree.
- The author chooses `<commit>`. An agent cannot set or move it.
- Any difference outside `Solution.lean` and `item.md` fails the run.

This replaces `statement.lock`: a lock file an agent can rewrite protects nothing.

### 4.5 Checker

Use [`comparator`](https://github.com/leanprover/comparator); `lch` is a thin wrapper around it. It compares the statements in Challenge and Solution, enforces the permitted axioms (`propext`, `Classical.choice`, `Quot.sound`) and replays the solution into the Lean kernel.

Requirements: `landrun` (Linux sandbox) and a `lean4export` version matching the toolchain.

`leanchecker` is not used as the main gate: it replays with Lean's own kernel and does not check that the statement is the intended one.

### 4.6 Build environment

Isolated container, pinned toolchain and Mathlib commit, dependencies fetched beforehand, no network, no secrets, everything outside the build output read-only.

### 4.7 Output

`report.json`: base commit, solution hash, toolchain, Mathlib revision, checker version, container image digest, command, result, log.

Exit code: `0` pass, `1` fail, `2` inconclusive (timeout, out of memory, missing tool, crash). Inconclusive is never pass.

### 4.8 What a pass does not mean

It does not show that the statement matches the intended mathematics, or that the code is fit for Mathlib. A second independent kernel is not required in this version.

### 4.9 Acceptance tests

| Planted fault | Expected |
|---|---|
| Valid proof | pass |
| `sorry` in the proof | fail |
| Custom `axiom` used by the proof | fail |
| Proof using `native_decide` | fail |
| Weaker statement in Solution | fail |
| Extra hypothesis added in Solution | fail |
| Challenge edited in the working tree | fail |
| Macro in Solution that rewrites the theorem | fail |
| Declaration added while skipping the kernel | fail |
| Solution writes to a trusted file during build | fail, file unchanged |
| Syntax or type error | fail |
| Time or memory limit exceeded | inconclusive |
| Checker missing | inconclusive |

If `lch verify` is later built, it is done only when all tests behave as expected from a clean checkout.

## 5. Manual review

Completed before any PR and kept in a note outside the PR:

- [ ] Each hypothesis is needed, or the reason for keeping it is stated.
- [ ] The hypotheses are satisfiable: at least one concrete instance compiles.
- [ ] Boundary cases checked.
- [ ] No equivalent declaration found; search queries and Mathlib commit recorded.
- [ ] Name, module and generality follow neighbouring code.
- [ ] I can explain every line without AI.
- [ ] Explain-back: I summarized the concepts, statement, proof design and design decisions in my own words.
- [ ] Open questions and unresolved reviewer concerns recorded.

## 6. Plan

**Phase 0: first lemma.**
1. Audit a candidate area and pick one small gap.
2. Ask on Zulip in your own words.
3. Write the initial proof in the fork yourself, complete section 5, open a PR.
4. Note where time went and what reviewers corrected.

If no suitable gap is confirmed within two weeks, change area or ask on Zulip for a suggested task.

**Alongside: review others' PRs.** Start with one small PR a week. It builds knowledge of Mathlib conventions without waiting for your own review.

**Phase 1: repeat.** Submit two more PRs. Each initial proof is written by the author.

**Phase 2: decide.** After three submitted PRs, list the repeated pain points. Automate a pain point only if it occurred at least twice. Build section 4 only if section 4.1 is met. Otherwise stop building.

Default home for work that does not fit Mathlib: a separate repository that depends on it.

## 7. Open decisions

- First lemma (candidate areas: quantile functions, couplings; gap not yet audited).
- CLI language: Rust.
- Container image (only if section 4 is built).
