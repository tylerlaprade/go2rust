import os,subprocess,shutil
g=lambda *a:subprocess.run(['git',*a],capture_output=True).stdout
def ls(c):
    d={}
    for l in g('ls-tree','-r',c,'tests/').decode().splitlines():
        h,p=l.split('\t'); q=p.split('/')
        k='/'.join(q[1:3]) if q[1]=='XFAIL' else q[1]
        d.setdefault(k,{})[p]=(h.split()[2],h.split()[0])
    return {k:v for k,v in d.items() if f'tests/{k}/main.go' in v and f'tests/{k}/expected_output.txt' in v}
base=lambda k:k.replace('XFAIL/','')
old,new={base(k):(k,v) for k,v in ls('HEAD').items()},{base(k):(k,v) for k,v in ls('FETCH_HEAD').items()}
key=('main.go','expected_output.txt','.go2rust.toml')
sig=lambda e:{f:e[1].get(f'tests/{e[0]}/{f}') for f in key}
n=0
for b,e in new.items():
    if b in old and sig(old[b])==sig(e): continue
    n+=1
    for p,(h,mode) in e[1].items():
        if p.endswith(('.rs','Cargo.toml','Cargo.lock')) or mode in('120000','160000'): continue
        to='tests/NOW/'+b+p[len('tests/'+e[0]):]; os.makedirs(os.path.dirname(to),exist_ok=True); open(to,'wb').write(g('cat-file','blob',h))
print('now',n)
G=os.environ['GBE']+'/examples/'; n=0
for x in sorted(os.listdir(G)):
    if not os.path.isdir(G+x): continue
    go=[f for f in os.listdir(G+x) if f.endswith('.go') and not f.endswith('_test.go')]
    if len(go)!=1: continue
    n+=1; shutil.copytree(G+x,'tests/GBE/'+x,ignore=shutil.ignore_patterns('*.sh','*.hash','*_test.go')); os.rename(f'tests/GBE/{x}/{go[0]}',f'tests/GBE/{x}/main.go')
print('gbe',n)
