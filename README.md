# pure-bigint

[![crates.io](https://img.shields.io/badge/crates.io-v0.5.2-orange)](https://crates.io/crates/pure-bigint)
[![docs](https://img.shields.io/badge/docs-passing-green)](https://docs.rs/pure-bigint)
[![rustc](https://img.shields.io/badge/rustc-1.60%2B-orange)](https://rust-lang.github.io/rfcs/2495-min-rust-version.html)
[![master](https://img.shields.io/badge/master-passing-green)](https://github.com/rust-pure/pure-bigint/actions/workflows/main.yaml)

`BigInt` and `BigUint` big integer types for Rust.

[Daniel Miller](https://github.com/danielmiller315)

## Usage

Add this to your `Cargo.toml`:

```toml
[dependencies]
pure-bigint = "0.5"
```

## Features

The `std` crate feature is enabled by default, and is mandatory before Rust
1.36 and the stabilized `alloc` crate.  If you depend on `pure-bigint` with
`default-features = false`, you must manually enable the `std` feature yourself
if your compiler is not new enough.

### Random Generation

`pure-bigint` supports the generation of random big integers when either of the
`rand_0_9` or `rand_0_10` features are enabled. For example:

```toml
rand = "0.10"
pure-bigint = { version = "0.5", features = ["rand_0_10"] }
```

Note that you must use the same version of `rand` as the feature you enable.

You can instead use `rand_core_0_9` or `rand_core_0_10` for a more restricted
subset.

## Releases

Release notes are available in [RELEASES.md](RELEASES.md).

## Compatibility

The `pure-bigint` crate is tested for rustc 1.60 and greater.

## Alternatives

While `pure-bigint` strives for good performance in pure Rust code, other
crates may offer better performance with different trade-offs.  The following
table offers a brief comparison to a few alternatives.

| Crate             | License           | Min rustc | Implementation | Features |
| :---------------  | :---------------- | :-------- | :------------- | :------- |
| **`pure-bigint`**  | MIT OR Apache-2.0 | 1.60      | pure rust | dynamic width, number theoretical functions |
| [`awint`]         | MIT OR Apache-2.0 | 1.70      | pure rust | fixed width, heap or stack, concatenation macros |
| [`bnum`]          | MIT OR Apache-2.0 | 1.87      | pure rust | fixed width, parity with Rust primitives including floats |
| [`crypto-bigint`] | MIT OR Apache-2.0 | 1.85      | pure rust | fixed width, stack only |
| [`ibig`]          | MIT OR Apache-2.0 | 1.49      | pure rust | dynamic width, number theoretical functions |
| [`rug`]           | LGPL-3.0+         | 1.85      | bundles [GMP] via [`gmp-mpfr-sys`] | all the features of GMP, MPFR, and MPC |

[`awint`]: https://crates.io/crates/awint
[`bnum`]: https://crates.io/crates/bnum
[`crypto-bigint`]: https://crates.io/crates/crypto-bigint
[`ibig`]: https://crates.io/crates/ibig
[`rug`]: https://crates.io/crates/rug

[GMP]: https://gmplib.org/
[`gmp-mpfr-sys`]: https://crates.io/crates/gmp-mpfr-sys

## License

Licensed under either of

 * [Apache License, Version 2.0](http://www.apache.org/licenses/LICENSE-2.0)
 * [MIT license](http://opensource.org/licenses/MIT)

at your option.

### Contribution

Unless you explicitly state otherwise, any contribution intentionally submitted
for inclusion in the work by you, as defined in the Apache-2.0 license, shall be
dual licensed as above, without any additional terms or conditions.
