#!/usr/bin/env bash

set -u

ROOT="tests/inputs"
OUT_DIR="tests/expected"

[[ ! -d $OUT_DIR ]] && mkdir -p $OUT_DIR

EMPTY="$ROOT/empty.txt"
ONE="$ROOT/one.txt"
TWO="$ROOT/two.txt"
THREE="$ROOT/three.txt"
TWELVE="$ROOT/twelve.txt"
ALL="$EMPTY $ONE $TWO $THREE $TWELVE"

for FILE in $ALL; do
    BASENAME=$(basename $FILE)
    echo $BASENAME
done
