cd /WORK/mob; T=wk/pt; rm -rf $T; mkdir -p wk; cp -a kt/small $T; (cd $T; gradle testClasses -q 2>/dev/null; AIB_LEDGER=/tmp/x.l AIB_SEL=/WORK/mob/ktsel.mjs gradle aibTest -I /WORK/mob/aib.init.gradle -q 2>/dev/null)
CP=$(sed "s#^.*/app/build/#$PWD/$T/app/build/#" $T/app/build/aib/cp.txt | paste -sd,); P=$(ls /WORK/pit/*.jar | paste -sd:)
run(){ s=$(date +%s.%N); java -cp "$P" org.pitest.mutationtest.commandline.MutationCoverageReport --reportDir /tmp/pr --targetClasses 'shop.*' --excludedClasses "shop.*Test*" --targetTests 'shop.*Test' --sourceDirs $T/app/src/main/kotlin --classPath "$CP" --threads 3 --timestampedReports=false "$@" > /tmp/po 2>&1; echo "rc=$? $(echo "$(date +%s.%N)-$s"|bc)"; grep -E "Generated|Ran|killed|Exception|error" /tmp/po | head -5; }
for i in 1 2 3; do run; done
