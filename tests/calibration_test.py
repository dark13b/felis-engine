import tempfile
from pathlib import Path
import sys

import cv2
import numpy as np

sys.path.insert(0,str(Path(__file__).resolve().parents[1]/"python"))
from calibrate import calibrate

cv2.setNumThreads(2)
with tempfile.TemporaryDirectory() as tmp:
    root=Path(tmp)
    k=np.array([[720.,0,480],[0,720,320],[0,0,1]])
    for camera,dx in (("left",0.),("right",-0.1)):
        folder=root/camera
        folder.mkdir()
        board=np.kron((np.indices((7,10)).sum(axis=0)%2).astype(np.uint8),np.ones((60,60),np.uint8))*255
        edges=np.float32([[-.15,-.105,0],[.15,-.105,0],[.15,.105,0],[-.15,.105,0]])
        corners=np.float32([[0,0],[600,0],[600,420],[0,420]])
        for i in range(12):
            rt=np.array([.23*np.sin(i),.36*np.cos(i),.15*np.sin(i/2)])
            tr=np.array([dx+.04+.035*np.sin(i),.03*np.cos(i),.59+.015*i])
            q=cv2.projectPoints(edges,rt,tr,k,None)[0].reshape(4,2)
            image=cv2.warpPerspective(board,cv2.getPerspectiveTransform(corners,q),(960,640),borderValue=180)
            cv2.imwrite(str(folder/f"{i:02}.png"),image)
    ks,_,proj,rms=calibrate(root,(9,6),.03)
    baseline=np.linalg.norm(np.linalg.solve(ks[1],proj[1,:,3]))
    print("Synthetic calibration RMS, baseline",rms,baseline)
    assert abs(baseline-.1)<.005 and rms<.5
