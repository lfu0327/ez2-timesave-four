# Second list of the knives at 3373c76755793ca4dbd21ab1f6c9ecf4f33129cc

Tree 8c998b7e27ba33cf63ce274e8b0835d08501fa86. Not looked at: /home/user/seat1, /home/user/tgt, the repo's own readers.

## How it was read
1. Each of the 1,017 scripts (out/scripts.txt) was really run by bash in a throwaway copy of the tree (four copies, same tree hash), three times: `uname -s` answers Linux, Darwin, MINGW64_NT-10.0.
2. PATH held only stand-ins (src/stub.rs: python3 cargo node git uname kill ssh curl codesign perl ...; they write their arguments down and answer 0) and links to plain text tools. bash's own `kill` was switched off. Each run was in its own network and process space (`unshare -n -p -f`), 40 s limit. No run timed out; the copies were unchanged after each run.
3. The 39 workflow steps with a knife.py call were cut out by a small reader (src/wf.rs) and run the same way with `bash --noprofile --norc -eo pipefail`; the step's `if:` / the job's machine says on which system it is reached (`reached` for kind inline is by that text, not by uname).
4. src/an.rs puts the three runs of a file together, and looks each knife up in the source with its own Rust cutter (module trees of 57 packages, 455 targets, 10,216 tests, `#[path]`, `include!`, `cfg` on modules / files / functions / blocks, `ignore`, `if cfg!(..)` blocks and early returns): old text counted in the file, package / target / test looked for, systems worked out. A test that reads the changed file as text (`include_str!`) is not held back by where that code is compiled (25 knives).
5. Early returns inside the named tests were listed (src/early.rs, src/skips.rs) and read by hand; what came out of that is src/byhand.tsv and is marked "read by hand" in `why`.

Two scripts have a knife() of their own that patches the file itself (kind own): their knife() was replaced by a stand-in that writes the four words down. scripts/knives-errorcode.sh works its texts out with `python3 -I -c`; only those text snippets of the script itself went to the real python3. In the first round xtask/ci/closure-changed-test.sh and scripts/release/mainline-green-test.sh ran under the stand-ins (shell text checks on temporary files, no build, no network); their results are not used.

## Commands
    unshare -n -p -f --mount-proc bash src/all.sh <0..3> rec/a out/scripts.txt     # the scripts
    unshare -n -p -f --mount-proc bash src/wfrun.sh                                # inline steps, the three odd scripts
    bin/an tree rec out/steps.tsv out/scripts.txt /home/user/seat2 src/byhand.tsv  # LIST2, CONTROLS2, all counts below
    jq -r .kind LIST2.jsonl | sort | uniq -c        (same for class, can_run, reached)
    jq -r 'select(.why|contains("SUSPECT"))|.crate' LIST2.jsonl | sort | uniq -c
The throwaway copies run0..run3 were deleted afterwards; make them again (cp of tree, `git init`, commit) before the first two commands.

## Fields that need a word
- n: order of execution over the union of the three runs, controls not counted. For a workflow: order in the file, over all its steps; `step` and `line` are given too. line = the outermost line of the call.
- os_header / job: what the header says; crates/* without one = macos / rust. xtask/, scripts/ and inline knives have no reader for a header: "(none)" (inline: job = the workflow job).
- can_run "any" / "unix" = the code and the test are compiled there and no gate was seen; it was not run. Set-ups a test needs (node, python3, git, ssh, php, GNU find) are not judged. mac+windows is a value of its own (1 knife).

## Counts
Knives 19,262 (1,015 scripts 18,556; workflows 706). Controls 56 (55 `knife-control`, 1 = E0 of knives-errorcode.sh, which must miss).
kind: knife 18,515; inline 706 (aibd.yml 696, cloud-host.yml 6, ci.yml 4); own 39; build 2.
class: main 10,743; page 5,964; other 2,555. main = crates/aibd and its path dependencies without dev ones (28 crates, out/main-crates.txt), so tests of such a crate count as main.
page by command: cargo 5,897 (page_static 5,856), node 53, bash 14.
reached: all three 18,499; linux+macos 53; linux 29; macos 665; windows 15; linux+windows 1.
can_run: any 15,920; unix 3,023; mac_only 204; windows_only 78; linux_only 20; mac+windows 1; not checked 16.
No run ended in an error that cut a list short, but for the scripts named above that were run a second way.
Text cross-check (src/static.awk counts calls by text): of the 1,015 scripts with knives 956 the same; 54 differ by exactly their controls; 5 are calls the simple text count cannot see (functions that call functions, own knife()).

## Suspects
- 1,366 knives whose cargo command has no --lib / --bin / --test (R35 item 9 calls that red before the run). Each does name an existing test. By crate of the edited file: aib-cloud-host 796, aib-xtask 233, aib-drive 122, aib-knife 32, aib-own-gate 30, aib-mergecheck 25, aib-ledger 20, aib-idea 19, aib-review 18, aib-opinion 18, aib-cloud 15, aib-slice 11, aib-mergewatch 10, aib-cloud-cli 10, aib-core 3, aibd 2, no crate 2. List: out/suspects.tsv.
- glued words 0; no such test / target / package 0; old text not exactly once 0; old = new 0.

## Odd
- Header wider than where the knife can run. any -> not Windows: 77 knives in 22 scripts reached on Windows. unix -> Linux only: knives-cloud-host-sitecode-linux-001c4.sh #1-5 (reached on a Mac, the tests are cfg linux). unix, sorted by uname in the script: knives-any-file.sh #4 Linux, #5 Mac; #4 is also reached under Windows, where it cannot run (the header keeps it off). Header windows, can run anywhere: knives-winhold-win-9ad07.sh #3, knives-02-win4-windows.sh #3.
- scripts without `os=` run on macOS only by default: 1,258 knives with header macos can run anywhere, 1,715 on Mac or Linux.
- The same knife twice (4 pairs): knives-back-latest-b58db.sh #11 = knives-scroll-page-39ac5.sh #10; knives-stop-18992.sh #6 #11 #12 = knives-stop-any-18992.sh #1 #4 #5.
- 8 knives edit a file that is not compiled into what the command runs (out/soft.tsv). 5 are read as text by the test's own file. For knives-pv12five-fc7f9.sh #23 (page_tree.rs) apps/web/test/tree.test.cjs names the file; knives-aibd-spawn-list-18992.sh #2 #4: a source scan in xtask, not followed further.
- crates/aib-accept/knives/knives-by-hand-devflow-walk.sh (15) has job mac-by-hand: no CI job runs it.

## Knives found in other places (not in LIST2)
- tests/knives/test-mid-rebase.json (10 knives) and work-ledger.json (53 knives): spec files for the 1.x tool aib/tools/verify/knife.py.
- aib/tests/knife-i18n-runtime-74e8b-1015.sh: a 1.x script with its own knife() on a copied tree (its head says four knives).
- 234 Python files under aib/ name `aib_knife_copy` or a "knives" list (1.x tests that cut a copy); not listed one by one.
- scripts/check-core-purity.sh and check-sys-deps.sh have --self-test cases that add something forbidden to a copy; they name no test, so they are not counted.
- crates/aib-drive/KNIVES-*.md, aib-cireuse/KNIVES-s68b.md, aib-plan/KNIVES-s104.md: words about knives, not run by anything.

## Not checked
- the 15 knives of knives-by-hand-devflow-walk.sh: need a real browser given by hand (step names are in aib-accept-devflow.rs).
- knives-work-deny-claude-08de5.sh #1: can run on a Mac; Linux not settled.
- product code behind `cfg!()` held in a variable, or gated inside another function, is not followed; so "any"/"unix" can be too wide there. 143 "any" knives name tests that use PermissionsExt, /bin/sh or /bin/sleep somewhere (out/any-unixish.txt): Windows not proven.
- whether a knife bites at all: nothing was built or run.

## The reader tried on planted faults
In a copy of the tree, knives-01-settle.sh got: one knife taken out, one added, an old text that is nowhere, a test that does not exist, "-p aib-idea" as one word, a knife behind `uname = Darwin`, and the test itself made cfg(windows). All seven show up in the compare (out/bad/LIST2.jsonl): 7 knives became 11, the three bad ones are SUSPECT, the Darwin one is reached on macos only, the others turned windows_only.
