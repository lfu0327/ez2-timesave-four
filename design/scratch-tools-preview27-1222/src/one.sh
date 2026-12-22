#!/bin/bash
# one.sh <run dir> <script path in tree> <Linux|Darwin|MINGW64_NT-10.0> <record file> [bash opts]: run one script with stand-ins only
S=/home/user/seat2
cd "$1" || exit 90
mkdir -p "$4.tmp"
env -i HOME="$4.tmp" TMPDIR="$4.tmp" TMP="$4.tmp" LANG=C.UTF-8 USER=x PATH="$S/stub:$S/safe" BASH_ENV="$S/src/benv.sh" KREC="$4" FAKE_UNAME="$3" WALK_BROWSER=x WALK_OUT="$4.tmp/w" $EXTRA_ENV \
  /usr/bin/timeout -k 2 40 /usr/bin/bash ${5:-} "$2" >"$4.out" 2>"$4.err" </dev/null
echo $? > "$4.rc"
rm -rf "$4.tmp"
d=$(/usr/bin/git status --porcelain | head -5); [ -z "$d" ] || { echo "$d" > "$4.dirty"; /usr/bin/git checkout -q -f; /usr/bin/git clean -fdq; }
