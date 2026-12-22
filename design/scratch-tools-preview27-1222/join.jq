def np: split("/")|reduce .[] as $p ([]; if $p==".." then .[:-1] elif $p=="." then . else .+[$p] end)|join("/");
def key: [.script,(.file|np),.old,.new,.expect_fail]|tojson;
(reduce $e[] as $x ({}; .[$x|key] += [{id:$x.name,at:$x.at,glued:($x.cmd|any(.[];test(" ")))}])) as $m
| foreach inputs as $k ({seen:{}}; if ($k.kind=="own" or $k.kind=="build") then .out={id:"-",at:($k.script+"#"+($k.n|tostring)),glued:false} else ($k|key) as $q | (.seen[$q]//0) as $i | .out=($m[$q][$i]//{id:"MISSING"}) | .seen[$q]=$i+1 end; . as $s | $k + $s.out)
| . + {run:(if .job=="mac-by-hand" then "人在場" elif .kind=="own" or .kind=="build" then "刀檔自己跑" elif .where=="只能Windows" then "Windows機" elif .where=="只能Linux" then "Linux機" elif .kind=="inline" then "aib-knife--spec" elif .glued then "aib-knife整份刀檔" else "knife-fleet" end)}
