//! Project commands. Run them from the repository root as `cargo xtask
//! <command>`.

use std::path::{Path, PathBuf};
use std::process::{Command, ExitCode};

use clap::{Parser, Subcommand};

/// `#[derive(Parser)]` generates the code that reads the command line
/// into this struct, and the `--help` text from the doc comments below.
#[derive(Parser)]
#[command(
    bin_name = "cargo xtask",
    about = "Project commands for the drone firmware"
)]
struct Cli {
    #[command(subcommand)]
    task: Task,
}

/// `#[derive(Subcommand)]` turns each variant into a command: `Build`
/// becomes `build`.
#[derive(Subcommand)]
enum Task {
    /// Build the firmware into
    /// firmware/target/xtensa-esp32s3-none-elf/debug/drone
    Build {
        /// Extra arguments for cargo, e.g. --release
        #[arg(trailing_var_arg = true, allow_hyphen_values = true)]
        cargo_args: Vec<String>,
    },
    /// Build, write the firmware to the board over USB, and print its output
    /// (Ctrl+C to stop)
    Flash {
        /// Extra arguments for cargo, e.g. --release
        #[arg(trailing_var_arg = true, allow_hyphen_values = true)]
        cargo_args: Vec<String>,
    },
    /// Build the docs for the firmware and the exact crate versions it uses
    Doc {
        /// Extra arguments for cargo, e.g. --open
        #[arg(trailing_var_arg = true, allow_hyphen_values = true)]
        cargo_args: Vec<String>,
    },
    /// Format the code of core/, firmware/ and xtask/ with rustfmt
    Fmt,
    /// Check formatting with rustfmt, then look for suspicious code with clippy
    Lint {
        /// Extra arguments for cargo, e.g. --release
        #[arg(trailing_var_arg = true, allow_hyphen_values = true)]
        cargo_args: Vec<String>,
    },
    /// Print what the board outputs without writing new firmware
    Monitor,
    /// Run the tests of core/ on this computer
    Test {
        /// Extra arguments for cargo, e.g. duty to run only matching tests
        #[arg(trailing_var_arg = true, allow_hyphen_values = true)]
        cargo_args: Vec<String>,
    },
}

fn main() -> ExitCode {
    // On a typo or a missing command, parse() prints the error and help, then
    // exits.
    let cli = Cli::parse();

    let firmware = project_dir("firmware");
    let ok = match cli.task {
        Task::Build { cargo_args } => cargo(&firmware, "build", &cargo_args),
        Task::Flash { cargo_args } => cargo(&firmware, "run", &cargo_args),
        Task::Doc { cargo_args } => cargo(&firmware, "doc", &cargo_args),
        Task::Fmt => fmt(&[]),
        Task::Lint { cargo_args } => lint(&cargo_args),
        Task::Monitor => run(Command::new("espflash").args(["monitor", "--chip", "esp32s3"])),
        Task::Test { cargo_args } => cargo(&project_dir("core"), "test", &cargo_args),
    };

    if ok {
        ExitCode::SUCCESS
    } else {
        ExitCode::FAILURE
    }
}

/// Runs `cargo fmt` with `args` in every project. The repository root has no
/// Cargo.toml, so a plain `cargo fmt` there finds nothing to format.
fn fmt(args: &[String]) -> bool {
    let mut ok = true;
    for project in ["core", "firmware", "xtask"] {
        ok &= cargo(&project_dir(project), "fmt", args);
    }
    ok
}

/// Runs every check, even after one fails, so you see all problems at once.
fn lint(clippy_args: &[String]) -> bool {
    let mut ok = fmt(&["--check".to_string()]);
    // `--all-targets` checks the tests too.
    let core_args = [&["--all-targets".to_string()], clippy_args].concat();
    ok &= cargo(&project_dir("core"), "clippy", &core_args);
    // Everything but the tests: they need std, which the chip doesn't have.
    let targets = ["--lib", "--bins", "--examples"].map(String::from);
    let firmware_args = [&targets, clippy_args].concat();
    ok &= cargo(&project_dir("firmware"), "clippy", &firmware_args);
    ok
}

/// Runs a cargo subcommand inside `dir`, so cargo picks up that project's
/// rust-toolchain.toml and .cargo/config.toml: for firmware/ the `esp`
/// toolchain and the chip target.
fn cargo(dir: &Path, subcommand: &str, args: &[String]) -> bool {
    let mut command = Command::new("cargo");
    command.arg(subcommand).args(args).current_dir(dir);
    // rustup sets RUSTUP_TOOLCHAIN to the toolchain that built xtask (your
    // default one). Left in place, it would override the project's
    // rust-toolchain.toml.
    command.env_remove("RUSTUP_TOOLCHAIN");
    run(&mut command)
}

/// Runs the command, waits for it to finish, and reports whether it succeeded.
fn run(command: &mut Command) -> bool {
    match command.status() {
        Ok(status) => status.success(),
        Err(error) => {
            eprintln!(
                "Could not start `{}`: {error}",
                command.get_program().to_string_lossy()
            );
            false
        }
    }
}

/// A folder in the repository, e.g. `project_dir("firmware")`.
fn project_dir(path: &str) -> PathBuf {
    // CARGO_MANIFEST_DIR is xtask/, fixed at compile time, so this works from
    // any folder.
    Path::new(env!("CARGO_MANIFEST_DIR")).join("..").join(path)
}
