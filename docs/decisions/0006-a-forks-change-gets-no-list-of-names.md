# 0006 A fork's change is not given the list of the owner's names

Status: superseded by [0007](0007-drop-the-scan-for-the-owners-names.md)
Date: 2026-12-25

## Context

The names scan prints the file and line of each listed name, and the log of a public repository is public.
A pull request from a fork can plant one guess a line and read which guesses are listed. A bare pass or fail answers one guess too.
The design started the scan with `pull_request_target`, which gives a fork's change the list.
Since December 2, 2026 GitHub [blocks that event by default](https://docs.github.com/en/actions/reference/security/securely-using-pull_request_target#default-policy-for-pull_request_target) in a public repository with no event policy of its own, so dod's job cannot run.

## Options considered

| Option | Gets | Gives up |
|---|---|---|
| The job starts with `pull_request`. GitHub gives a fork's change no secret, so its scan reads as not run | No guess by a fork is answered, and no setting of the repository is needed | A fork's change is not scanned on GitHub, and the owner scans it on their own computer |
| Keep `pull_request_target`, allow it with an event policy, and hold a fork's scan for the owner's approval | A fork's change is scanned on GitHub | GitHub's default is switched off, two settings must stay right, and an approval given without reading answers the guesses |
| Keep `pull_request_target` and print only pass or fail | A fork's change is scanned on GitHub | The default is switched off, and each pull request still answers one guess |

## Decision

The first.
The job runs the base branch's copy of the scan.
The repository's own branches are scanned with the list, because whoever can push one can already read a secret.

## Consequences

A fork's pull request shows the names check as not run.
Before merging one, the owner fetches it and runs `sh scripts/names.sh` on it on their own computer.
A fork's change can edit the workflow that judges it, so its names check proves nothing, pass or fail.
Were the repository made private, GitHub's setting that sends secrets to forks stays off.

## How we will check that it holds

`sh scripts/names-test.sh` shows that the job with no list reads as not run.
Reading the workflow for its trigger at each release.
