#!/bin/sh
# Answers the cases of R13 with the shipped functions.
exec cargo run --quiet --package dod-core --example cases -- R13
