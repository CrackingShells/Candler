# Independent review of the version rules (77c68616...f7b527b4)

One reviewer who wrote none of the change attacked the seven targets of the leaf. Findings are most severe first; "ran" means shown by running something, "read" means from the source only.

## Findings and what was done

| # | Finding | Shown by | Outcome |
|---|---|---|---|
| 1 | A breaking release of the harness or the schemas moves the crates that expose their types by a patch, so `cargo update` can stop a third party's build. The rule in CONTRIBUTING (mark the dependent's commit) could not be followed: no commit touches the dependent | read; then seen in the rehearsal, case C | The pull request that breaks raises the dependent's number by hand; CONTRIBUTING, §When a break reaches a dependent's public types. No check enforces it |
| 2 | Libraries require siblings by two numbers, so a project locked on an older sibling that updates one crate may lack an item | read | Accepted in the plan; now stated for library users in CONTRIBUTING |
| 3 | A `feat` and its exact revert change no package, cut no tag and stay in the range, so a later refactor alone is released | ran (script), rehearsal case B | Harmless; stated in CONTRIBUTING |
| 4 | On macOS a process whose binary was replaced while it started reads the new file at `current_exe()`, and can record a passing control under the new build's key. On Linux the read fails and the job is refused | ran on macOS, read for Linux | The key also holds the commit compiled into the program |
| 5a | Nothing guarded "`candler` names every published crate by three numbers" | read | New check in the `package` job, seen red on both ways to break it |
| 5b | The release script's guard stayed green when only a commit's first file was read, and one of its Bite lines was false | ran | Cases added, each seen red |
| 5c | The control guard reached only the key function, not the code that reads the executable | read | See the `control_key` leaf |
| 6 | The harness capability page quoted the `candler-harness` number, though its table is what the drivers answer | read | The page quotes the core line, which moves with every driver release |
| 7 | The script misses a fix followed by a rename of its crate's directory before any release, a breaking change to the root `LICENSE` alone, and a fix made only inside a merge commit | ran | Left: each ships with the next release |
| 8 | The tags `candler-harness*@0.26.1` do not exist, so the first compare link of each harness changelog leads nowhere | read | Cosmetic; tags are Eliott's to cut |

## There before this change

- If publishing fails after the version commit is pushed, a later breaking commit to the unpublished crate does not raise its pending number.
- Re-running a failed release job after `main` moved publishes nothing and ends green.
- A push with `[skip ci]` puts a pending release off to the next push.

## Verdict per target

| Target | Verdict |
|---|---|
| A fix that never reaches `cargo install --locked candler` | Held; now guarded (5a) |
| A release skipped in silence | Script errors held (exit 2 fails the job); misses in 7 |
| A crate published against a sibling lacking its code | Held for `candler`; 1 and 2 for the libraries |
| A tag that exists for an unpublished version | Held |
| A control record reused by code that did not write it | Broken on macOS (4), fixed |
| A document still stating the old rule | One wrong stamp (6), fixed |
| A guard green with its code reverted | Broken (5), fixed |
