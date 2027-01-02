**Without a compiler.** Each `ikigai-cli` release carries a ready-built `ikigai` for macOS on
Apple silicon (`aarch64-apple-darwin`), Linux on x86_64 (`x86_64-unknown-linux-gnu`) and Linux on
ARM (`aarch64-unknown-linux-gnu`). The Linux builds need glibc 2.28 or newer. These builds have
the `quic` and `rocksdb` features, and not `web`. If you have
[cargo-binstall](https://github.com/cargo-bins/cargo-binstall), it downloads the archive for your
machine and puts `ikigai` beside the binaries Cargo installs:

```bash
cargo binstall ikigai-cli
```

Or download the archive yourself. Pick the `.tar.gz` for your machine and its matching `.sha256`
file from the [ikigai-cli releases](https://github.com/ikigai-rs/ikigai-cli/releases). In a
directory containing just those two files, verify the archive's SHA-256 checksum.

```bash
shasum -a 256 -c *.sha256
```

Continue only if the archive's name is followed by `OK`. Extract the archive.

```bash
tar -xzf *.tar.gz
```

Move the extracted `ikigai` executable to a directory on your `PATH`.
