#!/bin/sh
# Stop a change that brings a new security problem.
#
# It scans the code before the change, then after it, and compares the two. Old
# problems do not stop you, only new ones. Both scans use clean copies, so your
# own files stay as they are.
#
#   scripts/gate.sh TOOL PROJECT BEFORE AFTER FAIL_ON [FOLDER_TO_SKIP ...]
#   scripts/gate.sh target/release/ferrobreach . main HEAD high lab
#
# Without BEFORE ("") every open problem counts as new.
# The answer: 0 nothing new, 2 something new, 1 the scan did not work.
set -eu

if [ $# -lt 5 ]; then
    sed -n '2,/^set/s/^# \{0,1\}//p' "$0" >&2
    exit 1
fi
stop() {
    echo "Stopped: $1" >&2
    exit 1
}

case $1 in
    */*) tool=$(cd "$(dirname "$1")" && pwd)/$(basename "$1") ;;
    *) tool=$1 ;;
esac
project=$2
before=$3
after=$4
fail_on=$5
shift 5

# Settings of this computer could start other programs while Git copies files.
unset CLICOLOR_FORCE
export NO_COLOR=1
export GIT_CONFIG_GLOBAL=/dev/null GIT_CONFIG_SYSTEM=/dev/null
unset GIT_DIR GIT_WORK_TREE GIT_INDEX_FILE GIT_OBJECT_DIRECTORY

project=$(cd "$project" && pwd) || stop "there is no folder $project"
# In a build server the files can belong to another user.
ask() { git -c "safe.directory=$project" -C "$project" "$@"; }
# `git -c` does not reach this setting, but the environment does.
export GIT_CONFIG_COUNT=1 GIT_CONFIG_KEY_0=safe.directory GIT_CONFIG_VALUE_0="$project"

[ "$(ask rev-parse --is-shallow-repository)" = false ] ||
    stop "this copy has only a part of the history. Use fetch-depth: 0"
after=$(ask rev-parse --verify --end-of-options "$after^{commit}") ||
    stop "I don't know the commit after the change"
if [ -n "$before" ]; then
    before=$(ask rev-parse --verify --end-of-options "$before^{commit}") ||
        stop "I don't know the commit before the change"
    # Where the change began. Newer work of others is not part of it.
    before=$(ask merge-base "$before" "$after") ||
        stop "the two commits have no common past"
fi
objects=$(ask rev-parse --path-format=absolute --git-path objects)

skip=
for folder in "$@"; do
    case $folder in
        "" | *[!A-Za-z0-9._/@\ -]*) stop "a folder to skip has a sign that I don't allow" ;;
    esac
    skip="$skip\"$folder\", "
done

work=$(mktemp -d)
trap 'rm -rf "$work"' EXIT
trap 'exit 1' HUP INT TERM

# A clean copy of one commit, with its history and nothing else.
copy() {
    mkdir -p "$work/$1"
    git init -q "$work/$1/code"
    echo "$objects" >"$work/$1/code/.git/objects/info/alternates"
    git -C "$work/$1/code" -c advice.detachedHead=false checkout -q --detach "$2"
    cat >"$work/$1/scope.toml" <<END
owner = "the gate"
expires = "$(($(date -u +%Y) + 1))-12-31"

[[target]]
name = "change"
code = ["code"]
skip_code = [$skip]
END
}
scan() {
    from=$1
    shift
    "$tool" --scope "$work/$from/scope.toml" --data "$work/data" \
        scan change --only code "$@" >"$work/$from.txt"
}

if [ -n "$before" ]; then
    echo "Before the change: $before"
    copy before "$before"
    scan before || stop "the scan before the change did not work"
fi
echo "After the change:  $after"
copy after "$after"
answer=0
scan after --fail-on "$fail_on" || answer=$?

# The log of a public project is public. So it shows only what is new, and the
# names of files in it can't give orders to GitHub.
quiet=
if [ "${GITHUB_ACTIONS:-}" = true ]; then
    quiet=$(od -An -N16 -tx1 /dev/urandom | tr -d ' \n')
    echo "::stop-commands::$quiet"
fi
sed -n '/^GATE /,$p' "$work/after.txt"
[ -z "$quiet" ] || echo "::$quiet::"
case $answer in
    0) ;;
    2) echo "See everything on your own computer: ferrobreach scan" ;;
    *) stop "the scan after the change did not work" ;;
esac
exit "$answer"
