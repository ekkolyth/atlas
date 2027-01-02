# Test failure mechanisms

The one definition of T1–T8. `testing` reads it while a test is written or reviewed; `testing-audit` reads it while an existing suite is audited. Each mechanism has four parts:

- **What goes wrong** — the defect in one line.
- **Writer's check** — what to show before a test is done.
- **Confirm by showing** — what makes it a finding in a review or an audit.
- **Don't flag merely because** — look-alikes that are not the defect.

## T1 — Self-fulfilling assertions

- **What goes wrong:** the test passes for a wrong implementation, so it proves nothing about the subject.
- **Writer's check:** name one concrete wrong implementation each assertion rejects. Expected values come from the contract, not from re-running the subject's own logic. Don't assert on your own fixture or mock.
- **Confirm by showing:** The test duplicates the implementation, asserts its own fixture/mock, or passes for a concrete wrong result because the assertion is too weak.
- **Don't flag merely because:** Expected values are literal, a mock was used, or an interaction count is asserted; those can be the contract.

## T2 — Boundary replaced

- **What goes wrong:** the consumer is tested against its own assumption of a payload, so producer drift never fails a test.
- **Writer's check:** when a producer in the repo emits the payload, both sides are checked against the one definition `contract-first.md` Part 2 names for that boundary: the framework's own mechanism where a shape change fails the build or a test, a transport the compiler checks, one schema both sides import with a test that parses the handler's real response through it, generated types, or, where the project keeps a committed sample, that sample as the stub body with the producer asserted against the same file.
- **Confirm by showing:** An owned producer's emitted/serialized shape and the consumer's parser are never checked against the same authoritative definition; a substitute hides a demonstrated mismatch or leaves the claimed boundary untested.
- **Don't flag merely because:** A third-party response is a recorded fixture, malformed input is deliberate, or the framework's own mechanism where a shape change fails the build or a test, a transport the compiler checks, a schema both sides import whose handler has a test parsing its real response through it, or an IDL supplies the shared definition without a sample. A TypeScript type shared across a plain `fetch` route is not one of these. Inspect producer-side proof too.

## T3 — Protection never exercised

- **What goes wrong:** the test or type assertion exists but no runner or compiler path ever executes it.
- **Writer's check:** name the command that executes or typechecks this file, and confirm its config includes the file.
- **Confirm by showing:** A test/type assertion is outside every applicable runner/compiler path, or a substitute/source-text assertion cannot establish the runtime behavior the suite claims.
- **Don't flag merely because:** A test is excluded by one config, native adapters are used, or a source-text assertion enforces an intentional static contract. Trace other execution paths and distinguish static from runtime proof.

## T4 — Regression misses its trigger

- **What goes wrong:** the regression test reproduces a simplified case that never hit the bug, so the bug can return green.
- **Writer's check:** a regression test reproduces the caller, ordering, state, serialization, or boundary that triggers the reported defect.
- **Confirm by showing:** The reproduction omits the caller, ordering, state, serialization, or boundary that causes the reported defect; name the missed failing scenario.
- **Don't flag merely because:** The test is small or uses an isolated seam that still preserves the trigger.

## T5 — Manufactured green

- **What goes wrong:** a required failure signal is removed, so the check passes without proving anything.
- **Writer's check:** no skip, `.only`, weakened assertion, swallowed rejection, success fallback, or placeholder. The red was observed.
- **Confirm by showing:** A skipped/focused test, weakened assertion, swallowed rejection, success fallback, or placeholder removes a required failure signal without an accepted replacement.
- **Don't flag merely because:** A test is quarantined with a documented reason and retained coverage elsewhere. Inspect the actual gate before asserting CI passes incorrectly.

## T6 — Implementation coupling

- **What goes wrong:** a behavior-preserving refactor breaks the test, so it guards structure instead of behavior.
- **Writer's check:** assert public behavior. Assert private structure, incidental call order, broad snapshots, or source spelling only when that is itself the contract.
- **Confirm by showing:** A behavior-preserving change breaks assertions on irrelevant private structure, call order, broad snapshots, or source spelling; identify the public behavior that remains unchanged.
- **Don't flag merely because:** Snapshots or interaction tests exist. Stable output formats, protocols, and required effects deserve exact assertions.

## T7 — Uncontrolled state

- **What goes wrong:** the result depends on a condition the test doesn't control, so it passes or fails for reasons unrelated to the subject.
- **Writer's check:** clocks, randomness, globals, and shared fixtures are controlled and reset between tests. Wait on a condition, never a duration.
- **Confirm by showing:** Global mocks, shared mutable fixtures, clocks, randomness, sleeps, or external state make results depend on an uncontrolled condition; inspect isolation and reset behavior.
- **Don't flag merely because:** Time, randomness, or a real dependency is used. A controlled clock/seed or isolated integration fixture is valid. Do not claim observed flakiness without runs/logs.

## T8 — Redundant verification

- **What goes wrong:** the same protection runs more than once, which costs time and adds no failure case.
- **Writer's check:** each new test has a failure case no existing test covers. Don't regenerate unchanged evidence.
- **Confirm by showing:** Tests/checks repeat the same protection with no distinct failure case, or unchanged evidence is repeatedly regenerated without an invalidating change. Cite the compared cases or actual execution records.
- **Don't flag merely because:** Similar cases cover different edges/platforms, CI jobs run in separate environments, or a changed dependency invalidates earlier evidence. Do not infer token, time, or money savings from file counts.
