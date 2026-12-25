#!/bin/sh
# The stage check of the new-project skill. Needs a POSIX shell, awk and Git.
#
#   plan-first.sh status [base]   name the open stage and what it waits for
#   plan-first.sh guard <base>    judge the change from <base> to HEAD
#   plan-first.sh rules [ref]     the design's rules: id, tool, plain words, split by tabs
#   plan-first.sh due [ref]       each piece marked done with a rule it names: rule, piece
#   plan-first.sh pieces [ref]    the build plan's pieces: number, done or open, rules, name
#
# A stage is approved when its document says "Status: approved" on the base branch, so the
# owner's merge is the approval. Exit 0 means fine, 1 refused, 2 the check could not judge.
set -eu

stop() { echo "plan-first: $*" >&2; exit 2; }

top=$(git rev-parse --show-toplevel 2>/dev/null) || {
  [ "${1:-status}" = status ] || stop "this is not a Git repository"
  echo "Stage 1 Idea: there is no repository yet. Write VISION.md and get the owner's approval."
  exit 0
}
cd "$top"

CHECK_FILES="scripts/plan-first.sh scripts/proofs.sh .github/workflows/plan-first.yml"
TAB=$(printf '\t')
NL='
'

# An empty ref reads the working tree.
read_at() {
  if [ -n "$1" ]; then git show "$1:$2" 2>/dev/null || true
  elif [ -f "$2" ]; then cat "$2"
  fi
}

state_at() {
  read_at "$1" "$2" | tr -d '\r*' | awk '
    { any = 1 }
    !seen && tolower($0) ~ /^status:/ { seen = 1; line = tolower($0) }
    END {
      if (!any) print "missing"
      else if (line ~ /^status:[ \t]*approved([ \t]+[0-9][0-9][0-9][0-9]-[0-9][0-9]-[0-9][0-9])?[ \t]*$/) print "approved"
      else print "draft"
    }'
}

size_at() {
  read_at "$1" VISION.md | tr -d '\r*`' | awk '
    tolower($0) ~ /^size:[ \t]*small[ \t]*$/ { print "small"; exit }'
}

documents() {
  if [ "$(size_at "$1")" = small ]; then echo "1:Idea:VISION.md"
  else printf '%s\n' "1:Idea:VISION.md" "2:PRD:docs/PRD.md" \
    "3:Design:docs/ARCHITECTURE.md" "4:Build plan:docs/BUILD-PLAN.md"
  fi
}
design_at() { if [ "$(size_at "$1")" = small ]; then echo VISION.md; else echo docs/ARCHITECTURE.md; fi; }
plan_at() { if [ "$(size_at "$1")" = small ]; then echo VISION.md; else echo docs/BUILD-PLAN.md; fi; }

first_open() {
  documents "$1" | while IFS=: read -r number name file; do
    [ "$(state_at "$1" "$file")" = approved ] || { echo "$number:$name:$file"; break; }
  done
}

# Markdown a reader does not see as text (code fences, comments) never counts as a rule or a piece.
visible() {
  tr -d '\r' | awk '
    match($0, /^[ \t]*(```+|~~~+)/) {
      mark = substr($0, RSTART, RLENGTH); gsub(/[ \t]/, "", mark)
      if (fence == "") { fence = mark; next }
      # A longer fence may show a shorter one as text, so only its own kind closes it.
      if (index(mark, fence) == 1) fence = ""
      next
    }
    fence != "" { next }
    {
      line = $0; out = ""
      while (1) {
        if (hidden) { at = index(line, "-->"); if (!at) { line = ""; break } line = substr(line, at + 3); hidden = 0 }
        at = index(line, "<!--"); if (!at) { out = out line; break }
        out = out substr(line, 1, at - 1); line = substr(line, at + 4); hidden = 1
      }
      print out
    }'
}

# table <heading words> <column>...: the named columns of the table under that heading.
table() {
  heading=$1; shift
  names=$(printf '%s|' "$@")
  visible | awk -v heading="$heading" -v names="$names" '
    function trim(s) { gsub(/^[ \t`*]+/, "", s); gsub(/[ \t`*]+$/, "", s); return s }
    /^#+[ \t]/ { if (head) exit; on = index(tolower($0), heading) > 0; next }
    !on || !/^[ \t]*\|/ { next }
    {
      line = $0; gsub(/\\\|/, "\001", line); gsub(/\t/, " ", line)
      sub(/^[ \t]*\|/, "", line); sub(/\|[ \t]*$/, "", line)
      count = split(line, cell, "|")
      if (!head) {
        head = 1; want = split(names, name, "|") - 1
        for (w = 1; w <= want; w++) {
          for (i = 1; i <= count; i++) if (tolower(trim(cell[i])) == name[w]) place[w] = i
          if (!place[w]) { print "!the table under \"" heading "\" has no column named \"" name[w] "\""; exit }
        }
        next
      }
      if (line ~ /^[-:| \t]+$/) next
      row = ""
      for (w = 1; w <= want; w++) { c = trim(cell[place[w]]); gsub("\001", "|", c); row = row (w > 1 ? "\t" : "") c }
      print row
    }'
}

rules_at() {
  read_at "$1" "$(design_at "$1")" | table "rules to prove" "rule" "tool" "in plain words" | awk -F '\t' '
    /^!/ { print; exit }
    {
      tool = tolower($2); lean = index(tool, "lean") > 0; tla = index(tool, "tla") > 0
      if ($1 !~ /^R[0-9]+$/) { print "!a rule is named R1, R2 and so on, not \"" $1 "\""; exit }
      if (seen[$1]++) { print "!rule " $1 " is listed twice"; exit }
      if (lean + tla != 1) { print "!rule " $1 " needs one tool, TLA+ or Lean, not \"" $2 "\""; exit }
      if (length($3) < 10) { print "!rule " $1 " has no plain words"; exit }
      print $1 "\t" (lean ? "Lean" : "TLA+") "\t" $3
    }'
}

no_rules_at() {
  read_at "$1" "$(design_at "$1")" | visible | awk '
    /^#+[ \t]/ { on = index(tolower($0), "rules to prove") > 0; next }
    on && tolower($0) ~ /^none:[ \t]*[^ \t<]/ { sub(/^[Nn][Oo][Nn][Ee]:[ \t]*/, ""); print; exit }'
}

pieces_at() {
  read_at "$1" "$(plan_at "$1")" | table "pieces" "#" "done" "rules" "piece" | awk -F '\t' '
    /^!/ { print; exit }
    {
      mark = tolower($2); gsub(/[ \t]/, "", mark)
      if ($1 !~ /^[0-9]+$/) { print "!a piece has a number, not \"" $1 "\""; exit }
      if (seen[$1]++) { print "!piece " $1 " is listed twice"; exit }
      if (mark != "[x]" && mark != "[]") { print "!piece " $1 " needs [ ] or [x] under Done, not \"" $2 "\""; exit }
      rules = $3; gsub(/[ \t]+/, "", rules)
      if (tolower(rules) == "none") rules = "none"
      else if (rules !~ /^R[0-9]+(,R[0-9]+)*$/) { print "!piece " $1 " names its rules as R1, R2 or says none, not \"" $3 "\""; exit }
      print $1 "\t" (mark == "[x]" ? "done" : "open") "\t" rules "\t" $4
    }'
}

# A table that cannot be read stops the check, so a typing mistake never reads as "no rule".
sound() {
  unread=$(printf '%s\n' "$1" | sed -n '/^!/{s/^!//p;q;}')
  [ -z "$unread" ] || stop "$unread"
}

due_from() {
  printf '%s\n' "$1" | awk -F '\t' '$2 == "done" && $3 != "none" {
    n = split($3, rule, ","); for (i = 1; i <= n; i++) print rule[i] "\t" $1 }'
}

default_base() {
  for ref in "$(git symbolic-ref -q --short refs/remotes/origin/HEAD || true)" origin/main origin/master main master; do
    [ -n "$ref" ] && git rev-parse -q --verify "$ref^{commit}" >/dev/null && { echo "$ref"; return; }
  done
  echo ""
}

status() {
  base=${1:-$(default_base)}
  if [ -n "$base" ]; then git rev-parse -q --verify "$base^{commit}" >/dev/null || stop "$base is not a commit"; fi
  on=${base:-the base branch}
  # With no commit yet nothing can be merged, so nothing is approved.
  open="1:Idea:VISION.md"
  [ -z "$base" ] || open=$(first_open "$base")
  # Until the idea is merged, its size is the one the draft names.
  case "$open" in 1:*) documents=$(documents "") ;; *) documents=$(documents "$base") ;; esac

  printf '%s\n' "$documents" | while IFS=: read -r number name file; do
    here=$(state_at "" "$file"); there=missing
    [ -z "$base" ] || there=$(state_at "$base" "$file")
    if [ "$there" = approved ]; then
      say=approved
      if [ "$here" = missing ]; then say="approved on $on, missing here"
      elif [ "$here" = draft ]; then say="approved on $on, reopened here"
      elif [ "$(read_at "" "$file")" != "$(read_at "$base" "$file")" ]; then say="approved on $on, changed here"
      fi
    elif [ "$here" = approved ]; then say="waits for the owner to merge it"
    else say=$here
    fi
    marks=$(read_at "" "$file" | grep -c '\[NEEDS CLARIFICATION' || true)
    [ "$marks" = 0 ] || say="$say, $marks marked [NEEDS CLARIFICATION]"
    printf '%s  %-10s  %-20s  %s\n' "$number" "$name" "$file" "$say"
  done

  if [ -n "$open" ]; then
    number=${open%%:*}; rest=${open#*:}; name=${rest%%:*}; file=${rest#*:}
    if [ "$(state_at "" "$file")" = approved ]; then
      echo "Stage $number $name: waiting for the owner to merge $file. Build nothing yet."
    else echo "Stage $number $name: drafting $file. Build nothing yet."
    fi
    return
  fi
  pieces=$(pieces_at ""); sound "$pieces"
  [ -n "$pieces" ] || stop "$(plan_at "") is approved and has no Pieces table"
  next=$(printf '%s\n' "$pieces" | awk -F '\t' '$2 == "open" { print "piece " $1 ", " $4 (($3 == "none") ? "" : " (rules " $3 ")"); exit }')
  if [ -n "$next" ]; then echo "Stage 5 Build: next is $next."
  else echo "Stage 6 Release: every piece is marked done."
  fi
}

problems=""
problem() { problems="$problems$1$NL"; }

# The documents a change puts up for approval have to be ready for the owner's merge.
judge_documents() {
  before=yes
  while IFS=: read -r number name file; do
    there=$(state_at "$1" "$file"); here=$(state_at HEAD "$file")
    if [ "$here" = approved ] && [ "$there" != approved ]; then
      [ "$before" = yes ] || problem "$file says approved, but the stage before it is not approved."
      if read_at HEAD "$file" | grep -q '\[NEEDS CLARIFICATION'; then
        problem "$file says approved and still has a [NEEDS CLARIFICATION] mark."
      fi
      if [ "$file" = "$(design_at HEAD)" ] && [ -z "$(rules_at HEAD)" ] && [ -z "$(no_rules_at HEAD)" ]; then
        problem "$file needs a \"Rules to prove\" section: a table of rules, or one line \"None: <why>\"."
      fi
      if [ "$file" = "$(plan_at HEAD)" ] && [ -z "$(pieces_at HEAD)" ]; then
        problem "$file needs a \"Pieces\" table."
      fi
    fi
    [ "$here" = approved ] || before=no
  done <<EOF
$(documents HEAD)
EOF

  rules=$(rules_at HEAD); sound "$rules"
  pieces=$(pieces_at HEAD); sound "$pieces"
  [ -n "$pieces" ] || return 0
  named=$(printf '%s\n' "$pieces" | cut -f 3 | tr ',' '\n' | sort -u)
  for rule in $(printf '%s\n' "$rules" | cut -f 1); do
    printf '%s\n' "$named" | grep -qx "$rule" || problem "No piece names rule $rule, so nothing would ever have to prove it."
  done
  for rule in $named; do
    [ "$rule" = none ] || printf '%s\n' "$rules" | cut -f 1 | grep -qx "$rule" ||
      problem "The build plan names rule $rule, which the design does not list."
  done
}

guard() {
  base=${1:?the base branch, such as origin/main}
  git rev-parse -q --verify "$base^{commit}" >/dev/null || stop "$base is not a commit"
  from=$(git merge-base "$base" HEAD) || stop "HEAD and $base share no history"
  # --no-renames lists both names. Otherwise moving the check into docs/ would show only docs/.
  changed=$(git -c core.quotePath=false diff --name-only --no-renames "$from" HEAD)

  check=""; product=""; others=""
  while IFS= read -r file; do
    [ -n "$file" ] || continue
    case " $CHECK_FILES " in *" $file "*)
      if git cat-file -e "$from:$file" 2>/dev/null; then check="$check$file$NL"; continue; fi ;;
    esac
    others="$others$file$NL"
    case "$file" in
      docs/* | proofs/* | scripts/plan-first.sh | scripts/proofs.sh | .github/workflows/plan-first.yml) ;;
      # What "npx skills add" leaves in a project that installs its skills there.
      .agents/skills/* | .claude/skills/* | skills-lock.json) ;;
      */*) product="$product$file$NL" ;;
      *.md | LICENSE | LICENSE.* | NOTICE | .gitignore | .gitattributes) ;;
      *) product="$product$file$NL" ;;
    esac
  done <<EOF
$changed
EOF

  open=$(first_open "$from")
  if [ -n "$open" ] && [ -z "$(first_open "$base")" ]; then
    stop "the build plan was approved on $base after this branch began. Bring the branch up to date with $base."
  fi
  if [ -n "$open" ]; then
    file=${open##*:}
    [ -z "$check" ] || problem "$file is not approved on $base, so the check itself may not change:$NL$(printf '%s' "$check" | sed 's/^/    /')"
    [ -z "$product" ] || problem "$file is not approved on $base, so nothing may be built yet. Not planning files:$NL$(printf '%s' "$product" | sed 's/^/    /')"
  else
    if [ -n "$check" ] && [ -n "$others" ]; then
      problem "This change edits the check and other files. Change the check in a pull request of its own:$NL$(printf '%s' "$check" | sed 's/^/    /')"
    fi
    if [ -n "$product" ]; then
      judge_build "$from"
    fi
  fi
  judge_documents "$from"

  if [ -n "$problems" ]; then
    printf 'Refused:\n%s' "$problems" | sed '2,$s/^\([^ ]\)/- \1/'
    exit 1
  fi
  if [ -n "$open" ]; then echo "ok: this change holds planning files only. Next approval: ${open##*:}."
  else echo "ok: the build plan is approved on $base."
  fi
}

# Once the build is open, a change with product code may not loosen the rule list or a piece's
# rules, and says which piece it finishes. Otherwise a piece could merge with its proofs unasked.
judge_build() {
  old=$(rules_at "$1"); sound "$old"; new=$(rules_at HEAD); sound "$new"
  while IFS="$TAB" read -r rule tool words; do
    [ -n "$rule" ] || continue
    now=$(printf '%s\n' "$new" | awk -F '\t' -v rule="$rule" '$1 == rule')
    if [ -z "$now" ]; then problem "Rule $rule is gone. Only the owner drops a rule: do it in a pull request with documents alone."
    elif [ "$now" != "$rule$TAB$tool$TAB$words" ]; then
      problem "Rule $rule was changed. Only the owner changes a rule: do it in a pull request with documents alone."
    fi
  done <<EOF
$old
EOF
  was=$(pieces_at "$1"); sound "$was"; now=$(pieces_at HEAD); sound "$now"
  while IFS="$TAB" read -r piece state named _; do
    [ -n "$piece" ] || continue
    row=$(printf '%s\n' "$now" | awk -F '\t' -v piece="$piece" '$1 == piece')
    if [ -z "$row" ]; then problem "Piece $piece is gone. Remove a piece in a pull request with documents alone."; continue; fi
    kept=,$(printf '%s\n' "$row" | cut -f 3),
    for rule in $(printf '%s\n' "$named" | tr ',' ' '); do
      case "$rule$kept" in none* | *",$rule,"*) ;; *)
        problem "Piece $piece no longer names rule $rule. Change that in a pull request with documents alone." ;;
      esac
    done
    if [ "$state" = "done" ] && [ "$(printf '%s\n' "$row" | cut -f 2)" != "done" ]; then
      problem "Piece $piece was done and is now open. Reopen a piece in a pull request with documents alone."
    fi
  done <<EOF
$was
EOF
  before=$(printf '%s\n' "$was" | awk -F '\t' '$2 == "done" { print $1 }')
  finished=""
  for piece in $(printf '%s\n' "$now" | awk -F '\t' '$2 == "done" { print $1 }'); do
    printf '%s\n' "$before" | grep -qx "$piece" || finished=yes
  done
  if [ -z "$finished" ] && printf '%s\n' "$now" | awk -F '\t' '$2 == "open" { found = 1 } END { exit !found }'; then
    problem "This change has product code and marks no piece done in $(plan_at HEAD). Mark the piece it finishes, or add a piece for it."
  fi
}

ref=${2:-}
case "${1:-status}" in
  status) status "$ref" ;;
  guard) guard "$ref" ;;
  rules) out=$(rules_at "$ref"); sound "$out"
    if [ -n "$out" ]; then printf '%s\n' "$out"
    else
      why=$(no_rules_at "$ref"); file=$(design_at "$ref")
      if [ -n "$why" ]; then printf 'none\t\t%s\n' "$why"
      elif [ "$(state_at "$ref" "$file")" = approved ]; then
        stop "$file needs a \"Rules to prove\" section: a table of rules, or one line \"None: <why>\""
      fi
    fi ;;
  pieces) out=$(pieces_at "$ref"); sound "$out"; [ -z "$out" ] || printf '%s\n' "$out" ;;
  due) out=$(pieces_at "$ref"); sound "$out"; due_from "$out" ;;
  *) stop "use status, guard <base>, rules, due or pieces" ;;
esac
