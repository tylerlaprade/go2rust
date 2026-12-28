import os,subprocess,sys,re
root=sys.argv[1]; i,k=map(int,sys.argv[2].split('/'))
os.chdir(root)
def own(d,sub=''):
    return sorted(sub+x for x in os.listdir(d) if os.path.exists(f'{d}/{x}/main.go') and (sub=='GBE/' or os.path.exists(f'{d}/{x}/expected_output.txt')))
names=own('tests')+own('tests/XFAIL','XFAIL/')+own('tests/NOW','NOW/')+own('tests/GBE','GBE/')
mine=names[i::k]
def go(d):
    if subprocess.run(['go','build','-o','/tmp/p','.'],cwd=d,capture_output=True).returncode: return None
    try: r=subprocess.run(['/tmp/p'],cwd=d,stdin=open(d+'/stdin.txt') if os.path.exists(d+'/stdin.txt') else subprocess.DEVNULL,stdout=subprocess.PIPE,stderr=subprocess.STDOUT,timeout=20)
    except subprocess.TimeoutExpired: return None
    return r.returncode,r.stdout
trace=lambda b: re.split(rb'(?m)^goroutine \d+ \[',b)[0].strip()
keep=[]
for n in mine:
    d='tests/'+n
    if n[:4] in('GBE/','NOW/'):
        a,b=go(d),go(d)
        if a is None or b is None: print(f'FIX {n} go-1.24-cannot'); continue
        if n[:4]=='GBE/':
            if a!=b: print(f'FIX {n} go-varies'); continue
            open(d+'/expected_output.txt','wb').write(a[1])
            if a[0]: open(d+'/.go2rust.toml','w').write(f'exit_status = {a[0]}\n')
        elif trace(a[1])!=trace(open(d+'/expected_output.txt','rb').read()): print(f'FIX {n} go-1.24-differs'); continue
    keep.append(n)
open('/tmp/names','w').write('\n'.join(keep)+'\n')
