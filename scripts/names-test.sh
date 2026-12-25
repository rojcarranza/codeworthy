#!/bin/sh
# Pieces 21 and 27 of the build plan: scripts/names.sh and its host job, on throwaway
# repositories (OPN-1).
# Every name here is made up. Exit 0 means every sample read as expected.
set -eu
export LC_ALL=C

repo=$(cd "$(dirname "$0")/.." && pwd)
work=$(cd "$(mktemp -d)" && pwd -P)
trap 'rm -rf "$work"' EXIT
trap 'exit 2' HUP INT TERM
# The computer's own list and Git settings must not reach a sample.
export HOME="$work/home" GIT_CONFIG_NOSYSTEM=1
export GIT_AUTHOR_NAME=Sample GIT_AUTHOR_EMAIL=sample@example.com
export GIT_COMMITTER_NAME=Sample GIT_COMMITTER_EMAIL=sample@example.com
unset DOD_NAMES_FILE XDG_CONFIG_HOME
mkdir -p "$HOME/.config/dod"

failed=0
say() { echo "names-test: FAIL: $*" >&2; failed=1; }

commit() { git -C "$1" add -A && git -C "$1" commit -q --allow-empty -m sample; }
put() { mkdir -p "$(dirname "$1")" && printf '%s\n' "$2" >"$1"; }

# A repository with a clean standard, program and skill.
sample() {
  git init -q -b main "$work/$1"
  put "$work/$1/standard/rules.md" "Each change names its issue."
  put "$work/$1/crates/dod/src/main.rs" "fn main() {}"
  put "$work/$1/skill/SKILL.md" "Run dod check."
  commit "$work/$1"
}

scan() { # repository [commit]
  code=0
  out=$(cd "$work/$1" && sh "$repo/scripts/names.sh" ${2:+"$2"} 2>&1) || code=$?
}

expect() { # sample, exit code, text the output holds
  [ "$code" = "$2" ] || say "$1: exit $code, expected $2: $out"
  case "$out" in *"$3"*) ;; *) say "$1: no \"$3\" in: $out" ;; esac
}

unsaid() { # sample
  if printf '%s\n' "$out" | grep -qi -e quill -e 'marta@'; then say "$1: the output quotes a name: $out"; fi
}

list="$HOME/.config/dod/names"
# A byte order mark, capitals, stray blanks and a Windows line end, as an editor may leave them.
printf '\357\273\277  Marta  Quill \r\n# made up\n\nQuillDev\n' >"$list"

sample clean
chmod +x "$work/clean/crates/dod/src/main.rs"
commit "$work/clean"
scan clean
expect clean 0 "no listed name in 3 files"

for place in standard/rules.md crates/dod/src/main.rs skill/SKILL.md; do
  name=planted-$(echo "$place" | tr / -)
  sample "$name"
  printf 'first\nby MARTA \t QUILL\n' >>"$work/$name/$place"
  commit "$work/$name"
  scan "$name"
  expect "$name" 1 "found: $place: line 3"
  unsaid "$name"
done

sample path
put "$work/path/skill/quilldev/notes.md" "for quilldev"
commit "$work/path"
scan path
expect path 1 "found: the path of file 3 of git ls-tree"
expect path 1 "-- standard crates skill: line 1"
unsaid path

# The scan reads the commit it is given, not the files on disk.
sample older
put "$work/older/skill/SKILL.md" "quilldev"
commit "$work/older"
git -C "$work/older" checkout -q HEAD~1
scan older main
expect older 1 "found: skill/SKILL.md: line 1"

sample outside
put "$work/outside/docs/idea.md" "quilldev"
commit "$work/outside"
scan outside
expect outside 0 "no listed name"

sample link
ln -s ../docs "$work/link/skill/more"
commit "$work/link"
scan link
expect link 2 "not run: skill/more is a link or a submodule"

scan clean no-such-commit
expect no-commit 2 "not run: there is no such commit"

sample binary
printf 'q\000u\000' >"$work/binary/skill/wide.txt"
commit "$work/binary"
scan binary
expect binary 2 "not run: skill/wide.txt is not a text file"

sample quoted
put "$work/quoted/skill/x$(printf '\t')quilldev" "nothing"
commit "$work/quoted"
scan quoted
expect quoted 2 "has a name that Git has to quote"
unsaid quoted

git init -q -b main "$work/empty"
put "$work/empty/README.md" "nothing to scan"
commit "$work/empty"
scan empty
expect empty 2 "not run: the commit holds no file"

mv "$list" "$list.away"
scan clean
expect missing 2 "not run: there is no list"
printf '# only a comment\n\n' >"$list"
scan clean
expect no-names 2 "not run: the list holds no name"
mv "$list.away" "$list"

sample inside
cp "$list" "$work/inside/names"
DOD_NAMES_FILE="$work/inside/names"
export DOD_NAMES_FILE
scan inside
expect inside 2 "not run: the list is inside the repository"
unset DOD_NAMES_FILE

# Every name shape, in both cases, with each neighbour on each side, one to a line. A line is
# found unless a letter or digit touches an end of the name that is itself a letter or digit.
sample bounds
printf 'quill\n@quill\nmarta.\n' >"$list.bounds"
: >"$work/bounds/skill/SKILL.md"
: >"$work/wanted"
line=0
for name in quill QuIlL @quill marta.; do
  for left in '' ' ' _ - . / '"' a Z 7; do
    for right in '' ' ' _ - . / '"' a Z 7; do
      line=$((line + 1))
      printf '%s\n' "$left$name$right" >>"$work/bounds/skill/SKILL.md"
      found=yes
      # "@quill" also holds "quill", which "@" bounds, so only its right side counts.
      case "$name" in [!@]*) case "$left" in a | Z | 7) found=no ;; esac ;; esac
      case "$name" in *.) ;; *) case "$right" in a | Z | 7) found=no ;; esac ;; esac
      [ "$found" = no ] || echo "names: found: skill/SKILL.md: line $line" >>"$work/wanted"
    done
  done
  # A name bound up in a word does not hide the same name later on its line.
  line=$((line + 1))
  printf '%s\n' "a${name}a $name" >>"$work/bounds/skill/SKILL.md"
  echo "names: found: skill/SKILL.md: line $line" >>"$work/wanted"
done
commit "$work/bounds"
DOD_NAMES_FILE="$list.bounds"
export DOD_NAMES_FILE
scan bounds
unset DOD_NAMES_FILE
printf '%s\n' "$out" | grep ': line ' >"$work/got" || true
diff "$work/wanted" "$work/got" >"$work/diff" || say "bounds: $(head -5 "$work/diff")"
unsaid bounds
echo "names-test: $line bounded cases, $(wc -l <"$work/wanted" | tr -d ' ') to be found"

# The host job's own commands, on a change that rewrites the scan and plants a name.
sample host
mkdir -p "$work/host/scripts"
cp "$repo/scripts/names.sh" "$work/host/scripts/names.sh"
commit "$work/host"
git -C "$work/host" switch -q -c change
printf 'touch "%s"\n' "$work/ran" >"$work/host/scripts/names.sh"
put "$work/host/skill/SKILL.md" "ask quilldev"
commit "$work/host"
head_sha=$(git -C "$work/host" rev-parse HEAD)
git -C "$work/host" update-ref refs/pull/7/head "$head_sha"
git -C "$work/host" switch -q --detach main
git -C "$work/host" merge -q --no-ff -m sample change
git -C "$work/host" update-ref refs/pull/7/merge HEAD
git -C "$work/host" switch -q main
git -C "$work/host" branch -q -D change

# GitHub decides from the trigger what a job is given, so these are its documented rules: which
# commit the checkout takes when its step names no ref, and what a fork's change gets as the secret.
workflow="$repo/.github/workflows/names.yml"
secret=$(printf 'Marta Quill\nquilldev')
trigger=$(awk '/^[^ #]/ { on = /^on:/ } on && /^  [a-z_]+:/ { gsub(/[ :]/, ""); print }' "$workflow")
case "$trigger" in
  pull_request) checkout=refs/pull/7/merge fork_secret='' ;;
  pull_request_target) checkout=main fork_secret=$secret ;;
  *) say "host: no rule here for a job started by: $trigger"; exit 1 ;;
esac
ref=$(sed -n 's/^ *ref: *//p' "$workflow")
case "$ref" in
  '') ;;
  "\${{ github.base_ref }}") checkout=main ;;
  *) say "host: no rule here for a checkout of: $ref"; exit 1 ;;
esac

awk 'on { sub(/^          /, ""); print } /^        run: \|$/ { on = 1 }' "$workflow" >"$work/job.sh"
job() { # the secret's value
  rm -rf "$work/runner" "$work/temp"
  mkdir "$work/temp"
  git init -q "$work/runner"
  git -C "$work/runner" remote add origin "file://$work/host"
  git -C "$work/runner" fetch -q --depth=1 origin "$checkout"
  git -C "$work/runner" checkout -q --detach FETCH_HEAD
  code=0
  out=$(cd "$work/runner" && NAMES=$1 NUMBER=7 HEAD_SHA=$head_sha RUNNER_TEMP="$work/temp" \
    bash -e "$work/job.sh" 2>&1) || code=$?
}

rm "$list"
job "$secret"
expect host 1 "found: skill/SKILL.md: line 1"
unsaid host
[ ! -e "$work/ran" ] || say "host: the change's own script ran"
[ -z "$(git -C "$work/runner" status --porcelain)" ] || say "host: the change reached the checkout"
[ "$(git -C "$work/runner" rev-parse HEAD)" = "$(git -C "$work/host" rev-parse main)" ] ||
  say "host: the checkout is not the base branch"
job ""
expect host-no-secret 2 "not run: the list holds no name"
# A finding would tell a fork that its guess is listed (decision 0006).
job "$fork_secret"
expect fork 2 "not run: the list holds no name"

[ "$failed" = 0 ] || exit 1
echo "names-test: ok"
