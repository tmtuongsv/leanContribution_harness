# Lean Contribution Harness (LCH): Specification v0.2 (draft)

## 1. Goal

Get small, useful contributions merged into Mathlib, and build only the tooling that this work shows to be necessary.

LCH is a standalone project. It does not depend on Math_harness. Math_harness may call the `lch` CLI, never the reverse.

**Success:** merged PRs. Lines of code, completed phases and proof success rates are not success measures.

**Non-goals for v0.2:** agent orchestration, multiple agent roles, workflow state machine, database, declaration index, web UI, domain packs.

**Learning goal:** the harness is also a way to understand Lean 4 and contribute to it, especially Mathlib. Learning is evaluated by the author's understanding and ability to explain the submitted work, not by the number of proofs verified or PRs opened.

## 2. Ground rules (Mathlib AI policy)

Source: https://mathlib.org/contribute/index.html (read 2026-12-23). Re-read it before every PR; upstream wins over this file.

- The author writes PR descriptions, issues and all Zulip/GitHub comments. LCH never drafts them.
- AI use is disclosed in the PR: which tools and how. Substantial generated code gets the `LLM-generated` label.
- The author understands all submitted code and can justify each design decision without AI.
- Nothing is pushed or submitted automatically.

## 3. Tooling

| Need | Choice |
|---|---|
| Goals, diagnostics, lemma search | `lean-lsp-mcp` (existing) |
| Proof assistance | Any coding agent; its output is untrusted |
| Verification | `lch verify` (the only thing we build) |
| History | Git |

## 4. `lch verify`

### 4.1 Work item layout

```text
items/<name>/
  item.md          source, informal statement, assumptions
  Statement.lean   def Goal : Prop, plus any local definitions it needs
  Solution.lean    proof; agents may edit only this file
  Check.lean       theorem check : Goal := <solution name>
  statement.lock   hashes of Statement.lean and Check.lean
```

`Statement.lean` imports only Mathlib. The author writes or reviews it, then locks it. Changing a lock is a separate, human-made commit.

### 4.2 Gates

All gates are required.

1. **Lock:** current hashes match `statement.lock`.
2. **Build:** clean build in an isolated container, pinned toolchain and Mathlib commit, no secrets, no network during the build (dependencies fetched beforehand).
3. **Axioms:** `#print axioms check` lists only `propext`, `Classical.choice`, `Quot.sound`. Anything else, including `sorryAx`, fails.
4. **Replay:** the compiled environment is re-checked independently. Phase 0 decides between `leanchecker` and `comparator`.

### 4.3 Output

`report.json` and `report.md`: commit, toolchain, Mathlib revision, file hashes, command, each gate's result and log.

Exit code: `0` pass, `1` fail, `2` inconclusive (timeout, missing tool, crash). Inconclusive is never pass.

### 4.4 What a pass does not mean

It does not show that `Goal` matches the intended mathematics, or that the code is fit for Mathlib.

## 5. Manual review

Recorded in `item.md` before any PR:

- [ ] Each hypothesis is needed, or the reason for keeping it is stated.
- [ ] The hypotheses are satisfiable: at least one concrete instance compiles.
- [ ] Boundary cases checked.
- [ ] No equivalent declaration found; search queries and Mathlib commit recorded.
- [ ] Name, module and generality follow neighbouring code.
- [ ] I can explain every line without AI.
- [ ] Explain-back recorded: I summarized the relevant Lean/Mathlib concepts, the statement and proof design, and the design decisions in my own words.
- [ ] Open questions and any unresolved reviewer concerns are recorded for later study.

## 6. Acceptance tests for `lch verify`

| Planted fault | Expected |
|---|---|
| Valid proof | pass |
| `sorry` in the proof | fail (axioms) |
| Custom `axiom` used by the proof | fail (axioms) |
| Proof using `native_decide` | fail (axioms) |
| `Goal` weakened after locking | fail (lock) |
| Extra hypothesis added to `check` | fail (lock) |
| Syntax or type error | fail (build) |
| Build exceeds time limit | inconclusive |

v0.2 is done when all eight behave as expected from a clean checkout.

## 7. Plan

**Phase 0: one real lemma.** Pick a small gap in an existing theory. Ask on Zulip in your own words. Verify by hand, then open a PR. Note where time went and what reviewers corrected.

**Phase 1: `lch verify`.** Implement section 4 and pass section 6. It can start while the PR waits for review.

**Phase 2: decide.** After three submitted PRs, list the repeated pain points. Automate one only if it occurred at least twice. If none did, stop building.

Default home for work that does not fit Mathlib: a separate repository that depends on it.

## 8. Open decisions

- First lemma (candidate areas: quantile functions, couplings; gap not yet audited).
- Replay tool.
- CLI language.
- Container image.
