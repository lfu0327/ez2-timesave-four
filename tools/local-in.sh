# 不從 GitHub 抓產品時用。這一段由 new-round.sh 放進兩支開跑程式,換掉原本的 fetch;自己不能單獨跑。
# 產品和刀單從送進來的檔拿,只向 GitHub 拿底(27 那個提交)和引擎。
IN="$REAL/aib__V__-in"; SB=__SB__
inbox() { case "$1" in src|ts) echo "$IN/$1-$(echo "$2" | cut -c1-8).bundle";; esac; }
intake() {  # 本倉提交:開跑前先核對 40 碼和 sha256,錯了什麼都還沒動
  [ -d "$IN" ] && [ ! -L "$IN" ] && [ -O "$IN" ] || { echo "沒有開始:沒有 ${IN},先送檔"; exit 1; }
  case "$(ls -ld "$IN")" in drwx------*) ;; *) echo "沒有開始:${IN} 別人也看得到"; exit 1;; esac
  [ "$(sha "$(inbox src "$F")")" = "$SB" ] || { echo "沒有開始:原始碼的檔不在,或 sha256 不對"; exit 1; }
  [ "$(PATH="$RP" git bundle list-heads "$(inbox src "$F")" 2>/dev/null | cut -d' ' -f1)" = "$F" ] || { echo "沒有開始:原始碼的檔裡不是 ${F}"; exit 1; }
  [ "$(PATH="$RP" git bundle list-heads "$(inbox ts "$1")" 2>/dev/null | cut -d' ' -f1)" = "$1" ] || { echo "沒有開始:刀單的檔不在,或裡面不是 ${1}"; exit 1; }
}
fetch() {  # 倉 分支 提交 夾
  [ -d "$4/.git" ] && [ "$(git -C "$4" rev-parse HEAD 2>/dev/null)" = "$3" ] && [ -z "$(git -C "$4" status --porcelain 2>&1)" ] && return 0   # 下載到一半斷了的不算
  drop "$4"; iso git clone -q --branch "$2" "$1" "$4" || return 1
  b=$(inbox "$(basename "$4")" "$3")
  if [ -n "$b" ]; then
    iso git -C "$4" remote set-url --push origin no-push   # 這一份不准推出去
    say "$(basename "$4") 用送進來的檔,sha256 $(sha "$b")"
    iso git -C "$4" -c transfer.fsckObjects=true fetch -q "$b" "refs/in/$(echo "$3" | cut -c1-8)" || return 1
  fi
  iso git -C "$4" checkout -q --detach "$3" && [ "$(git -C "$4" rev-parse HEAD)" = "$3" ]
}
wipe() {  # 收據包的 sha256:收回、核對過,才把這台上的全部刪掉
  mine || { echo "沒有這支建的夾"; exit 1; }; ! alive || { echo "還在跑,先不清"; exit 1; }
  is64 "${1:-}" || { echo "要給收回那一包的 sha256"; exit 2; }
  if [ -d "$W/eng" ] || [ -f "$W/phase" ]; then for x in "$REAL"/aib__V__[rm]*/; do [ ! -d "$x" ] || { echo "先清 ${x},它要用這裡的引擎"; exit 1; }; done; fi
  P=""; for x in "$W"-*.tgz; do [ -f "$x" ] && [ ! -L "$x" ] && [ "$(sha "$x")" = "$1" ] && P=$x; done
  [ -n "$P" ] || { echo "這台沒有這個 sha256 的收據包"; exit 1; }
  for x in "$W/log.txt" "$W/run/progress.txt" "$W/try/progress.txt"; do [ ! "$x" -nt "$P" ] || { echo "打包以後又跑過,重新 pack、收回,再清"; exit 1; }; done
  rm -rf -- "${W:?}" && rm -f -- "${W:?}"-*.tgz
  set -- ; for x in "$REAL"/aib__V__[krm]*/; do [ ! -d "$x" ] || set -- "$@" "$x"; done
  if [ $# = 0 ] && [ -d "$IN" ] && [ ! -L "$IN" ] && [ -O "$IN" ]; then rm -rf -- "${IN:?}"; fi
  echo "清好了。這台還有的:"; x=$(ls -d "$REAL"/aib__V__* "${TMPDIR:-/tmp}"/aib-knife-root-* 2>/dev/null); echo "${x:-沒有}"
}
