# Harness library tests

The tests of the [harness library](https://github.com/LiGoldragon/harness-nexus-library)
(harness-nexus-library), apart from its code. They run through its public
surface, taken by git at the one rev `Cargo.toml` pins, and check how a
session's state moves on each event as the diagram of vision harness-nexus
1.3.0 draws it: a state with no edge for an event stays as it is, Ended takes
in every event, and a harness that goes down rests the flowing sessions.

The pin must be the library commit that holds 1.0.2, the strict transitions of 1.3.0.
Before that commit is landed the pin is `27361f3`, the library at 1.0.0, and the
strict-diagram tests fail against it.

## Repinning

A new library commit is tested by changing the `rev` of `harness` in
`Cargo.toml`, then:

```sh
cargo update -p harness-nexus-library
nix run github:LiGoldragon/build-base#crate2nix -- generate
```

`Cargo.nix` and `crate-hashes.json` are committed and must be current.

## Running

```sh
nix build --no-link -L .#checks.x86_64-linux.default   # every test, fmt and the Cargo.nix proof
cargo test --all-features                              # by hand
```

To test a library checkout not yet committed, add temporarily to `Cargo.toml`:

```toml
[patch."https://github.com/LiGoldragon/harness-nexus-library"]
harness-nexus-library = { path = "/path/to/checkout" }
```

and remove it before committing.
