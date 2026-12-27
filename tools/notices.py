"""Collect packaged dependency license texts for the Windows binary."""
import json
import subprocess
import sys
from pathlib import Path

packages = json.loads(subprocess.check_output(['cargo','metadata','--locked','--offline',
    '--format-version','1','--filter-platform','x86_64-pc-windows-msvc']))['packages']
out = Path(sys.argv[1])
with out.open('w',encoding='utf-8') as f:
    for p in sorted(packages,key=lambda p:p['name']):
        if not p['source']:
            continue
        folder = Path(p['manifest_path']).parent
        files = [q for q in folder.iterdir() if q.is_file() and q.name.lower().startswith(('license','licence','notice','copyright','copying'))]
        if p['name']=='epaint_default_fonts':
            files.extend((folder/'fonts').glob('*.txt'))
        if p['license_file']:
            files.append(folder/p['license_file'])
        if not files:
            print(p['name'],p['license'])
        print(p['name'],p['version'],p['license'],p['repository'] or '',file=f)
        for path in sorted(set(files)):
            print(path.name,path.read_text(encoding='utf-8',errors='replace'),sep='\n',file=f)
        print('-'*70,file=f)
