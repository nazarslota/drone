# Contributing

## Commit messages

Every commit follows [Conventional Commits 1.0.0](https://www.conventionalcommits.org/en/v1.0.0/):

```text
<type>(<scope>)!: <description>

<body>

<footer>
```

Only `type` and `description` are required. The header line stays within 72 characters.

### Type

| Type       | Use it for                                                          |
| ---------- | ------------------------------------------------------------------- |
| `feat`     | New firmware behavior or a new `cargo xtask` command                |
| `fix`      | A bug fix                                                           |
| `perf`     | Faster code, or less RAM or flash, with the same behavior           |
| `refactor` | A code change that neither fixes a bug nor adds a feature           |
| `test`     | Tests and test firmware in `firmware/examples/`                     |
| `docs`     | README, CONTRIBUTING, doc comments and code comments                |
| `style`    | Formatting only (`cargo fmt`)                                       |
| `build`    | `Cargo.toml`, `Cargo.lock`, the toolchain version, `build.rs`       |
| `ci`       | `.github/workflows/`                                                |
| `chore`    | Anything else: `.gitignore`, editor configs, the PR template        |
| `revert`   | Undoing an earlier commit (see [Reverts](#reverts))                 |

A commit that fits two types gets the one a reader of `git log` cares about more: a bug fix that also renames a variable is `fix`.

### Scope

The part of the repository the commit changes, in lowercase:

- `firmware` or `xtask` for changes across a whole project.
- The module name for changes inside one module of the firmware: `led`, `motors`, `imu`.
- `deps` for dependency updates, together with `build`: `build(deps): ...`.

Leave the scope out when the change has no single area, e.g. `ci: ...` or `docs: ...`.

### Description

- Imperative mood, as in "this commit will ...": `add`, not `added` or `adds`.
- Lowercase first letter, no period at the end.
- Describes the change as someone who flashes the firmware or runs the tool sees it.

### Body

Optional. Separate it from the header with a blank line and wrap it at 72 characters. Explain why the change is needed and what it affects. The diff already shows how.

### Breaking changes

A change is breaking when existing hardware or setup stops working without action from you:

- a pin, a wire or a part moves or changes;
- a `cargo xtask` command or its arguments change;
- a setup step changes, e.g. a new toolchain version.

Mark it with `!` after the type or scope, and describe the action in a `BREAKING CHANGE:` footer.

### Footers

One per line, after the body and a blank line:

- `BREAKING CHANGE: <what breaks and what to do>`
- `Closes #12` closes issue 12 when the commit reaches `main`.
- `Refs: #12` links issue 12 without closing it.

### Reverts

`git revert` writes `Revert "<header>"`. Change it to `revert: <original header>` and keep the line `This reverts commit <hash>.` in the body.

### Examples

```text
feat(led): drive the RGB LED through RMT
```

```text
fix(firmware): stop motors on panic in debug builds

The debug panic handler spins forever and leaves the motor pins as
they were, so the motors kept running after a panic.
```

```text
build(deps): update esp-hal to 1.3.0
```

```text
feat(motors)!: move motor 4 from GPIO9 to GPIO10

BREAKING CHANGE: move the motor 4 MOSFET gate wire to GPIO10 before
flashing.
```

## Branches

Name a branch `<type>/<short-description>` in lowercase with hyphens, e.g. `feat/rgb-led` or `fix/panic-motor-stop`. GitHub deletes it after the merge (`.github/workflows/delete-merged-branch.yml`).

## Pull requests

- **Title** uses the commit header format: `feat(led): drive the RGB LED through RMT`. GitHub turns it into the merge commit title on `main`, as `feat(led): drive the RGB LED through RMT (#12)`.
- **Description** follows the template in `.github/pull_request_template.md`.
- **One topic per pull request.** If the description needs "and also", split it.
- **Merge** with a merge commit. The repository allows no squash or rebase merges, so every commit of the branch lands on `main` as it is: each one follows the format above. Clean up the branch history (`git commit --fixup`, `git rebase --autosquash`) before you merge.
- **CI** must pass before the merge.
