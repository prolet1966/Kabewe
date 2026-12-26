import sys, pathlib, statistics
lines = pathlib.Path(sys.argv[1]).read_text().splitlines()
rows = [l.split() for l in lines if l and not l.startswith('#') and l.split()[2]=='0']
if not rows:
    sys.exit('未检测到无供电样本')
elapsed = int(rows[-1][1])-int(rows[0][1])
print(f'无供电样本 {len(rows)}，跨度 {elapsed/60:.1f} 分钟')
print(f'电量 {rows[0][4]}% → {rows[-1][4]}%')
if elapsed and int(rows[0][3]) and int(rows[-1][3]):
    change = (int(rows[0][3])-int(rows[-1][3]))/1000
    print(f'整机电荷减少 {change:.1f} mAh，平均电流 {change*3600/elapsed:.1f} mA')
pss=[int(r[6])/1024 for r in rows if r[6].isdigit()]
if pss:
    print(f'PSS 均值 {statistics.mean(pss):.1f} MiB，峰值 {max(pss):.1f} MiB')
print('桌面可见样本',sum('mVisible=true' in r for r in rows))
print('不同渲染时间戳',len({s for r in rows for s in r if s.startswith('t=')}))
print('末行', lines[-1])
