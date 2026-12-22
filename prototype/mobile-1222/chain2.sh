cd /WORK/mob; rm -rf wk/*
node ktfuzz.mjs > out-kt-fuzz.txt 2>&1; AIB_SLOW=1 node ktcomb.mjs big1s 3 > out-kt-big1s.txt 2>&1; node ktknife.mjs run 2 > out-kt-knives.txt 2>&1; rm -rf wk/kt-*; date > kt2.done; cd kt/small; gradle --stop; cd ../..; pkill -f KotlinCompileDaemon
node flnm.mjs > out-fl-nomerge.txt 2>&1; node flfuzz.mjs > out-fl-fuzz-v2.txt 2>&1; node flknife.mjs run 2 > out-fl-knives.txt 2>&1; node flknbig.mjs > out-fl-knives-big.txt 2>&1; date > fl2.done
