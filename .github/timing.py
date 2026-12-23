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
                    main.write_text(old.replace(const,'"'+change+'"'))
                elapsed=run('cargo','build','--quiet','--profile',profile,cwd=crate,env=env)
                print(name,profile,version,change,elapsed,(crate/'target'/folder/name).stat().st_size,stats.read_text() if stats.exists() else '',flush=True)
            main.write_text(old)
            shutil.rmtree(crate/'target')
