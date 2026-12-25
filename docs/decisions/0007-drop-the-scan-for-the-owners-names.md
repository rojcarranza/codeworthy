# 0007 dod has no scan for the owner's names

Status: accepted
Date: 2026-12-25

## Context

The scan of [requirement OPN-1](../PRD.md#the-core) needs a list of names that the owner writes and keeps up to date, on their computer and in a secret of the repository.
Without the list, the names check fails as not run on every pull request.

## Options considered

| Option | Gets | Gives up |
|---|---|---|
| Keep the scan and store the list | A listed name is found before it merges | The owner keeps a list by hand |
| Drop the scan | No list to keep, and no check that fails for lack of one | Nothing stops a name only the owner has from reaching the public repository |

## Decision

The owner dropped the scan.
Its workflow, script and samples are removed.
OPN-1 still asks that the core name no tool, person or address that only the owner has, and a reading shows it.

## Consequences

A change that names a private tool, person or address can pass every check.
Only the person reviewing a change can catch it.
This replaces [decision 0006](0006-a-forks-change-gets-no-list-of-names.md).

## How we will check that it holds

Reading dod's core for names that only the owner has.
