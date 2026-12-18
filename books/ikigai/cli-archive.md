**macOS on Apple silicon.** To skip the build, download the `aarch64-apple-darwin.tar.gz`
archive and its matching `.sha256` file from the
[ikigai-cli releases](https://github.com/ikigai-rs/ikigai-cli/releases).
In a directory containing just those two files, verify the archive's SHA-256 checksum.

```bash
shasum -a 256 -c *.sha256
```

Continue only if the archive's name is followed by `OK`. Extract the archive.

```bash
tar -xzf *.tar.gz
```

Move the extracted `ikigai` executable to a directory on your `PATH`.
