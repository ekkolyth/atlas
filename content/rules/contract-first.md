---
description: "Contract-first for agreed data models and cross-runtime boundaries."
alwaysApply: true
---

# Contract-First

A contract-first change does two things. Before dependent design starts, the
human approves the shape of any new or changed data model. Then each wire
boundary gets proved: producer and consumer are both tested against one shared
definition.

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
   objects included, and watch them pass. For a wire boundary, also run the IDL
   check or the sample/schema check from Part 2 before building producer or
   consumer behavior. Reuse evidence that is still valid. A failed or unresolved
   check blocks the work that depends on it. Passing checks prove the shape, not
   runtime behavior, which stays unproven until it exists.

## Part 2: Prove the wire boundary

A wire boundary needs a definition both sides verify against. Two forms, in
order of preference:

**1. An IDL both sides generate from**: OpenAPI, protobuf/gRPC, GraphQL SDL,
or Avro against a registry. The IDL *is* the contract and the generated code is
the guarantee. There is no sample to freeze and no schema to hand-write. Use it
wherever the boundary has one, and add nothing hand-maintained beside a codegen
pipeline that already promises more.

**2. A frozen sample plus a schema per side**: for when there is no IDL, such as
a third-party API you don't control, a file format, or an ad-hoc queue payload.

- A frozen sample committed to the repo (under `testdata/contracts/` or the
  producer's equivalent convention).
- A schema that parses it, in whatever validation library the project uses.
- Tests on BOTH sides reference the same sample file.

Each side takes its types from the contract, either generated code or types
inferred from the schema. A consumer, a data-fetching hook included, imports the
shape from the schema file and never declares its own copy of it.

### Wire workflow

Either way, the contract lands first and drift fails CI.

1. **Sketch the contract**: the IDL, or a representative sample plus the
   schema that parses it.
2. **Commit it first**, before either side's implementation code.
3. **Implement the producer.** Its tests assert the emitted payload matches.
4. **Implement the consumer.** Its tests parse against the same definition.
5. **Change the shape through the contract.** Any change to either side updates
   the contract in the same commit. Without that, the other side's test breaks
   in CI.

### Half a contract is worse than none

Steps 3 and 4 are one unit. A boundary tested on the consumer side only is
the common shape, because the consumer test is the easy one to write: stub
the transport, hand it a body, assert the parse. It is also the shape that
fails silently. The body is the consumer's own assumption, so the test can
only tell you the consumer agrees with itself. The producer is free to send
something else forever, and CI stays green the entire time.

None of the usual signals fire. Coverage counts the boundary as tested. The
suite is green. Review sees a test file next to the code. The defect is
visible only by reading the producer and the consumer side by side and
noticing that no artefact sits between them, which is exactly the reading
nobody does when a test already exists.

So: **a boundary is contract-tested when the producer's emitted payload is
asserted against the same artefact the consumer parses.** When a transport stub
(`fetch`, socket, queue client) stands in for a response this repo produces,
feed it the contract sample. One side plus a hand-written stub is not a
contract, and is worth naming as a defect in review rather than counting as
coverage. A boundary with no test on either side at least looks untested, and
gets fixed sooner.

## Vocabulary

Use **contract** for the shared definition, IDL or frozen sample alike. Earlier
code may have called them "goldens" or "fixtures"; rename during migration.
