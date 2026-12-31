# drone

Bare-metal Rust firmware for a brushed micro quadcopter on an ESP32-S3. It talks
to the chip's hardware through `esp-hal`, and its tasks run on the Embassy
executor from `esp-rtos`.

For now the firmware logs the build, the chip and the reset reason at startup,
then waits. The drone uses a Seeed XIAO ESP32-S3, and tests run on an ESP32-S3
DevKitC-1.

## Setup

The ESP32-S3 has an Xtensa CPU, and the official Rust compiler can't build for
Xtensa. `espup` installs Espressif's fork of the compiler as the `esp`
toolchain, and `firmware/rust-toolchain.toml` selects it inside `firmware/`.
`xtask` builds with your default stable toolchain.

So far the project builds on macOS. The Linux and Windows steps follow the espup
and espflash docs, and nobody has run them yet.

### 1. Install a C linker and rustup

macOS, with [Homebrew](https://brew.sh). Homebrew keeps rustup off PATH (it
would clash with the `rust` formula), so add rustup and the folder
`cargo install` writes to:

```sh
xcode-select --install
brew install rustup
echo 'export PATH="/opt/homebrew/opt/rustup/bin:$HOME/.cargo/bin:$PATH"' >> ~/.zshrc
source ~/.zshrc
rustup default stable
```

On an Intel Mac, Homebrew lives in `/usr/local` instead of `/opt/homebrew`.

Linux (Ubuntu or Debian; on Fedora, install `gcc` with `dnf`):

```sh
sudo apt-get install -y gcc build-essential curl pkg-config
curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh
```

Windows: download `rustup-init.exe` from <https://rustup.rs> and run it. Let it
install the Visual Studio C++ build tools when it asks.

### 2. Install the Xtensa toolchain and espflash

The same on every OS. Pin the toolchain version so a second machine gets the
same compiler:

```sh
cargo install espup --locked
espup install --targets esp32s3 --toolchain-version 1.100.0.0
cargo install espflash --locked
```

### 3. Put the Xtensa linker on PATH

`espup` writes `~/export-esp.sh` on macOS and Linux. Load it from your shell
config, or `firmware/build.rs` stops the build because it can't find the linker.

macOS (zsh):

```sh
echo '[ -f "$HOME/export-esp.sh" ] && source "$HOME/export-esp.sh"' >> ~/.zshrc
```

Linux (bash):

```sh
echo '[ -f "$HOME/export-esp.sh" ] && source "$HOME/export-esp.sh"' >> ~/.bashrc
```

Windows: `espup` sets the variables for you. Open a new terminal.

### 4. Connect the board

The ESP32-S3 DevKitC-1 has two USB ports. Use the one labeled USB: it goes
straight into the chip and needs no driver.

- macOS: nothing to do.

- Linux: add yourself to the group that owns the serial port, then log out and
  back in. On Ubuntu, Debian and Fedora the group is `dialout`, on Arch it's
  `uucp`:

  ```sh
  sudo usermod -a -G dialout $USER
  ```

- Windows: the board shows up as a COM port.

`espflash list-ports` shows whether your computer sees the board.

Tested with rustc 1.100.0.0 (esp), espup 0.19.0 and espflash 4.7.0.

## Number types on the ESP32-S3

The ESP32-S3 has 32-bit registers and an FPU that only handles `f32`. Wider
types still compile, but they cost more. These counts come from compiling one
function per operation for this chip and reading the assembly:

| Operation | 32-bit (`i32`, `f32`) | 64-bit (`i64`, `f64`)                   | 128-bit (`u128`)            |
| --------- | --------------------- | --------------------------------------- | --------------------------- |
| int add   | 1 instruction         | 9                                       | 29                          |
| int mul   | 1                     | 8                                       | 69                          |
| int div   | 11                    | software call (`__divdi3`, `__udivdi3`) | software call (`__udivti3`) |
| float add | 1 (`add.s` on FPU)    | software call (`__adddf3`)              | n/a                         |

In the flight control loop, use `f32` and `i32`. Keep `u64` for time: esp-hal
counts microseconds in `u64`, and a `u32` count overflows after 71.6 minutes. A
float literal without a type, like `let x = 2.5;`, becomes `f64`, so write
`2.5_f32` or give the variable a type.

## Commands

Run these from the repository root. `cargo xtask` with no command prints the
list.

| Command               | What it does                                                                    |
| --------------------- | ------------------------------------------------------------------------------- |
| `cargo xtask build`   | Builds the firmware into `firmware/target/xtensa-esp32s3-none-elf/debug/drone`. |
| `cargo xtask flash`   | Writes the firmware to a board on USB and prints its output. Ctrl+C stops it.   |
| `cargo xtask doc`     | Builds docs for the exact crate versions in use. `--open` shows them.           |
| `cargo xtask fmt`     | Formats `core/`, `firmware/` and `xtask/` with rustfmt.                         |
| `cargo xtask lint`    | Checks formatting with rustfmt, then runs clippy on `core/` and `firmware/`.    |
| `cargo xtask monitor` | Prints the board's output without flashing.                                     |
| `cargo xtask test`    | Runs the tests of `core/` on your computer. No board needed.                    |

`build`, `flash`, `doc`, `lint` and `test` pass extra arguments on to cargo. A
debug build stops the chip after a panic so the message stays on screen. A
release build (`cargo xtask build --release`) restarts the chip.

Plain `cargo build` inside `firmware/` works too.

## Files

The repository holds three Cargo projects. `firmware/` builds for the chip.
`core/` holds the code that does not depend on the chip, and its tests run on
your computer. `xtask/` builds for your computer and runs the commands above.
They sit in separate folders because Cargo applies a `.cargo/config.toml` to
everything under its folder, and rustup does the same with
`rust-toolchain.toml`. Inside `firmware/`, `xtask` would get the chip target and
the `esp` toolchain.

- `.cargo/config.toml`: defines the `cargo xtask` alias.
- `xtask/src/main.rs`: the commands.
- `core/src/quad.rs`: `Quad`, one value per motor, named by its place on the
  frame.
- `core/src/drivers/motors.rs`: the motor driver. It turns a throttle from 0.0
  to 1.0 into a PWM duty cycle.
- `firmware/src/bin/main.rs`: the firmware. It sets up the parts below and runs
  them.
- `firmware/src/lib.rs`: the list of the firmware's modules.
- `firmware/src/logging.rs`: sends log output to both serial ports of the
  DevKitC-1.
- `firmware/src/motors.rs`: sets up PWM on the motor pins and connects the motor
  driver to them.
- `firmware/examples/motors.rs`: test firmware for the motor pins. Take the
  props off, then run `cargo xtask flash --example motors`.
- `firmware/.cargo/config.toml`: chip target, `build-std`, and `espflash` as the
  runner for `cargo run`.
- `firmware/build.rs`: passes the `linkall.x` memory layout to the linker and
  explains common linker errors.
- `firmware/rust-toolchain.toml`: selects the `esp` toolchain.
- `firmware/.clippy.toml`: makes clippy flag functions that use over 1 KB of
  stack.
- `firmware/rustfmt.toml`: makes rustfmt split `use` lines into std, external
  crates and `crate::`.
- `.zed/`, `.vscode/`: point rust-analyzer at all three projects.
- `CONTRIBUTING.md`: commit message, branch and pull request rules.
- `.github/pull_request_template.md`: the form GitHub fills a new pull request
  description with.
- `.github/workflows/ci.yml`: on every push to `main` and every pull request,
  GitHub runs `cargo xtask lint` (warnings fail the run), `cargo xtask test` and
  a release build.
- `.github/workflows/delete-merged-branch.yml`: deletes a pull request's branch
  on GitHub after the merge.
- `LICENSE-MIT`, `LICENSE-APACHE`: the two licenses, see below.

## License

Licensed under either of [Apache License, Version 2.0](LICENSE-APACHE) or
[MIT license](LICENSE-MIT) at your option.

Unless you explicitly state otherwise, any contribution intentionally submitted
for inclusion in this project by you, as defined in the Apache-2.0 license,
shall be dual licensed as above, without any additional terms or conditions.
