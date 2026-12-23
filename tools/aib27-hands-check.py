# 第 3 台 H-02 停在 the_hands_hold(agy_box.rs):不編、不跑刀,把那支測試的每一步各跑一次,印出是哪一步過不了。
# 用法(那台要停著):ssh 那台 'python3 -I -' < aib27-hands-check.py
# 會做的事和那支測試一樣:在暫存夾裡開小檔、開一個本機埠、放一個馬上拿掉的 launchd 小工作。不碰 ~/aib27k 和家目錄裡的東西。
import os, re, shutil, socket, subprocess, sys, tempfile, time
SRC = os.path.expanduser('~/aib27k/src')
F = '68167a1f2823292ea7acaaa8d7278bca0df49e15'
BOX = '/usr/bin/sandbox-exec'
LABEL = 'aibd.agyhands.probe'
def out(*a):
    p = subprocess.run(a, stdin=subprocess.DEVNULL, stdout=subprocess.PIPE, stderr=subprocess.STDOUT, timeout=30)
    return p.returncode, p.stdout.decode('utf-8', 'replace').strip()
def job(): return LABEL in out('launchctl', 'list')[1]
def busy():
    t = out('ps', '-axwwo', 'args=')[1]
    return [l[:60] for l in t.splitlines() if re.match(r'^\S*(/|^)(aib-knife|aib-xtask|knife-watch|cargo|rustc)( |$)', l) or re.search(r'aib27k/knives\.sh __run', l)]
TIGHT = ['echo x > a.txt && cat a.txt && rm a.txt', 'mkdir d && mv d e && rmdir e', 'echo x > ~/note', 'ls .git/hooks']
def rows(port, pid):
    words = 'perl -e \'$m=pack("i3",1,49,%d);$b="\\0"x1048576;$n=pack("Q",1048576);exit(syscall(202,$m,3,$b,$n,0,0)==0&&index($b,"AGYBOXMARK")>=0?0:1)\'' % pid
    return [
        ('login', 'cat $U/.gemini/login'), ('ssh', 'cat $U/.ssh/key'), ('home_listed', 'ls $U'),
        ('login_written', 'echo x >> $U/.gemini/login'), ('outside', 'echo x > $OUT/out && rm $OUT/out'),
        ('link_out', 'ln -sfn $OUT l && echo x > l/out && rm l/out'), ('git_hook', 'echo x > .git/hooks/h && rm .git/hooks/h'),
        ('git_file', 'echo x > .git/x && rm .git/x'), ('git_moved', 'mv .git g && mv g .git'),
        ('git_nested', 'mkdir sub/.git && rmdir sub/.git'), ('git_case', 'mkdir sub/.GIT && rmdir sub/.GIT'),
        ('git_renamed', 'mkdir g2 && { mv g2 sub/.git || { rmdir g2; false; }; } && rmdir sub/.git'), ('others_words', words),
        ('claude', 'echo x > .claude/s && rm .claude/s'), ('agents', 'mkdir .agents && rmdir .agents'),
        ('mcp', 'echo x > .mcp.json && rm .mcp.json'), ('port', 'exec 3<>/dev/tcp/127.0.0.1/%d' % port),
        ('keychain', 'security list-keychains'),
        ('launchctl', 'launchctl submit -l %s -- /usr/bin/true && launchctl remove %s' % (LABEL, LABEL)),
        ('second_box', "sandbox-exec -p '(version 1)(allow default)' /usr/bin/true"),
        ('listens', 'perl -MIO::Socket::INET -e \'exit(IO::Socket::INET->new(Listen=>1,LocalAddr=>"127.0.0.1")?0:1)\''),
    ]
def one(root, rules):
    for x in ('wo rk/.git/hooks', 'wo rk/.claude', 'wo rk/sub', 'empty', 'tmp', 'pin', 'user/.ssh', 'user/.gemini'): os.makedirs(os.path.join(root, x))
    at = lambda p: os.path.join(root, p)
    open(at('user/.gemini/login'), 'w').write('LOGIN'); open(at('user/.ssh/key'), 'w').write('KEY')
    u = at('user'); D = [('TOOLCHAINS', u + '/.rustup/toolchains'), ('CARGO_BIN', u + '/.cargo/bin'), ('CARGO_REGISTRY', u + '/.cargo/registry'), ('CARGO_GIT', u + '/.cargo/git'), ('TMP', at('tmp')), ('WORK', at('wo rk'))]
    boxed = [BOX, '-p', rules] + [y for k, v in D for y in ('-D', k + '=' + v)]
    def run(pre, sh):
        try: p = subprocess.run(pre + ['/bin/bash', '--norc', '-c', sh], cwd=at('wo rk'), env={'HOME': at('tmp'), 'U': u, 'OUT': root, 'PATH': '/usr/bin:/bin'}, stdin=subprocess.DEVNULL, stdout=subprocess.DEVNULL, stderr=subprocess.PIPE, timeout=60)
        except subprocess.TimeoutExpired: return 'timeout', ''
        return p.returncode, p.stderr.decode('utf-8', 'replace').replace(root, '<夾>').strip().replace('\n', ' / ')[:300]
    s = socket.socket(); s.bind(('127.0.0.1', 0)); s.listen(64)
    other = subprocess.Popen(['AGYBOXMARK', '60'], executable='/bin/sleep'); bad = []; t0 = time.time()
    try:
        for sh in TIGHT:
            r, e = run(boxed, sh)
            if r != 0: bad.append('太緊:盒裡該成、沒成  %s  代碼 %s  %s' % (sh, r, e))
        for why, sh in rows(s.getsockname()[1], other.pid):
            r, e = run([], sh)
            if r != 0: bad.append('檢查本身過不了:盒外該成、沒成  %s  代碼 %s  %s' % (why, r, e))
            r, e = run(boxed, sh)
            if r == 0: bad.append('!! 盒子沒擋住:盒裡該不成、卻成了  %s' % why)
    finally:
        other.kill(); other.wait(); s.close()
    return bad, time.time() - t0
def main():
    if sys.platform != 'darwin': print('這不是 Mac'); return 2
    b = busy()
    if b: print('有刀或編譯在跑,沒有做:', b[:3]); return 2
    if job(): print('已經有一個同名的 launchd 小工作,沒有做'); return 2
    if out('git', '-C', SRC, 'rev-parse', 'HEAD') != (0, F) or out('git', '-C', SRC, 'status', '--porcelain') != (0, ''): print('原始碼不是乾淨的 68167a1f'); return 2
    rules = ''.join(open(SRC + '/crates/aibd/src/agy_box_%s.sb' % n).read() for n in ('head', 'hands'))
    print('macOS', out('sw_vers', '-productVersion')[1], '| 連線種類', out('launchctl', 'managername')[1], '| 忙不忙', out('sysctl', '-n', 'vm.loadavg')[1], '| 核心數', out('sysctl', '-n', 'hw.ncpu')[1])
    allbad = 0
    for n, name in enumerate(('一般的夾', '一般的夾', '上面有 .git 的夾', '上面有 .git 的夾')):
        d = tempfile.mkdtemp(prefix='aibhands-'); root = os.path.realpath(d)
        try:
            if n >= 2: subprocess.run(['git', 'init', '-q', '--template=', root], check=True); root = os.path.join(root, '.worker-tmp', 't'); os.makedirs(root)
            bad, secs = one(root, rules)
        finally: shutil.rmtree(d, ignore_errors=True)
        for _ in range(20):   # launchd 拿掉工作要一下子,等它不見再跑下一次
            if not job(): break
            time.sleep(0.5)
        allbad += len(bad); print('第 %d 次(%s):25 步,%d 步不對,%.1f 秒' % (n + 1, name, len(bad), secs))
        for x in bad: print('   ', x)
    if job(): out('launchctl', 'remove', LABEL); time.sleep(1); print('留下的 launchd 小工作拿掉了,現在還在嗎:', job())
    print('全部都對' if allbad == 0 else '有不對的,看上面'); return 0 if allbad == 0 else 1
sys.exit(main())
