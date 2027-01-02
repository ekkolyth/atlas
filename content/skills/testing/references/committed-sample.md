# The committed sample

Read this only after the human has picked a committed sample for a boundary, per `contract-first.md` Part 2. It is one option among several and never the default. A boundary the project's framework covers does not get one.

The human also approves where the sample lives. Don't pick a folder for it.

- Commit one sample of the payload and a schema on each side that parses it, before either side's implementation.
- Test both sides against that file: the producer's test asserts the payload it emits matches the sample, and the consumer's test parses the same sample. A consumer test against a hand-written body proves only that the consumer agrees with itself, so review counts it as a defect, not as coverage.
- When a transport stub (`fetch`, socket, queue client) stands in for a response this repo produces, feed it the sample.
- A shape change updates the sample in the same commit.
