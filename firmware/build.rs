//! Build script. Cargo compiles this file for your computer and runs it before
//! it compiles the firmware. The same program has a second job: the linker runs
//! it when linking fails, and it prints a hint about the cause.

// The 1 KB stack limit in .clippy.toml is for the chip, this runs on the PC.
#![allow(clippy::large_stack_frames)]

use std::env;
use std::process::{self, Command};

/// The linker espup installs for the ESP32-S3, the one rustc calls for this
/// target.
const LINKER: &str = "xtensa-esp32s3-elf-gcc";

fn main() {
    // When the linker runs this program, it passes two arguments: the kind of
    // error and the missing name, e.g. `undefined-symbol _stack_start`.
    let args: Vec<String> = env::args().collect();
    if let [_, kind, name, ..] = args.as_slice() {
        explain_linker_error(kind, name);
        process::exit(0);
    }

    check_linker_on_path();
    set_git_sha();

    // esp-hal's linker script: it places code, data and the stack in the chip's
    // memory. Keep it after any other `-T` script.
    println!("cargo::rustc-link-arg=-Tlinkall.x");

    // linkall.x marks the code segment in flash (.text at 0x42000000) as
    // read-write-execute. GNU ld 2.39+ warns about such segments because on
    // a PC they let an attacker write code and run it. The ESP32-S3 runs
    // this segment from flash through a read-only cache and doesn't check
    // ELF permissions, so the warning only adds noise to every build.
    println!("cargo::rustc-link-arg=-Wl,--no-warn-rwx-segments");

    // Tell the linker to run this program on errors (handled at the top of
    // main).
    let this_program = env::current_exe().expect("Cargo always knows the build script path");
    println!(
        "cargo::rustc-link-arg=-Wl,--error-handling-script={}",
        this_program.display()
    );
}

/// Stops the build early with setup instructions if the Xtensa linker isn't on
/// PATH. Without this, the error would come later from rustc as a bare "linker
/// not found".
fn check_linker_on_path() {
    // Run this check again after PATH changes, e.g. once you load
    // export-esp.sh.
    println!("cargo::rerun-if-env-changed=PATH");

    if let Err(error) = Command::new(LINKER).arg("--version").output() {
        panic!(
            "Can't run the Xtensa linker `{LINKER}`: {error}.\n\n\
             macOS and Linux: load espup's paths with `source ~/export-esp.sh`.\n\
             Windows: open a new terminal after `espup install`.\n\
             No export-esp.sh? Run `espup install` first. See the Setup section in README.md."
        );
    }
}

/// Prints a hint for undefined symbols we know the cause of. Other errors pass
/// through.
fn explain_linker_error(kind: &str, name: &str) {
    if kind != "undefined-symbol" {
        return;
    }

    let hint = match name {
        "_stack_start" => "The linker script `linkall.x` is missing.",
        "malloc"
        | "calloc"
        | "free"
        | "realloc_internal"
        | "malloc_internal"
        | "calloc_internal"
        | "free_internal"
        | "get_free_internal_heap_size" => {
            "Something needs a heap. Add the `esp-alloc` dependency with its `compat` feature."
        }
        _ => return,
    };
    eprintln!("\n💡 {hint}\n");
}

/// Sets `GIT_SHA` to the commit hash, e.g. `62c0207` or `62c0207-dirty`.
fn set_git_sha() {
    for path in ["../.git/HEAD", "../.git/refs", "../.git/index", "src"] {
        println!("cargo::rerun-if-changed={path}");
    }

    let sha = git(&["rev-parse", "--short", "HEAD"]);
    let changes = git(&["status", "--porcelain", "--untracked-files=no"]);
    let version = match (sha, changes) {
        (Some(sha), Some(changes)) if changes.is_empty() => sha,
        (Some(sha), _) => format!("{sha}-dirty"),
        (None, _) => String::from("unknown"),
    };
    println!("cargo::rustc-env=GIT_SHA={version}");
}

/// Runs `git` and returns its trimmed output.
fn git(args: &[&str]) -> Option<String> {
    let output = Command::new("git").args(args).output().ok()?;
    if !output.status.success() {
        return None;
    }
    let text = String::from_utf8(output.stdout).ok()?;
    Some(text.trim().to_owned())
}
