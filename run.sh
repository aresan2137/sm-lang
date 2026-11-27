#!/bin/bash
set -e

clear
TIMEFORMAT="   -> %R s"

time cargo run

mkdir -p out/o out/hash

NEW_PCH_HASH=$(sort out/includes.h | sha256sum | awk '{print $1}')
OLD_PCH_HASH=$(cat out/hash/includes.hash 2>/dev/null || echo "")

if [ "$NEW_PCH_HASH" != "$OLD_PCH_HASH" ] || [ ! -f out/includes.h.gch ]; then
    echo "BUILDING PCH:"
    time g++ -std=c++23 -x c++-header out/includes.h -o out/includes.h.gch
    echo "$NEW_PCH_HASH" > out/hash/includes.hash
    rm -f out/o/*.o out/hash/func_*.hash
fi

echo "COMPILING:"
CHANGED_FILES=()
for f in out/func_*.cpp; do
    base=$(basename "$f")
    NEW_HASH=$(sha256sum "$f" | awk '{print $1}')
    OLD_HASH=$(cat "out/hash/$base.hash" 2>/dev/null || echo "")
    if [ "$NEW_HASH" != "$OLD_HASH" ] || [ ! -f "out/o/$base.o" ]; then
        CHANGED_FILES+=("$base")
        echo "$NEW_HASH" > "out/hash/$base.hash"
    fi
done

if [ ${#CHANGED_FILES[@]} -gt 0 ]; then
    echo "compiling: ${CHANGED_FILES[*]}"
    time printf "%s\n" "${CHANGED_FILES[@]}" | xargs -P 12 -I {} g++ -std=c++23 -include out/includes.h -c out/{} -o out/o/{}.o
fi

echo "LINKING:"
time g++ out/o/*.o -o program

echo "RUNNING:"
time ./program