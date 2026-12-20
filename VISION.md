# Vision

Status: draft

`dod` is a definition of done for a software project.
It is one written standard, a program that checks a project against it, and a skill that lets a coding agent close the gaps.
The standard says when a project is technically ready to ship to production and built well.
dod exists so that "done" is something a program proves, not something a person or a coding agent claims.
It serves the people who ship a project and the coding agents that work in it.
It turns a project into a report of what is done and a hand-over of what is left to fix.
It owns exactly one thing: the verdict on whether a project is done.

## Done means ready to ship and built well

Every rule in the standard is there because it helps make a project ready for production, or shows that it is built well.
The standard covers the rule files and documents, tests and coverage, lint and limits, secrets and scans, and the agent's own commands.
A project is done when it meets every rule, and until then the report says exactly what is left.

## The same project gets the same verdict

The program calls no model and asks no questions.
A check reads as pass, fail, does not apply, not run or stated.
A tool that is missing, or differs from the version the project pins, reads as not run, and a gate then refuses.
A result that rests only on a line an agent wrote prints as stated and never counts as met.
Each project names the version of the standard it answers to.

## Existing tools do the checking

dod writes the standard, the report and the hand-over.
It runs the best existing tool for each check and writes no linter, formatter or scanner of its own.
It keeps a small check of its own only where no tool exists, such as a line count.
Each project pins exact tool versions, a tool manager installs them and dod checks the match.

## The program checks and the agent fixes

dod is written for two readers, a person and a coding agent, and each rule says in plain words what it checks and how to show it is met.
The program reads the project and reports, and it writes none of the project's files.
It never commits, pushes or opens a pull request.
The hand-over orders the fixes, gives each a done-when check and lists what the agent must never do.
An agent that follows the hand-over can bring a project to done without guessing.
The agent writes the fixes, and the project's owner approves one pull request.

## A gate is honest

A failing change is refused, and a passing gate means the branch passed with all of main in it.
Where main and a change set a check differently, the stricter setting counts.
No test is retried or focused, and none is skipped without a condition and a reason.
A change covers at least 95% of its changed lines, and the target is 100%.
A line no test should cover carries a marker with a reason.
Every skip, silenced check and looser setting is listed.

## One core for every project

A personal, private or work project answers to the same core.
The core holds only what any project can adopt.
An owner's own tools and habits live in a pack of their own, and the pack may bring plug-ins.
A report lives in the pull request, and nothing about it is kept in the project.

## Scope

dod is not a linter, a formatter, a type checker or a scanner.
It is not an AI reviewer, and the standard says nothing about AI review.
It is not a scaffold that fills a project with files.
It asks a project for a decision log, and leaves a product document and an architecture file to the owner's own way of working.
dod meets its own standard before it judges another project.
Its first pilot is PraiseLineup, where it is judged on whether it helps a real project get ready to ship, and roj follows.

A change aligns when it makes a verdict more repeatable, puts an existing tool to work, makes a rule easier for a person or an agent to apply, or lets an agent close a gap without anyone guessing.
A change should be resisted when it lets a failing or unrun check read as passed, calls a model to judge, writes a project's files for it, adds a rule that neither helps a project ship nor shows it is built well, or adds a rule to the core that only one owner needs.
