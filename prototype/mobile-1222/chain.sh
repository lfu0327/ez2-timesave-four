cd /WORK/mob; node ktcomb.mjs small 5 > out-kt-small.txt 2>&1; node ktcomb.mjs big1 3 > out-kt-big1.txt 2>&1; node ktcomb.mjs big10 3 > out-kt-big10.txt 2>&1; date > ktcomb.done
node ktknife.mjs gen > out-kt-gen.txt 2>&1; node ktholes.mjs > out-kt-holes.txt 2>&1; node flholes.mjs > out-fl-holes.txt 2>&1; date > holes.done
