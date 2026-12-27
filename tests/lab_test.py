"""Check the local optical flow and triangulation paths on known motion."""
import tempfile
import json
import sys
from pathlib import Path
import cv2
import numpy as np

sys.path.insert(0,str(Path(__file__).resolve().parents[1]/'python'))
from lab import reconstruct, track

p = np.array([[[600,0,320,-600*x],[0,600,240,0],[0,0,1,0]] for x in [0.,0.3,0.6]])
rng = np.random.default_rng(12)
xyz = rng.normal(0,0.18,(24,35,3))+[0,0,2]
proj = np.einsum('vij,tkj->vtki',p,np.concatenate([xyz,np.ones((24,35,1))],axis=-1))
xy = proj / proj[:,:,:,2:]
xy[0,0,0,2] = 0
xy[:2,1,0,2] = 0
xy[0,2,0,1] += 200
result,errors = reconstruct(xy,p)
assert np.isnan(result[1:3,0]).all()
assert np.isfinite(result).all(2).sum() == 24*35-2
assert np.nanmax(np.abs(xyz-result)) < 1e-6
with tempfile.TemporaryDirectory() as tmp:
    root = Path(tmp)
    path = root/'motion.avi'
    writer = cv2.VideoWriter(str(path),cv2.VideoWriter_fourcc(*'MJPG'),30,(160,100))
    for i in range(20):
        frame = np.zeros((100,160,3),dtype=np.uint8)
        cv2.rectangle(frame,(30+2*i,30),(57+2*i,64),(255,255,255),-1)
        writer.write(frame)
    writer.release()
    seeds = root/'seeds.json'
    seeds.write_text(json.dumps([[30,30]]))
    track(path,seeds,root/'tracked.npz')
    rows = np.load(root/'tracked.npz')['xy']
    assert len(rows)==20 and rows[-1,0,2] and abs(rows[-1,0,0]-68)<0.5
print("PASS synthetic tracks, occlusion, calibration and reprojection rejection")
