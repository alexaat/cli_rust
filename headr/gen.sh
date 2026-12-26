#!/usr/bin/env bash

set -u

ROOT="./tests/inputs"
OUT_DIR="./tests/expected"

INPUTS="./tests/inputs"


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

    cat $FILE | head > "$OUT_DIR/$BASENAME.stdin" 
    cat $FILE | head -c 3 $FILE > "$OUT_DIR/$BASENAME.c.3.stdin"
    cat $FILE | head -c 300 $FILE > "$OUT_DIR/$BASENAME.c.300.stdin"  
    cat $FILE | head --bytes 3 $FILE > "$OUT_DIR/$BASENAME.bytes.3.stdin"
    cat $FILE | head --bytes 300 $FILE > "$OUT_DIR/$BASENAME.bytes.300.stdin"
    cat $FILE | head -n 1 $FILE > "$OUT_DIR/$BASENAME.n.1.stdin"
    cat $FILE | head -n 20 $FILE > "$OUT_DIR/$BASENAME.n.20.stdin"
    cat $FILE | head --lines 1 $FILE > "$OUT_DIR/$BASENAME.lines.1.stdin"
    cat $FILE | head --lines 20 $FILE > "$OUT_DIR/$BASENAME.lines.20.stdin"      

done

echo "protected data" > $PROTECTED && chmod 000 $PROTECTED

head $ALL > "$OUT_DIR/all.txt"  
head -c 3 $ALL > "$OUT_DIR/all.txt.c.3"
head -c 300 $ALL > "$OUT_DIR/all.txt.c.300"
head --bytes 3 $ALL > "$OUT_DIR/all.txt.bytes.3"
head --bytes 300 $ALL > "$OUT_DIR/all.txt.bytes.300"
head -n 1 $ALL > "$OUT_DIR/all.txt.n.1"
head -n 20 $ALL > "$OUT_DIR/all.txt.n.20"
head --lines 1 $ALL > "$OUT_DIR/all.txt.lines.1"
head --lines 20 $ALL > "$OUT_DIR/all.txt.lines.20"  

cat $ALL | head > "$OUT_DIR/all.txt.stdin"  
cat $ALL | head -c 3 > "$OUT_DIR/all.txt.c.3.stdin"
cat $ALL | head -c 300 > "$OUT_DIR/all.txt.c.300.stdin"
cat $ALL | head --bytes 3 > "$OUT_DIR/all.txt.bytes.3.stdin"
cat $ALL | head --bytes 300 > "$OUT_DIR/all.txt.bytes.300.stdin"
cat $ALL | head -n 1 > "$OUT_DIR/all.txt.n.1.stdin"
cat $ALL | head -n 20 > "$OUT_DIR/all.txt.n.20.stdin"
cat $ALL | head --lines 1 > "$OUT_DIR/all.txt.lines.1.stdin"
cat $ALL | head --lines 20 > "$OUT_DIR/all.txt.lines.20.stdin"  



for FILE in $INPUTS/*.txt; do
    BASENAME=$(basename "$FILE")
    head      $FILE > ${OUT_DIR}/${BASENAME}.out
    head -n 2 $FILE > ${OUT_DIR}/${BASENAME}.n2.out
    head -n 4 $FILE > ${OUT_DIR}/${BASENAME}.n4.out
    head -c 1 $FILE > ${OUT_DIR}/${BASENAME}.c1.out
    head -c 2 $FILE > ${OUT_DIR}/${BASENAME}.c2.out
    head -c 4 $FILE > ${OUT_DIR}/${BASENAME}.c4.out
done

ALL="$INPUTS/empty.txt $INPUTS/one.txt $INPUTS/two.txt $INPUTS/three.txt \
    $INPUTS/twelve.txt"
head      $ALL > $OUT_DIR/all.out
head -n 2 $ALL > $OUT_DIR/all.n2.out
head -n 4 $ALL > $OUT_DIR/all.n4.out
head -c 1 $ALL > $OUT_DIR/all.c1.out
head -c 2 $ALL > $OUT_DIR/all.c2.out
head -c 4 $ALL > $OUT_DIR/all.c4.out

