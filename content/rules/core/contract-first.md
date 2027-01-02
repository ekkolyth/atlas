---
description: "Contract-first for agreed data models and cross-runtime boundaries."
alwaysApply: true
---

# Contract-First

A contract-first change does two things. Before dependent design starts, the
human approves the shape of any new or changed data model. Then each wire
boundary keeps producer and consumer on one shared definition, settled in the
order Part 2 gives, which starts with the project's framework.

## When this applies

- HTTP endpoints whose server and client are separate code
- External API integrations (third-party REST, GraphQL, RPC)
- WebSocket / SSE message payloads
- JSON files on disk that multiple processes read or write
- Queue / pubsub messages between services
- CLI input/output that other tools parse
- Anywhere two language runtimes or two processes exchange typed data
- A shared same-runtime model with multiple producers or consumers
- A persisted object, domain record, or public module shape whose change affects
  dependent work

## When it doesn't apply

- Temporary local object literals whose shape does not escape their expression
- Existing approved models used without a shape change
- An unchanged internal implementation detail with one local owner

## Part 1: Agree the shape

This part owns the procedure. Skills that design, specify, plan, build, or
review work apply it at their own stage and do not restate it.

1. **Propose the shape before dependent design.** Read only the definitions and
   integrations needed to propose it. Name fields, types, nullability,
   relationships, invariants, and ownership, and check them against the existing
   definitions and integrations. Present the shape as a code block in the
   project's own language, with notes as comments, never as a table.
2. **Get human approval.** A new object, a changed boundary, or an unclear shape
   blocks approaches and dependent design until the human approves it. Approving
   the shape does not approve the whole design, and it does not authorize
   creating files or code.
3. **When no shape changes, say why.** Record the evidence: the definitions you
   checked and why none of them change. Then continue.
4. **Record it once.** The agreed shape, its evidence, and its approval live in
   the existing design, spec, plan, or execution brief. Later stages reuse that
   record. They do not ask for approval again or write another document.
5. **Run the checks before building on the shape.** During design, existing
   read-only checks can show compatibility. Once the whole design is approved,
   run the checks on the model or types that define the shape, same-runtime data
   objects included, and watch them pass. For a wire boundary, also run the
   check its shared definition gives on the shape alone before building
   producer or consumer behavior. A boundary the framework covers uses the
   framework's own check and needs nothing more. The tests of what a producer
   really emits are written and passed while building the producer. Reuse
   evidence that is still valid. A failed or unresolved check blocks the work
   that depends on it. Passing checks prove the shape, not runtime behavior,
   which stays unproven until it exists.

## Part 2: Keep both sides on one definition

Producer and consumer take their types from one definition, so a shape change
on one side fails the build or a test on the other. That is the whole
requirement. Settle how a boundary meets it in this order, and stop at the
first that answers:

1. **The framework the project is built on.** Read its documentation for how it
   passes data between server and client and how it tests that, and use only
   that mechanism. The framework answers when its mechanism makes a shape
   change on one side fail the build or a test on the other. Where it leaves
   the two sides unconnected, as a plain `fetch` route does, go to the next
   step. Where the atlas records a replacement for the framework's mechanism, or
   the repo already uses one, the framework rung of `reuse-before-building.md`
   decides before this step does: follow the recorded one, and ask about an
   unrecorded one.
2. **The project's atlas `tools/` entry** for the boundary, where the framework
   leaves it open.
3. **The mechanism the repo already uses** for that kind of boundary, where a
   shape change on one side fails the build or a test on the other, such as an
   OpenAPI file both sides generate from or a schema both sides import. For a
   committed sample, `references/committed-sample.md` in the installed
   `testing` skill has the procedure.
4. **The human.** When none of these answers, stop and ask before designing
   anything for the boundary. Offer the options the project's stack supports.
   You may recommend one, but never pick one without the human's answer:
   - Types the compiler carries from producer to consumer, such as server
     functions or an RPC layer.
   - One schema both sides import, which describes the JSON as sent. A test
     calls the handler and parses the body it really returns with that schema.
   - An IDL both sides generate from, such as OpenAPI, protobuf/gRPC, or
     GraphQL SDL.
   - A committed sample both sides test against, set up by the procedure step 3
     names.

However the boundary carries the definition, each side takes its types from
it: shared, generated, or inferred from a schema. A consumer, a data-fetching
hook included, imports the shape and never declares its own copy of it.

A third-party API has no producer in the repo. Parse its responses at the
boundary; a recorded response is enough for the consumer's test.

## Vocabulary

Use **contract** for the shared definition.
