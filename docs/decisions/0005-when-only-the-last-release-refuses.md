# 0005 When only dod's last release refuses a change to dod

Status: accepted
Date: 2026-12-25

## Context

From the first release on, the last release and the new build both judge each change to dod.
A change that mends a wrong refusal can be refused by the release that holds the fault, and no command lets a change past.

## Options considered

| Option | Gets | Gives up |
|---|---|---|
| The change is first rewritten so the last release accepts it. Where no form can, the owner merges that one pull request past GitHub's rule and writes it in the record of wrong verdicts | dod gains no way past itself, and dod is never stuck | A person can merge past both judges that once, on their word |
| The new build's verdict alone counts when the change adds a sample to the record | No step outside dod | An agent could write the sample and open the way itself |
| Nothing: the change waits | No exception at all | A fault in a release could never be mended |

## Decision

The first. Only the owner can merge past the rule, and no agent does.

## Consequences

The record of TST-4 gets a row for each such merge.

## How we will check that it holds

Reading the record against the repository's merged pull requests at each release.
