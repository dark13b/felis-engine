"""Compare every 120 Hz frame across all three entry points."""
from pathlib import Path
import ctypes as c
import subprocess
import math
import json
import felis

root = Path(felis.__file__).parent
lib = c.CDLL(str(root / 'felis_ffi.dll'))
lib.felis_create.restype = c.c_void_p
cat = c.c_void_p(lib.felis_create())
assert cat
for name in ['felis_get_pose','felis_get_contacts','felis_advance_001']:
    getattr(lib,name).restype = c.c_bool
pose = (c.c_float*120)()
contacts = (c.c_uint8*4)()
py = felis.Cat()
try:
    with subprocess.Popen([str(root/'felis-cli.exe'),'trace'],stdout=subprocess.PIPE,text=True) as proc:
        for k,line in enumerate(proc.stdout):
            ref = json.loads(line)
            assert ref == json.loads(py.pose()), k
            assert lib.felis_get_pose(cat,pose)
            assert lib.felis_get_contacts(cat,contacts)
            assert list(contacts) == ref['contacts'] == py.contacts()
            r = ref['rig']
            coords = [ref['root'],*r['spine'],r['neck'],r['head'],
                      *(p for leg in r['legs'] for p in leg),*r['tail']]
            assert len(coords) == 40
            assert all(math.isclose(a,b,abs_tol=0.000001) for a,b in
                       zip(pose,(x for p in coords for x in p),strict=True)), k
            assert py.advance() == lib.felis_advance_001(cat) == (k < 1800)
        assert k == 1800 and proc.wait() == 0
finally:
    lib.felis_destroy(cat)
print("PASS 1801 frames / 40 landmarks / four contacts")
