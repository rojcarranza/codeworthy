#!/bin/sh
# Scans dod's standard, program and skill, at one commit, for the owner's own names (OPN-1).
#
#   names.sh [commit]     default HEAD
#
# The list is a file outside the repository, DOD_NAMES_FILE or else ~/.config/dod/names: one name
# a line, and a line starting with # is a comment. A name matches on one line, where no ASCII
# letter or digit runs on from it, so a short name does not match inside a longer word. ASCII
# letters match in either case and others only as written, and any run of blanks counts as one.
#
# The commit is read as text from Git's objects and none of its files is checked out or run, so
# it may come from a stranger. No line printed here quotes a name, because the host's log is public.
# Exit 0 no listed name, 1 found, 2 not run.
set -eu
# Bytes, so that every computer matches alike.
export LC_ALL=C

not_run() { echo "names: not run: $*" >&2; exit 2; }

TAB=$(printf '\t')
top=$(git rev-parse --show-toplevel) || not_run "this is not a Git repository"
top=$(cd "$top" && pwd -P)

list=${DOD_NAMES_FILE:-${HOME:-}/.config/dod/names}
if [ ! -f "$list" ] || [ ! -r "$list" ]; then
  not_run "there is no list of names to read. Write ~/.config/dod/names, or point DOD_NAMES_FILE at it"
fi
case "$(cd "$(dirname "$list")" && pwd -P)/" in
  "$top"/*) not_run "the list is inside the repository, and it must stay outside" ;;
esac

commit=$(git rev-parse -q --verify "${1:-HEAD}^{commit}") || not_run "there is no such commit to read"
cd "$top"

work=$(mktemp -d)
trap 'rm -rf "$work"' EXIT
trap 'exit 2' HUP INT TERM

# Some editors start a file with a byte order mark, which would become part of the first name.
awk 'NR == 1 { sub(/^\357\273\277/, "") }
  { gsub(/[ \t\r]+/, " "); gsub(/^ | $/, "") }
  $0 != "" && !/^#/' "$list" >"$work/names"
[ -s "$work/names" ] || not_run "the list holds no name"

git -c core.quotePath=false ls-tree -r "$commit" -- standard crates skill >"$work/tree" ||
  not_run "the commit's files could not be listed"
[ -s "$work/tree" ] || not_run "the commit holds no file under standard/, crates/ or skill/"

# Prints the number of each line of standard input that holds a listed name.
matches() {
  awk '
    FILENAME != "-" { name[++count] = tolower($0); next }
    {
      line = tolower($0)
      gsub(/[ \t\r]+/, " ", line)
      for (i = 1; i <= count; i++) {
        for (from = 1; (at = index(substr(line, from), name[i])); from = at + 1) {
          at += from - 1
          before = at > 1 ? substr(line, at - 1, 1) : ""
          after = substr(line, at + length(name[i]), 1)
          # An end of a name that is no letter or digit, such as the @ of a handle, bounds itself.
          if ((name[i] !~ /^[a-z0-9]/ || before !~ /[a-z0-9]/) &&
              (name[i] !~ /[a-z0-9]$/ || after !~ /[a-z0-9]/)) { print FNR; next }
        }
      }
    }' "$work/names" -
}

files=0
found=0
while IFS="$TAB" read -r entry path; do
  files=$((files + 1))
  shown=$path
  # Stands for a path that the public log must not quote.
  numbered="file $files of git ls-tree -r --name-only $commit -- standard crates skill"
  if [ -n "$(printf '%s\n' "$path" | matches)" ]; then
    shown=$numbered
    echo "names: found: the path of $shown"
    found=1
  fi
  # Git quotes a control character as a letter, such as \t, which would run on into a name.
  case "$path" in
    '"'*) not_run "$numbered has a name that Git has to quote" ;;
  esac
  # A link or a submodule leads to text that is not read here, so it cannot pass.
  case "$entry" in
    "100644 blob "* | "100755 blob "*) ;;
    *) not_run "$shown is a link or a submodule" ;;
  esac
  git cat-file blob "${entry##* }" >"$work/blob" || not_run "$shown could not be read"
  # UTF-16 and other binary files hold NUL bytes, and their names would be missed.
  [ "$(tr -d '\000' <"$work/blob" | wc -c)" -eq "$(wc -c <"$work/blob")" ] ||
    not_run "$shown is not a text file"
  matches <"$work/blob" >"$work/lines" || not_run "$shown could not be searched"
  while read -r line; do
    echo "names: found: $shown: line $line"
    found=1
  done <"$work/lines"
done <"$work/tree"

if [ "$found" = 1 ]; then
  echo "names: refused: the standard, the program or the skill holds a listed name"
  exit 1
fi
echo "names: ok: no listed name in $files files"
