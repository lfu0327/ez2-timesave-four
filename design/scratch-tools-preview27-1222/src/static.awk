# text count: calls of functions whose body names knife.py, and direct knife.py lines outside functions
FNR==1{infn=""}
{ if (match($0,/^[ \t]*[A-Za-z_][A-Za-z0-9_]*\(\)[ \t]*\{/)) { nm=$0; sub(/^[ \t]*/,"",nm); sub(/\(\).*/,"",nm); infn=nm; body=0 } }
infn!=""{ if ($0 ~ /knife(-build)?\.py/) f[FILENAME,infn]=1; if ($0 ~ /\}[ \t]*$/ ) infn=""; next }
/^[ \t]*#/ {next}
/python3.*knife(-build)?\.py/ && !/--self-test/ {c[FILENAME]++; next}
{ w=$1; if ((FILENAME SUBSEP w) in f) c[FILENAME]++ }
END{for(x in c) print x"\t"c[x]}
