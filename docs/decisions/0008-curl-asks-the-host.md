# 0008 curl asks the host

Status: accepted
Date: 2026-12-26

## Context

dod reads its newest release, main's newest commit and the merge rule from GitHub over HTTPS.
The design wants one program file, with no runtime beside it.

## Options considered

| Option | Gets | Gives up |
|---|---|---|
| Run the computer's `curl` | No new package in dod, and the computer's own proxy and certificates apply. macOS and GitHub's runners have it | One more program that has to be there, beside Git |
| Build an HTTP and TLS client into dod | Nothing else to have | Some tens of packages, which every release of dod would have to keep safe |
| Run `gh` | GitHub's own sign-in | A public project could not be read without a sign-in |

## Decision

`curl`, without the settings of whoever runs it.
A token goes to it on its input, because other programs can read an argument.
What went wrong is told from curl's exit code and not in its words, which may hold a proxy's password.
A missing `curl` leaves what it would have read unknown, and the gate refuses.

No option or variable points dod at another address, since that would be a way past the gate.
dod's own tests put a stand-in for `curl` first on the search path, with recorded answers.

## Consequences

`curl` joins what dod trusts, on the page of [what a pass leaves out](../pass-leaves-out.md).

## How we will check that it holds

The samples in `crates/dod/tests/e2e_host.rs`.
