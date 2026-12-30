# TinyASR, a trimmed copy

This is the library from [dkaraush/tinyasr](https://github.com/dkaraush/tinyasr), commit `c2e03f26442ab2e4b9e14c3919a85eede2f86d84`,
under the [Apache License 2.0](LICENSE). It turns speech into text and tells a voice from other sounds.

It is a copy because that repository is about 2 GB, and the package with the same name on crates.io is an older version
with another license.

Left out: the C interface, the runtime for systems without the standard library, language detection, the models, the
benchmarks and the original README. In `src/lib.rs` the modules and the example for those parts are gone; some comments
and one error text still mention language detection. `src/tinypar.rs` has no tests, because most of them read files we don't have.
`Cargo.toml` is shorter and switches off warnings about unused code, and `rustfmt.toml` keeps our formatter away. Every
other file in `src` is unchanged.
