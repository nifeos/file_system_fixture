# Security policy

A security report here is about shipped code: a way to make the crate corrupt memory it confines,
spend unbounded resources, or verify a property that does not hold. Report through GitHub's
private vulnerability reporting, which this repository has enabled. What you get back is a real
person reading the report, not a triage queue.

This crate is test data, and no shipped program should depend on it for safety. A report here would
be about the harness in `examples/host_directory.rs`, which writes and reads files below the
directory it is given, or about a witness word that lets a test pass on an escape.

Two facts about how this code is written are worth knowing before you read it. Most of it was
written by AI agents working in parallel, with one human reviewing the design and the
outcomes. Where a property the crate claims is carried by a proof harness in the tree, the harness
carries a falsification patch that shows what turns it red, or a stated reason it cannot; a report
that contradicts a harness is also a bug in the harness, and both halves are interesting.

## Supported versions

The default branch is the supported version: this crate has no release and is not published. A fix
lands there. The shared workflows fail a call at an older template release, and Dependabot proposes
the crate's dependencies weekly, 7 days after each release and at once for a security fix.
