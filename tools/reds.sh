#!/bin/bash
# 只讀:大跑刀每一把「紅的那一句」,和「沒改就紅」時的全文。引擎本來就寫在每一趟的 run.out,這支只是抄出來,不碰正在跑的東西。
#   bash reds.sh <跑刀的夾,例如 aib28k> [編號…]     沒給編號 = F-01 那張單子上的;給 all = 全部
#   bash reds.sh <跑刀的夾> check [考題名…]            列「待查」:沒改就紅過的刀,和靠同一支考題咬到的刀,後面附沒改就紅的全文
#     待查的不算咬到,等人判:那支考題沒改時自己會紅,重跑到綠再咬到也不能證明。跑完、交收據前都要列。
#     只看那台那個夾,要在清掉以前跑;別台、補跑的夾要把「紅過的考題」接在後面再跑一次。結束碼 0 沒有,1 有待查,2 不完整。
# 在那台上跑,或 ssh 那台 'bash -s aib28k' < reds.sh。印出來的家目錄會換成 ~。結束碼 0 都抄到,1 有的沒抄到,2 用法或寫不了暫存檔。
set -u; export LC_ALL=C
d=${1:-}; case "$d" in ''|*[!A-Za-z0-9._-]*) echo "用法:reds.sh <跑刀的夾,例如 aib28k> [編號…|all|check]"; exit 2;; esac; shift
R="$HOME/$d/run"
hide() { sed -E "s#$(printf '%s' "$HOME" | sed 's/[.[*^$()+?{|\\#]/\\&/g')#~#g; s#/(private/)?var/folders/[^ \"']*#(暫存夾)#g"; }
if [ "${1:-}" = check ]; then shift   # 先試的 20 把也看;用 python3 讀,對得到每把刀的計畫
  PYTHONIOENCODING=utf-8 python3 - "$d" "$@" <<'P'
import glob, json, os, re, sys
home = os.path.expanduser("~"); W = os.path.join(home, sys.argv[1]); given = set(sys.argv[2:])
PAGE, PT = "頁面檢查", "the_page_is_checked_without_a_browser"
def hide(s):
    s = s.replace(home, "~").replace("\r", "")
    return re.sub(r"/Users/[^/ \"']+", "~", re.sub(r"/(?:private/)?var/folders/[^ \"']*", "(暫存夾)", s))
bad = []
def read(p):
    try:
        with open(p, encoding="utf-8", errors="replace") as f: return f.read()
    except OSError: bad.append(p); return ""
def rows(p): return [l.split("\t") for l in read(p).split("\n") if l] if os.path.exists(p) else []
HEAD = re.compile(r"^(BIT|SURVIVED|NOT-FALLEN|NOT-RUN|CONTROL\S*|SUMMARY|SOURCE|TREE|INPUT)\b")
def bare(text): return [l[4:] if l.startswith("  | ") else l for l in text]
def said(text):  # 沒改就紅的那段字裡,紅的考題名;第二個:那段字完整嗎
    out, on, whole = set(), False, False
    for l in bare(text):
        m = re.match(r"test (\S+)(?: - .*)? \.\.\. FAILED", l)
        if m: out.add(m[1])
        whole = l.startswith("test result: ") or whole and not re.match(r"running \d+ test", l)   # 一個指令連跑好幾支:最後那支也要有結果
        if l.strip() == "failures:": on = True
        elif on and re.match(r"    [A-Za-z_][\w:]*$", l): out.add(l.strip())
        elif on and l.strip() and not l.startswith("    "): on = False
    return out, whole and bool(out)
def same(a, b): return a == b or a.endswith("::" + b) or b.endswith("::" + a)
def main():
    red, bit, seen, spawn, key, unk = {}, [], set(), set(), {}, set()   # key: 編號 → (指令, 應該紅的考題)
    n = 0; good = set()
    roots = [r for r in [W + "/run"] + sorted(glob.glob(W + "/try*")) if os.path.isdir(r)]
    for r in roots:
        good |= {c[0] for c in rows(r + "/valid.tsv") if len(c) == 4}   # 先讀:正在跑的,後來才算數的不會被當成少了字
        for d, ds, fs in os.walk(r + "/passes", onerror=lambda x: os.path.exists(r + "/passes") and bad.append(x.filename or str(x))):
            ds[:] = sorted(x for x in ds if x not in ("full", "tree")); own = re.search(r"/\d+-(control|probe)-", d); p = hide(d)[len("~/" + sys.argv[1]) + 1:].replace("passes/", "")
            outs = sorted(f for f in fs if f.startswith("run") and f.endswith(".out"))
            for j in ("plan.json", "spec.json"):
                if j not in fs or not outs: continue
                try: ks = json.loads(read(d + "/" + j))["knives"]
                except Exception: bad.append(d + "/" + j); continue
                for k, v in (ks.items() if isinstance(ks, dict) else [(x.get("name"), x) for x in ks]):
                    t = v.get("expect_fail") or ""; page = str(v.get("file", "")).startswith("apps/web/") and t == PT
                    key[k] = (PAGE if page else " ".join(v.get("cmd") or []), t)
            for f in outs:
                n += 1; cur = None; last = None
                for l in read(d + "/" + f).split("\n"):
                    w = l.split()
                    if HEAD.match(l) and len(w) > 1:
                        cur = None
                        if w[0] == "NOT-RUN" and "reason=baseline_spawn_error" in l: spawn.add(w[1])
                        elif w[0] == "NOT-RUN" and "reason=baseline(" in l:
                            again = "same command" in l and last; cur = red.setdefault(w[1], []); cur.append((p, [l] + ([f"(全文在 {last} 底下)"] if again else []), bool(again)))
                            if not again: last = w[1]
                        elif w[0] == "BIT" and not own:   # 對照的刀是假的,不算
                            seen.add(w[1])
                            if " reused=1 " not in l: bit.append((w[1], set(re.findall(r'"((?:[^"\\]|\\.)*)"', l.split("failed=", 1)[-1]))))
                    elif cur: cur[-1][1].append(l)
        for c in rows(r + "/base-red.tsv"):
            if len(c) == 3: red.setdefault(c[2], [(f"{c[1]} {c[0]}", ["(只有記在 base-red.tsv,那一趟的字沒寫完)"], False)])
        for c in rows(r + "/scripts-red.tsv"): red.setdefault(c[0], [("自己跑的刀檔", ["\t".join(c)], False)])
    if not n and not red: print("一趟都還沒有"); return 2
    cmds, names, why, allpage = set(), set(), set(), False   # 紅過的:整個指令、考題名、頁面的理由、整份頁面
    for k, v in red.items():
        c = key.get(k)
        for _, text, again in v:
            if again: continue   # 和上一把同一段字,上一把那裡算過了
            t, whole = said(text); w = set(re.findall(r"reason: ?([A-Za-z_]\w*)", "\n".join(bare(text))))
            ran = w or any(re.match(r"running \d+ test", l) for l in bare(text))   # 編譯就停的,頁面沒跑到
            if (c and (c[0] == PAGE or c[1] == PT and ran)) or any(same(x, PT) for x in t):   # 整份頁面是一支考題:只有紅在同一個理由的才可疑
                names.add(PT); why |= w; allpage = allpage or not w
                if c and c[0] == PAGE: continue
            names |= t
            if not whole:   # 名字沒讀到或字沒寫完:同一個指令的全部算
                if c: cmds.add(c[0]); names.add(c[1])
                else: unk.add(k); why |= w if not t else set()
    names |= {t for c, t in key.values() if c in cmds | given}   # 那個指令的每一支考題都可疑,換個指令跑同一支也算
    allpage = allpage or PAGE in given; N = names | given; C = cmds | given; Y = why | given
    def hit(k, f):
        c = key.get(k)
        if c and c[0] == PAGE: return PT if allpage else " ".join(sorted({x.rstrip(":,.") for x in f} & Y))
        ts = set(f) | ({c[1]} if c and c[1] else set())
        x = next((a for a in sorted(ts) if any(same(a, b) for b in N)), "")
        return x or (c[1] or c[0] if c and c[0] in C else "") or ("" if c else " ".join(sorted(f & Y)))
    by = {}
    for k, f in bit:
        if k not in red and k not in by:
            x = hit(k, f)
            if x: by[k] = x
    nokey = {k for k, _ in bit if k not in key} if red or given else set(); lost = good - seen
    print(f"看了 {n} 趟,待查 {len(red) + len(by)} 把:沒改就紅過 {len(red)},靠同一支考題咬到 {len(by)};沒跑起來 {len(spawn)}" + ("。這張不完整,看 !! 那幾行" if bad or unk or nokey or lost else ""))
    if unk: print(f"!! {len(unk)} 把查不到是哪支考題,靠它咬到的可能沒列齊:{' '.join(sorted(unk))}")
    if nokey: print(f"!! {len(nokey)} 把咬到的沒有計畫可對,只照引擎印的名字對(收回來的包沒有計畫,要在那台上、清掉以前跑)")
    if lost: print(f"!! {len(lost)} 把算數的找不到引擎印的字:{' '.join(sorted(lost)[:20])}")
    if bad: print(f"!! {len(bad)} 個讀不到:{hide(' '.join(bad))[:600]}")
    for k in red: print(f"待查\t{k}\t沒改就紅過\t{key.get(k, ('', ''))[1] or '(看全文)'}\t{' '.join(x[0] for x in red[k])}")
    for k in sorted(by): print(f"待查\t{k}\t靠同一支考題咬到\t{by[k]}")
    for x in sorted(names - {""}) + sorted(why) + sorted(cmds - {""}) + ([PAGE] if allpage else []): print(f"紅過的考題\t{x}")
    if red: print("別台、別的夾也要對:把上面「紅過的考題」每一個加引號,接在 check 後面,在那邊再跑一次")
    for k, v in red.items():
        for p, t, _ in v: print(f"-- {k}({p}) 沒改就紅的全文"); print(hide("\n".join(t)).rstrip())
    return 2 if bad or unk or nokey or lost else 1 if red or by else 0
try: rc = main()
except BrokenPipeError: rc = 2
except Exception as e: print(f"!! 這支自己停了,這張不能用:{hide(repr(e))}"); rc = 2
sys.stdout.flush(); sys.exit(rc)
P
  exit
fi
[ -d "$R/passes" ] || { echo "沒有 ~/$d/run/passes"; exit 2; }
if [ $# = 0 ]; then set -- $(awk -F'\t' '$1=="F-01"{print $2}' "$R/order.tsv" 2>/dev/null); [ $# != 0 ] || { echo "單子上沒有 F-01,請給編號"; exit 2; }; fi
O=$(mktemp "${TMPDIR:-/tmp}/reds.XXXXXX") || { echo "寫不了暫存檔"; exit 2; }; trap 'rm -f "$O"' EXIT
void=$(cat "$R/not-counted.tsv" 2>/dev/null | cut -f1 | tr '\n' ' '); gone=$(awk -F'\t' '{printf "%s@%s ",$1,$2}' "$R/voided.tsv" 2>/dev/null)
find "$R/passes" -type f -name 'run*.out' | sort | while IFS= read -r f; do
  p=${f#"$R/passes/"}; p=${p%/*}; awk -v want=" $* " -v p="$p" -v void=" $void " -v gone=" $gone " '
    function mark(x) { return (index(void, " " p " ") || index(void, " " substr(p, 1, index(p "/", "/") - 1) " ") || index(gone, " " x "@" p " ") || index(gone, " " x "@" substr(p, 1, index(p "/", "/") - 1) " ")) ? "(這一趟後來不算)" : "" }
    function mine(x) { return want == " all " || index(want, " " x " ") }
    function due() { if (k != "") print (at == "" ? "咬到但沒那一句" : "紅") "\t" k "\t" p mark(k) "\t" at "\t" why; k = "" }
    function base_out(x, l,  i) { print "沒改就紅\t" x "\t" p mark(x) "\t" l (x == bk ? "" : " (全文是 " bk " 那一次的)"); for (i = 1; i <= bn; i++) print bt[i] }
    /^(BIT|SURVIVED|NOT-FALLEN|NOT-RUN|CONTROL|SUMMARY|SOURCE|TREE|INPUT)/ { due(); if (hold != "") { base_out(hold, hl); hold = "" }; base = 0 }
    /^BIT / { if (mine($2) && $0 !~ / reused=1 /) { k = $2; at = why = ""; n = 0 }; next }
    /^NOT-RUN .* reason=baseline_spawn_error/ { if (mine($2)) print "沒跑起來\t" $2 "\t" p "\t" $0; next }
    /^NOT-RUN .* reason=baseline\(same command/ { if (mine($2)) base_out($2, $0); next }
    /^NOT-RUN .* reason=baseline\(/ { base = 1; bn = 0; bk = $2; if (mine($2)) { hold = $2; hl = $0 }; next }
    base && /^  \| / { bt[++bn] = "  | " substr($0, 5, 400); next }
    k != "" && /^  PANIC / { n++; if (n <= 3) at = at (at == "" ? "" : " ; ") substr($0, 9, 300) }
    k != "" && /^  REASON / && n <= 3 { why = why (why == "" ? "" : " ; ") substr($0, 10, 300) }
    END { due(); if (hold != "") base_out(hold, hl) }' "$f"
done | tr -d '\r' | hide > "$O" || { echo "寫不了暫存檔"; exit 2; }
cat "$O"; got=$(awk -F'\t' '$1=="紅"' "$O" | wc -l | tr -d ' ')
if [ "$1" = all ]; then echo "抄到 $got 句"; [ "$got" != 0 ]; exit; fi
miss=; red=; for k in "$@"; do awk -F'\t' -v k="$k" '$1=="紅" && $2==k {f=1} END{exit !f}' "$O" && continue
  if awk -F'\t' -v k="$k" '$1=="沒改就紅" && $2==k {f=1} END{exit !f}' "$O"; then red="$red $k"; else miss="$miss $k"; fi; done
echo "要 $# 把;只有沒改就紅的:${red:- 0 把};沒抄到那一句的:${miss:- 0 把}"; [ -z "$miss$red" ]
