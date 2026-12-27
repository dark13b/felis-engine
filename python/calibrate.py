"""Rectify a pair of synchronized camera tracks from checkerboard views.

Supply the same ordered corner origin in both views. Both cameras remain fixed.
All captures must have identical resolution. Board pitch is in metres.
"""
import argparse
from pathlib import Path

import numpy as np
import cv2


def calibrate(folder,grid,pitch):
    if not 0<pitch<1:
        raise ValueError("Specify the checkerboard pitch in metres")
    world = np.zeros((np.prod(grid),3),np.float32)
    world[:,:2] = np.mgrid[:grid[0],:grid[1]].T.reshape(-1,2)*pitch
    left,right=[],[]
    size = None
    for a in sorted((folder/"left").glob("*.png")):
        pair = [cv2.imread(str(path),cv2.IMREAD_GRAYSCALE) for path in (a,folder/"right"/a.name)]
        if any(im is None for im in pair):
            raise ValueError("Missing or unreadable board image")
        size = size or pair[0].shape[::-1]
        if any(im.shape[::-1]!=size for im in pair):
            raise ValueError("Mixed image sizes")
        found = [cv2.findChessboardCornersSB(im,grid) for im in pair]
        if all(ok for ok,_ in found):
            left.append(found[0][1])
            right.append(found[1][1])
    if len(left)<10:
        raise ValueError("Need 10 or more valid paired board views")
    boards = [world]*len(left)
    (_,k1,d1,*_),(_,k2,d2,*_) = [cv2.calibrateCamera(boards,points,size,None,None)
                                  for points in (left,right)]
    rms,k1,d1,k2,d2,r,t,_,_ = cv2.stereoCalibrate(
        boards,left,right,k1,d1,k2,d2,size,flags=cv2.CALIB_FIX_INTRINSIC)
    if not np.isfinite(rms) or rms>2 or np.linalg.norm(t)<0.001:
        raise ValueError(f"Calibration rejected. RMS {rms} px. Check geometry and corner ordering.")
    return [k1,k2],[d1,d2],np.stack([k1@np.eye(3,4),k2@np.column_stack([r,t])]),rms


if __name__=="__main__":
    ap = argparse.ArgumentParser()
    ap.add_argument('folder',type=Path)
    ap.add_argument('pitch',type=float)
    ap.add_argument('left')
    ap.add_argument('right')
    ap.add_argument('output')
    ap.add_argument('--grid',type=int,nargs=2,default=[9,6])
    args=ap.parse_args()
    ks,ds,proj,rms = calibrate(args.folder,tuple(args.grid),args.pitch)
    tracks=[]
    rates=[]
    for file,k,d in zip((args.left,args.right),ks,ds):
        with np.load(file) as src:
            rates.append(float(src["fps"]))
            data=src["xy"].copy()
            data[:,:,:2]=cv2.undistortPoints(data[:,:,:2].reshape(-1,1,2),k,d,P=k).reshape(*data.shape[:2],2)
            tracks.append(data)
    if not np.isclose(*rates) or rates[0]<=0:
        raise ValueError("Tracks must have matching frame rates")
    np.savez_compressed(args.output,xy=np.stack(tracks),cameras=proj,rms=rms,fps=rates[0],access="private")
