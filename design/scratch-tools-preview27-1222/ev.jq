($s[0]) as $st | inputs | . as $k | ($st[.id]//["",""]) as $p
| (if .job=="mac-by-hand" then "無(要人在場)"
   elif (.script|endswith("mainline-green-knives.sh")) then "發版流程"
   elif (.script|endswith("check-win-job-knives.sh")) then "Windows格"
   elif .kind=="build" then "Mac格"
   elif $p[0]=="crate-knives" then "Linux格"
   elif ($p[1]|test("\\(Windows\\)")) then "Windows格"
   elif ($p[0]=="linux-musl" or $p[0]=="docs") then "Linux格"
   elif $p[0]=="" then "沒查" else "Mac格" end) as $c
| .+{ci:$c, mac:(if .where=="只能Mac" then "一定要真Mac" elif ($c=="Mac格") then "草稿上沒證據" elif ($c=="無(要人在場)" or $c=="發版流程" or $c=="沒查") then "自動檢查沒證據" else "" end)}
