**Building from source** takes several minutes because Cargo compiles RocksDB, a C++
library. You need [Rust and Cargo](https://rustup.rs/), a C++ compiler and the C++
standard library headers. Follow the steps for your system before running Cargo.

- **Debian, Ubuntu or Pop!_OS** — Install the compiler and headers.

  ```bash
  sudo apt install build-essential
  ```

  Check which compiler `c++` runs.

  ```bash
  c++ --version
  ```

  If it reports Clang, check which GCC installation Clang selected.

  ```bash
  clang++ -v
  ```

  For Clang, install `libstdc++-N-dev` with the GCC major version in place of `N`. For example,
  if the “Selected GCC installation” path ends in `/14`, run

  ```bash
  sudo apt install libstdc++-14-dev
  ```

- **Fedora** — Install the `gcc-c++` package.

  ```bash
  sudo dnf install gcc-c++
  ```

- **macOS** — Install the Xcode Command Line Tools.

  ```bash
  xcode-select --install
  ```

**If the build fails** with `fatal error: 'memory' file not found` or
`fatal error: 'cstdint' file not found`, the compiler is missing the C++ standard
library headers. Install the headers for your system as described above, then retry
the Cargo command.
