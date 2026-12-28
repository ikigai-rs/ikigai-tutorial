**Building from source** takes a few minutes. You need [Rust and Cargo](https://rustup.rs/) and a
C compiler. The default build has no C++ in it: since `ikigai-cli` 0.8 the RocksDB store is the
optional `rocksdb` feature, and nothing in this book needs it. Install a C compiler for your system
before running Cargo.

- **Debian, Ubuntu or Pop!_OS** — Install the compiler and its tools.

  ```bash
  sudo apt install build-essential
  ```

- **Fedora** — Install the compiler.

  ```bash
  sudo dnf install gcc
  ```

- **macOS** — Install the Xcode Command Line Tools.

  ```bash
  xcode-select --install
  ```

- **Other Linux distributions** — Install a C compiler using your distribution's packages.
- **Windows** — Install the Visual Studio C++ Build Tools, which hold Microsoft's C compiler.

**Keeping a durable store.** The `rocksdb` feature adds the RocksDB store that the browse archive
(`browse.root`) keeps its data in; the `store` feature, for `store = true`, includes it. A build
without it refuses to start where `browse.root` applies, and says to reinstall. Add `rocksdb` to
the features you install with, for example `--features rocksdb` or `--features quic,web,rocksdb`.
RocksDB is a C++ library, so that build also needs a C++ compiler, the C++ standard library
headers and libclang (for Debian and Ubuntu, `sudo apt install build-essential libclang-dev`; for
Fedora, `sudo dnf install gcc-c++ clang-devel`; on macOS, the Command Line Tools have both). If it
fails with `fatal error: 'memory' file not found`, the C++ headers are missing; with
`Unable to find libclang`, libclang is missing or needs `LIBCLANG_PATH` set to its directory.
