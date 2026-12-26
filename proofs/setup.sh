#!/bin/sh
# Installs what the shipped program needs to answer the cases on the Linux runner of the plan-first
# check. In the replay of R10, dod runs a project's tests, with the cargo-nextest that it finds.
set -eu
if command -v cargo-nextest >/dev/null; then
	exit 0
fi
version=0.9.136
sha256=a098eed56f2dd88c7fdca1e554a6b99fa1ffbd2a7a1c41b865700112981f6f52
file=cargo-nextest-$version-x86_64-unknown-linux-gnu.tar.gz
folder=$(mktemp -d)
trap 'rm -rf "$folder"' EXIT
curl -fsSL --retry 2 -o "$folder/$file" \
	"https://github.com/nextest-rs/nextest/releases/download/cargo-nextest-$version/$file"
echo "$sha256  $folder/$file" | sha256sum -c -
# The proofs run in a later shell of the same step, whose search path no step can add to.
tar -xzf "$folder/$file" -C "$(dirname "$(command -v cargo)")"
