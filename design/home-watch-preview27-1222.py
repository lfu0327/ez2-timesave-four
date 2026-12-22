#!/usr/bin/env python3
"""一次性小工具:記下真的 ~/.ez2-aib 有哪些檔(檔名、時間、大小、雜湊,不記內容),跑刀前後比對。
  python3 -I home-watch.py snap <要看的夾> <輸出檔>      輸出檔已存在就停
  python3 -I home-watch.py diff <跑前> <跑後>           0 = 沒動到;1 = 動到了;2 = 看不全
只讀。不跟連結。明細留在那台(檔名可能帶帳號代號),收據只放 diff 印的最後一行。"""
import hashlib, json, os, stat, sys

# 租約工具自己會寫的,有變是正常的
OURS = ("state/host-lease.json", "state/lease/")
BIG = 64 * 1024 * 1024  # 超過就只看時間和大小


def snap(root, out):
    root = os.path.abspath(root)
    if not os.path.isdir(root) or os.path.islink(root):
        sys.exit("STOP 不是資料夾,或是連結")
    if os.path.abspath(out).startswith(root + os.sep):
        sys.exit("STOP 輸出檔不能放在被看的夾裡")
    rows, bad = {}, []
    for d, ds, fs in os.walk(root, onerror=lambda e: bad.append(os.path.relpath(e.filename, root))):
        for n in sorted(ds + fs):
            p = os.path.join(d, n)
            r = os.path.relpath(p, root).replace(os.sep, "/")
            try:
                s = os.lstat(p)
                if stat.S_ISDIR(s.st_mode):
                    rows[r] = ["dir"]
                elif stat.S_ISLNK(s.st_mode):
                    rows[r] = ["link", hashlib.sha256(os.readlink(p).encode()).hexdigest()]
                elif not stat.S_ISREG(s.st_mode):
                    rows[r] = ["other"]
                else:
                    h = "big"
                    if s.st_size <= BIG:
                        with open(p, "rb") as f:
                            h = hashlib.sha256(f.read()).hexdigest()
                    rows[r] = ["file", s.st_mtime_ns, s.st_size, h]
            except OSError:
                bad.append(r)
    fd = os.open(out, os.O_WRONLY | os.O_CREAT | os.O_EXCL, 0o600)
    with os.fdopen(fd, "w") as f:
        json.dump({"rows": rows, "bad": sorted(set(bad))}, f, sort_keys=True)
    print(f"SNAP files={sum(v[0] == 'file' for v in rows.values())} unread={len(set(bad))} sha256={sha(out)}")


def sha(p):
    with open(p, "rb") as f:
        return hashlib.sha256(f.read()).hexdigest()


def diff(a, b):
    A, B = json.load(open(a)), json.load(open(b))
    ch = sorted(k for k in A["rows"].keys() | B["rows"].keys() if A["rows"].get(k) != B["rows"].get(k))
    ours = [k for k in ch if k.startswith(OURS) or k == "state/lease"]
    other = [k for k in ch if k not in ours]
    for k in other:
        w = "新增" if k not in A["rows"] else "不見" if k not in B["rows"] else "改過"
        print(f"CHANGED {w} {k}")
    unread = len(set(A["bad"]) | set(B["bad"]))
    print(f"HOME-WATCH changed={len(other)} lease_only={len(ours)} unread={unread} before={sha(a)[:16]} after={sha(b)[:16]}")
    return 1 if other else 2 if unread else 0


if len(sys.argv) == 4 and sys.argv[1] == "snap":
    snap(sys.argv[2], sys.argv[3])
elif len(sys.argv) == 4 and sys.argv[1] == "diff":
    sys.exit(diff(sys.argv[2], sys.argv[3]))
else:
    sys.exit(__doc__)
