**Building from source** takes several minutes because Cargo compiles RocksDB, a C++
library. You need [Rust and Cargo](https://rustup.rs/), a C++ compiler and the C++
standard library headers, and libclang. The RocksDB bindings use bindgen, which loads
libclang at build time. Follow the steps for your system before running Cargo.

- **Debian, Ubuntu or Pop!_OS** — Install the compiler, headers and libclang.

  ```bash
  sudo apt install build-essential libclang-dev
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

- **Fedora** — Install the compiler and libclang.

  ```bash
  sudo dnf install gcc-c++ clang-devel
  ```

- **macOS** — Install the Xcode Command Line Tools, which include libclang.

  ```bash
  xcode-select --install
  ```

- **Other Linux distributions** — Install a C++ compiler, its standard library headers and
  libclang using your distribution's packages.
- **Windows** — Install the Visual Studio C++ Build Tools and LLVM (libclang).

**If the build fails** with `fatal error: 'memory' file not found` or
`fatal error: 'cstdint' file not found`, the compiler is missing the C++ standard
library headers. Install the headers for your system as described above, then retry
the Cargo command.

An error mentioning `Unable to find libclang` means libclang is missing; install it as
described above. If libclang is installed in an unusual location, set `LIBCLANG_PATH`
to the directory containing it, then retry the Cargo command.
