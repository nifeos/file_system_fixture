# file_system_fixture

[![check](https://github.com/nifeos/file_system_fixture/actions/workflows/ci.yml/badge.svg?branch=main)](https://github.com/nifeos/file_system_fixture/actions/workflows/ci.yml?query=branch%3Amain)
[![proofs](https://github.com/nifeos/file_system_fixture/actions/workflows/proofs.yml/badge.svg?branch=main)](https://github.com/nifeos/file_system_fixture/actions/workflows/proofs.yml?query=branch%3Amain)
[![license](https://img.shields.io/badge/license-MIT%20OR%20Apache--2.0-blue.svg)](https://github.com/nifeos/file_system_fixture#license)
[![minimum Rust version](https://img.shields.io/badge/rust-1.88%2B-blue.svg)](https://github.com/nifeos/file_system_fixture/blob/main/Cargo.toml)

Test data for a filesystem stack, kept in one place so the programs that touch it agree. It holds
the names and contents of the files a test image ships, the verdict words of the witnesses that
probe the stack from inside a guest, and the shapes of the walk, throughput and operations
benchmarks. `no_std`. It has two dependencies: `moho_abi`, for the `file_system` protocols it
targets, and `caretaker_start_conventions`, for the grant limit every file and directory name must
fit. The stack's QEMU tests are its first user: the host build that writes the image, the in-guest
client that reads and writes it and the test that asserts the client's report all read the same
constants.

It is not a wire contract. The kernel's default build and the initial program do not link it,
while the kernel's optional `bench` feature compiles it in for the filesystem benchmarks. Several
other programs compile it in. The host image builder stages its files. The partitioner and the
filesystem maker, which ship in the disk tools, take the blank layout from `moho_abi::blank_disk`
and write its test disk names. The filesystem server asserts its record size and its crash cut,
and the shell links the witness words. Each use is a test hook or a test layout. The protocol words
(`READY`, `DESCENT_REFUSED`, the `rm` status convention) are in `moho_abi::file_system`.

## EXAMPLES

```rust
use caretaker_start_conventions::grant;
use file_system_fixture::{MOTD, MOTD_NAME, escape};

// The host build writes this file into the image, and the test expects these bytes back.
assert!(grant::fits(MOTD_NAME.as_bytes()));
assert!(MOTD.len() > 8);
// Each witness bit is a single bit.
assert_eq!(escape::UNGRANTED_FILE.count_ones(), 1);
```

## What is proven

Nothing is machine-checked: there are no Kani harnesses. The crate's tests check every name against
`caretaker_start_conventions::grant::fits` and the witnesses' bits for overlap. The tests that check the
staged glob names against a glob matcher live with the matcher.

## What it holds

- Image contents: `MOTD_NAME` and `MOTD`, `LINK_NAME`, `SCRATCH_NAME` and `SCRATCH_PLACEHOLDER`, `WRITE_PATTERN`, and
  the `tree`, `walk` and `crash` modules, which name the directories and files a test image
  carries and the crash test's own disk. The blank disk's layout is `moho_abi::blank_disk`, since
  the partitioner and the filesystem maker compile it in.
- Verdict words and bitmaps: `SUCCESS`, `VERDICT` and the witnesses `escape`, `directory_escape`,
  `endpoint_boundary`, `mounted_tree`, `navigation`, `globbing`, `attributes` and the shared-frame
  report words. A
  witness reports a bitmap and the test asserts an exact set, so a witness that reached nothing and
  one that reached everything both fail. Each bit is a single bit and no two share one.
- A harness: `image::for_each` visits every directory and file the test image holds, parents
  first, so a harness can stage the image through any filesystem. `image::verify` reads a
  staged image back through a small `Reader` trait and names the first entry that differs.
- Benchmarks: `throughput` fixes the transfer unit (`moho_abi::file_system::MAXIMUM_TRANSFER_BYTES`),
  the bytes per phase and the phase tags, `walk` fixes the tree a walk measures, and `operations`
  fixes the create, stat, list, rename, unlink and fsync phases over 256 files.
- Names ride in grants, so every file and directory name here fits `caretaker_start_conventions::grant::fits`;
  the crate's tests check that against the contract, and check the witnesses' bits for overlap.

The doc comments say what each item is and what reads it. The reasons behind the values are in
[docs/witnesses.md](docs/witnesses.md), [docs/benchmarks.md](docs/benchmarks.md) and
[docs/image.md](docs/image.md).

## Running the harness

`examples/host_directory.rs` stages the image into a host directory with `std::fs` and verifies it.
Point `verify` at a filesystem under test, mounted where the host can read it, to check an image
that filesystem staged or that a host tool wrote for it.

```sh
cargo run --example host_directory -- stage /tmp/image    # writes the image, then verifies it
cargo run --example host_directory -- verify /mnt/test    # only reads
```

`tests/host_directory.rs` runs the same two steps against a temporary directory under `cargo test`.

## Building and testing

```sh
cargo test
rustup target add aarch64-unknown-none-softfloat riscv64imac-unknown-none-elf x86_64-unknown-none
cargo build --lib --target aarch64-unknown-none-softfloat
cargo build --lib --target riscv64imac-unknown-none-elf
cargo build --lib --target x86_64-unknown-none
```

## BUGS

- Much of the crate describes the QEMU test runs of its first stack (the witnesses, the
  benchmark phases), not a filesystem in general. A third party gets the file names and the shapes as examples.
- The harness stages and verifies the image, and nothing more. The programs that drive the
  witnesses and the benchmarks against a staged image live with that stack, so a third party can
  check that its filesystem holds the image but must write its own witnesses.
- `image::verify` checks names and bytes, not permissions or timestamps, and lets the root hold
  names the plan does not.

## Minimum Rust version

Rust 1.88.

## License

Licensed under either of MIT (LICENSE-MIT) or Apache-2.0 (LICENSE-APACHE), at your option.
