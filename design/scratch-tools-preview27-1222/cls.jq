def S($c): {any:["linux","macos","windows"],unix:["linux","macos"],mac_only:["macos"],windows_only:["windows"],linux_only:["linux"],"mac+windows":["macos","windows"]}[$c];
. as $k
| (if .can_run=="not checked" then null elif .kind=="inline" then S(.can_run) else (S(.can_run)) as $c | [.reached[]|select(. as $r|$c|index($r))] end) as $e
| (if $e==null then "沒查" elif ($e|length)==0 then "無" elif $e==["macos"] then "只能Mac" elif $e==["windows"] then "只能Windows" elif $e==["linux"] then "只能Linux" elif ($e|index("windows"))==null then "Mac或Linux" elif ($e|length)==3 then "三平台都可" else ($e|join("+")) end) as $w
| . + {where:$w}
