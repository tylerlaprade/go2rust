import os
from pathlib import Path
import subprocess
import time
import shutil

def run(*argv, **kwargs):
    t = time.monotonic()
    subprocess.run(argv, check=True, **kwargs)
    return round(time.monotonic()-t,3)

here=Path.cwd()
root=Path(os.environ['RUNNER_TEMP'])/'size'
root.mkdir()
for version,repo in [('before',here/'before'),('after',here)]:
    tool=root/version
    run('go','build','-o',tool,'./cmd/go2rust-rules',cwd=repo)
for name,path in [('lines','tools/testdata/positions'),('http','cmd/go2rust-rules/testdata/files_processes_http')]:
    if name=='http' and os.environ['RUNNER_ARCH']=='X64' and os.environ['RUNNER_OS']=='macOS':
        continue
    for version,repo in [('before',here/'before'),('after',here)]:
        crate=root/('out-'+version)/name
        run(root/version,'-runtime',repo/'rt','-cache',root/('std-'+version),here/path,crate)
        run('cargo','fetch',cwd=crate)
    for profile,folder in [('dev','debug'),('release','release')]:
        for version in ['before','after']:
            crate=root/('out-'+version)/name
            main=crate/'main_go.rs'
            old=main.read_text()
            stats=crate/'times'
            env=dict(os.environ, RUSTFLAGS='-Awarnings', GO2RUST_LINK_STATS=str(stats))
            for change in ['clean','edit','edit2']:
                if change!='clean':
                    const='"logged"' if name=='lines' else '"done"'
                    assert const in old
                    if name=='lines':
                        main.write_text(old.replace(' + 4isize',' + 5isize') if change=='edit' else old.replace(' + 4isize',' + 6isize'))
                        if main.read_text()==old:
                            main.write_text(old.replace(const,'"'+change+'"'))
                    else:
                        main.write_text(old.replace(const,'"'+change+'"'))
                elapsed=run('cargo','build','--quiet','--profile',profile,cwd=crate,env=env)
                print(name,profile,version,change,elapsed,(crate/'target'/folder/name).stat().st_size,stats.read_text() if stats.exists() else '',flush=True)
            main.write_text(old)
            if version=='after' and name=='lines':
                import re
                def trace(exe):
                    result=subprocess.run([exe],stdout=subprocess.PIPE,stderr=subprocess.STDOUT,text=True)
                    assert result.returncode==2, result
                    return result.stdout
                exe=crate/'target'/folder/name
                normal=trace(exe)
                print('before removing target',normal,flush=True)
                moved=root/f'moved-{profile}'
                exe.rename(moved)
            shutil.rmtree(crate/'target')

            if version=='after' and name=='lines':
                copied=trace(moved)
                print('after removing target',copied,flush=True)
                if folder=='debug' and os.environ['RUNNER_OS']=='macOS':
                    assert copied.count('Go positions are unavailable')==1 and 'in defer false' in copied and 'runtime.goexit' not in copied
                else:
                    assert copied==normal and 'main.go:17 true' in copied and 'main.go:18: logged' in copied and 'main.main(' in copied
