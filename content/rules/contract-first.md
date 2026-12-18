---
description: "Contract-first for agreed data models and cross-runtime boundaries."
alwaysApply: true
---

# Contract-First

A contract-first change does two things. Before dependent design starts, the
human approves the shape of any new or changed data model. Then each wire
boundary keeps producer and consumer on one shared definition, by the first
mechanism in Part 2 that the project's stack already has.

## When this applies

- Go ↔ TypeScript HTTP endpoints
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
   objects included, and watch them pass. For a wire boundary, also run the check
   its Part 2 choice gives on the shape alone (the typecheck, the IDL check, or
   each side's schema parsing the committed sample) before building producer or
   consumer behavior. The tests of what a producer really emits, the handler's
   response test and the producer's sample assertion, are written and passed
   while building the producer. Reuse evidence that is still valid. A failed or
   unresolved check blocks the work that depends on it. Passing checks prove the
   shape, not runtime behavior, which stays unproven until it exists.

## Part 2: Keep both sides on one definition

Producer and consumer take their types from one definition, so a shape change
on one side fails the build or a test on the other. That is the whole
requirement. The project owns how it meets it: its atlas `tools/` entry names
the choice. With no entry, use the first of these the project's stack already
has:

1. **Types the compiler or framework carries from producer to consumer**:
   Convex validators, server functions, an RPC layer, typed loaders. The
   boundary is covered. Build nothing more.

   A plain `fetch` route is not one of these, because the compiler never checks
   the response against a type the two sides share. There, both sides import
   one schema that describes the JSON as sent (a date is a string on the wire).
   The handler builds its response through it, the client parses with it, and
   a test calls the handler and parses the body it really returns with that
   schema.
2. **An IDL both sides generate from**: OpenAPI, protobuf/gRPC, GraphQL SDL, or
   Avro against a registry. The generated code is the guarantee. Add nothing
   hand-maintained beside it.
3. **A committed sample both sides test against**: only for a boundary neither
   choice above connects, such as two languages with no IDL, or a file format
   two processes share. A repo sets this up when its first such boundary
   appears, and for that boundary alone.

Under every choice, each side takes its types from the definition: shared,
generated, or inferred from a schema. A consumer, a data-fetching hook included,
imports the shape and never declares its own copy of it.

A third-party API has no producer in the repo. Parse its responses at the
boundary; a recorded response is enough for the consumer's test.

### The committed sample

- Commit one sample of the payload (under `testdata/contracts/` or the
  project's own convention) and a schema on each side that parses it, before
  either side's implementation.
- Test both sides against that file: the producer's test asserts the payload it
  emits matches the sample, and the consumer's test parses the same sample. A
  consumer test against a hand-written body proves only that the consumer
  agrees with itself, so review counts it as a defect, not as coverage.
- When a transport stub (`fetch`, socket, queue client) stands in for a
  response this repo produces, feed it the sample.
- A shape change updates the sample in the same commit.

## Vocabulary

Use **contract** for the shared definition, whichever Part 2 choice carries it. Earlier
code may have called them "goldens" or "fixtures"; rename during migration.
