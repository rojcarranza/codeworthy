#!/bin/sh
# Installs what the shipped program needs to answer the cases and to replay an order of events: the
# cargo-nextest that runs a project's tests, and the betterleaks that looks for secrets.
# They go in the folder given, or beside cargo: the proofs run in a later shell of the same step,
# whose search path no step can add to.
set -eu
to=${1:-$(dirname "$(command -v cargo)")}
folder=$(mktemp -d)
trap 'rm -rf "$folder"' EXIT

nextest=0.9.136
betterleaks=2.0.3
case $(uname -sm) in
"Linux x86_64")
	nextest_target=x86_64-unknown-linux-gnu
	nextest_sha256=a098eed56f2dd88c7fdca1e554a6b99fa1ffbd2a7a1c41b865700112981f6f52
	betterleaks_target=linux_x64
	betterleaks_sha256=08300905d9c526a19712779ba05084a734ed9fdcc633da72a8ec4a708a6ba2ac
	;;
"Darwin arm64")
	nextest_target=universal-apple-darwin
	nextest_sha256=905fa8b5150caa012b182f6e1b9234c62aed8290883f848e7416f974faada4ce
	betterleaks_target=darwin_arm64
	betterleaks_sha256=66b4ee570aeb0a8183503c89f39c5f619a526756ddc07ceaf67e7903754b7fce
	;;
*)
	nextest_target='' nextest_sha256='' betterleaks_target='' betterleaks_sha256=''
	;;
esac

# fetch <program> <address of its archive> <sha256>
fetch() {
	if command -v "$1" >/dev/null; then
		return
	fi
	if [ -z "$3" ]; then
		echo "there is no $1 here, and no checksum of one for $(uname -sm)"
		exit 1
	fi
	curl -fsSL --retry 2 -o "$folder/$1.tar.gz" "$2"
	echo "$3  $folder/$1.tar.gz" | shasum -a 256 -c -
	tar -xzf "$folder/$1.tar.gz" -C "$to" "$1"
}

host=https://github.com
fetch cargo-nextest \
	"$host/nextest-rs/nextest/releases/download/cargo-nextest-$nextest/cargo-nextest-$nextest-$nextest_target.tar.gz" \
	"$nextest_sha256"
fetch betterleaks \
	"$host/betterleaks/betterleaks/releases/download/v$betterleaks/betterleaks_${betterleaks}_$betterleaks_target.tar.gz" \
	"$betterleaks_sha256"
