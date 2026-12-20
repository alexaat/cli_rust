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
PROTECTED="$ROOT/protected.txt"
ALL="$EMPTY $ONE $TWO $THREE $TWELVE"

for FILE in $ALL; do
    BASENAME=$(basename $FILE)
    head $FILE > "$OUT_DIR/$BASENAME"
    head -c 3 $FILE > "$OUT_DIR/$BASENAME.c.3"
    head -c 300 $FILE > "$OUT_DIR/$BASENAME.c.300"  
    head --bytes 3 $FILE > "$OUT_DIR/$BASENAME.bytes.3"
    head --bytes 300 $FILE > "$OUT_DIR/$BASENAME.bytes.300"
    head -n 1 $FILE > "$OUT_DIR/$BASENAME.n.1"
    head -n 20 $FILE > "$OUT_DIR/$BASENAME.n.20"
    head --lines 1 $FILE > "$OUT_DIR/$BASENAME.lines.1"
    head --lines 20 $FILE > "$OUT_DIR/$BASENAME.lines.20"    

    cat $FILE | head > "$OUT_DIR/$BASENAME.stdout" 
    cat $FILE | head -c 3 $FILE > "$OUT_DIR/$BASENAME.c.3.stdout"
    cat $FILE | head -c 300 $FILE > "$OUT_DIR/$BASENAME.c.300.stdout"  
    cat $FILE | head --bytes 3 $FILE > "$OUT_DIR/$BASENAME.bytes.3.stdout"
    cat $FILE | head --bytes 300 $FILE > "$OUT_DIR/$BASENAME.bytes.300.stdout"
    cat $FILE | head -n 1 $FILE > "$OUT_DIR/$BASENAME.n.1.stdout"
    cat $FILE | head -n 20 $FILE > "$OUT_DIR/$BASENAME.n.20.stdout"
    cat $FILE | head --lines 1 $FILE > "$OUT_DIR/$BASENAME.lines.1.stdout"
    cat $FILE | head --lines 20 $FILE > "$OUT_DIR/$BASENAME.lines.20.stdout"      

done

head $ALL > "$OUT_DIR/all.txt"  
head -c 3 $ALL > "$OUT_DIR/all.txt.c.3"
head -c 300 $ALL > "$OUT_DIR/all.txt.c.300"
head --bytes 3 $ALL > "$OUT_DIR/all.txt.bytes.3"
head --bytes 300 $ALL > "$OUT_DIR/all.txt.bytes.300"
head -n 1 $ALL > "$OUT_DIR/all.txt.n.1"
head -n 20 $ALL > "$OUT_DIR/all.txt.n.20"
head --lines 1 $ALL > "$OUT_DIR/all.txt.lines.1"
head --lines 20 $ALL > "$OUT_DIR/all.txt.lines.20"  

cat $ALL | head > "$OUT_DIR/all.txt.stdout"  
cat $ALL | head -c 3 $ALL > "$OUT_DIR/all.txt.c.3.stdout"
cat $ALL | head -c 300 $ALL > "$OUT_DIR/all.txt.c.300.stdout"
cat $ALL | head --bytes 3 $ALL > "$OUT_DIR/all.txt.bytes.3.stdout"
cat $ALL | head --bytes 300 $ALL > "$OUT_DIR/all.txt.bytes.300.stdout"
cat $ALL | head -n 1 $ALL > "$OUT_DIR/all.txt.n.1.stdout"
cat $ALL | head -n 20 $ALL > "$OUT_DIR/all.txt.n.20.stdout"
cat $ALL | head --lines 1 $ALL > "$OUT_DIR/all.txt.lines.1.stdout"
cat $ALL | head --lines 20 $ALL > "$OUT_DIR/all.txt.lines.20.stdout"  
