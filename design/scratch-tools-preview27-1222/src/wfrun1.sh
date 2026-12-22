S=/home/user/seat2
while read f; do for u in Linux Darwin MINGW64_NT-10.0; do case $u in Linux) r=Linux;; Darwin) r=macOS;; *) r=Windows;; esac
case $f in *_140.sh) NB=NOBASH=1;; *) NB=;; esac; EXTRA_ENV="$NB RUNNER_OS=$r RUNNER_TEMP=$S/rec/w/$f@$u.tmp GITHUB_STEP_SUMMARY=/dev/null RUN=true" BOPT="--noprofile --norc -eo pipefail" bash $S/src/one.sh $S/run0 $S/out/wf/$f $u $S/rec/w/$f@$u "--noprofile --norc -eo pipefail"; done; done < $S/out/wfl1.txt
