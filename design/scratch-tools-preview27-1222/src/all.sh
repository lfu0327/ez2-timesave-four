#!/bin/bash
# all.sh <worker i> <out dir> <list>: every 4th script, three systems
S=/home/user/seat2; i=$1; n=0
while IFS= read -r f; do
  if [ $((n % 4)) = $i ]; then for u in Linux Darwin MINGW64_NT-10.0; do
    bash $S/src/one.sh $S/run$i "$f" $u "$2/$(echo "$f" | tr / +)@$u"; done; fi
  n=$((n+1))
done < "$3"
