# The committed sample

A committed sample is one option the human picks for a boundary in `contract-first.md` Part 2. Read this when the project already keeps committed samples for that kind of boundary, or after the human picks one. A boundary the project's framework covers uses the framework's mechanism.

A new sample goes beside the existing ones. Where the repo has none yet, the human approves where it lives.

- Commit one sample of the payload and a schema on each side that parses it, before either side's implementation.
- Test both sides against that file: the producer's test asserts the payload it emits matches the sample, and the consumer's test parses the same sample. A consumer test against a hand-written body proves only that the consumer agrees with itself, so review counts it as a defect, not as coverage.
- When a transport stub (`fetch`, socket, queue client) stands in for a response this repo produces, feed it the sample.
- A shape change updates the sample in the same commit.
