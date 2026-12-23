#!/bin/bash
# 只看不改:這台 Mac 有哪些常駐或定時的項目,會不會碰到跑刀的檢查範圍。
# 範圍:家目錄下的 .ez2-aib、Library/Application Support/app.Ez2.AIB、Library/LaunchAgents(這三個有變,那一趟就不收)。
# 只印名稱、時間、次數,不印檔案內容;家目錄印成 ~。輸出有檔名,只貼在內部,不上公開倉。
echo "台北時間 $(TZ=Asia/Taipei date '+%m-%d %H:%M')"
python3 -I - "$HOME" "$(id -u)" <<'P'
import glob,os,plistlib,re,subprocess,sys,time
home,uid=sys.argv[1:]; sh=lambda t:str(t).replace(home,'~')
print('== 1. 定時或常駐的項目(碰 = 設定裡提到 .ez2-aib、app.Ez2 或 aib)')
for d,dom in ((home+'/Library/LaunchAgents','gui/'+uid),('/Library/LaunchAgents','gui/'+uid),('/Library/LaunchDaemons','system')):
    for f in sorted(glob.glob(d+'/*.plist')):
        try:
            with open(f,'rb') as h: p=dict(plistlib.load(h))
        except Exception as e: print('  看不懂',sh(f),type(e).__name__); continue
        l=p.get('Label','?'); hit=bool(re.search(r'\.ez2-aib|app\.Ez2|\baib',str(p),re.I))
        if not hit and dom=='system': continue
        w=[k+'='+(sh(p[k]) if type(p[k]) in (int,bool) or k=='StartCalendarInterval' else '有') for k in ('StartInterval','StartCalendarInterval','KeepAlive','RunAtLoad','WatchPaths','Disabled') if k in p]
        o=[sh(p[k]) for k in ('StandardOutPath','StandardErrorPath') if k in p]
        t=''
        for q in ([dom] if dom=='system' else [dom,'user/'+uid]):
            try: t=t or subprocess.run(['launchctl','print',q+'/'+l],capture_output=True,text=True,timeout=10).stdout
            except Exception: pass
        g=lambda k:(re.search(r'^\s*'+k+r' = (.*)$',t,re.M) or [0,'看不到'])[1]
        print('  %s %s | %s | 跑過 %s 次,狀態 %s | 寫 %s'%('碰  ' if hit else '不碰',l,' '.join(w) or '沒有定時',g('runs'),g('state'),' '.join(sorted(set(o))) or '沒寫'))
print('== 2. crontab(提到 aib 的,只印時間)')
try: t=subprocess.run(['crontab','-l'],capture_output=True,text=True,timeout=10).stdout
except Exception: t=''
print(''.join('  '+' '.join(x.split()[:1 if x.lstrip()[0]=='@' else 5])+'\n' for x in t.splitlines() if re.search('aib|ez2',x,re.I) and re.match(r'\s*[@\d*]',x)) or '  沒有')
print('== 3. 範圍裡最近 9 天改過的檔(新的在前,最多 150 個)')
r=[]
for top in ('.ez2-aib','Library/Application Support/app.Ez2.AIB','Library/LaunchAgents'):
    for d,_,fs in os.walk(os.path.join(home,top)):
        for n in fs:
            try: m=os.lstat(os.path.join(d,n)).st_mtime
            except OSError: continue
            if time.time()-m<9*86400: r.append((m,os.path.relpath(os.path.join(d,n),home)))
r.sort(reverse=True)
for m,p in r[:150]: print('  '+time.strftime('%m-%d %H:%M',time.localtime(m)),p)
print('共',len(r),'個')
P
