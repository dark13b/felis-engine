"""Reproducible synthetic sessions, local tracking and calibrated reconstruction."""
import argparse
import json
from pathlib import Path

import cv2
import numpy as np


def write_session(file, profile, split, label):
    import felis
    cat = felis.Cat(**profile)
    points, contact, phase, speed = [], [], [], []
    for k in range(felis.END+1):
        if k:
            cat.advance()
        row = json.loads(cat.pose())
        rig = row["rig"]
        body = [row["root"], *rig["spine"], rig["neck"], rig["head"],
                *(p for leg in rig["legs"] for p in leg), *rig["tail"]]
        points.append(body)
        contact.append(row["contacts"])
        phase.append(row["phase"])
        speed.append(row["speed"])
    metadata = dict(source="Felis 001 procedural", license="Apache-2.0", access="public",
                    fps=120, split=split, session=label, profile=profile, layout="Felis40")
    np.savez_compressed(file, xyz=np.array(points,np.float32), contact=contact,
                        phase=phase, speed=speed, metadata=json.dumps(metadata))


def synthetic(folder):
    folder.mkdir(exist_ok=True,parents=True)
    for k in range(12):
        split = 'train' if k<8 else 'validation' if k<10 else 'test'
        profile = dict(stride=round(0.26+0.01*k,3),scale=0.9+(k*3%11)*0.02,
                       lift=0.022+(k%5)*0.007,height=0.035+(k%3)*0.02)
        write_session(folder/f"sim{k:02}.npz",profile,split,f"sim{k:02}")


def reconstruct(xy, cameras, min_conf=0.7, max_error=4.0):
    """xy[V,T,J,3] pixel u,v,confidence. cameras[V,3,4] in calibrated, undistorted pixels."""
    if xy.ndim!=4 or xy.shape[-1]!=3 or cameras.shape!=(len(xy),3,4) or len(xy)<2:
        raise ValueError("Need at least two synchronized views and matching projection matrices")
    xyz = np.full((*xy.shape[1:3],3), np.nan)
    err = np.full(xy.shape[1:3],np.nan)
    for t,j in np.ndindex(*err.shape):
        observations = xy[:,t,j]
        good = np.isfinite(observations).all(1) & (observations[:,2]>=min_conf)
        if good.sum()<2:
            continue
        p = cameras[good]
        uv = observations[good,:2]
        a = (uv[:,:,None]*p[:,2:3]-p[:,:2]).reshape(-1,4)
        _,s,v = np.linalg.svd(a)
        if s[2]<1e-8 or abs(v[-1,3])<1e-8:
            continue
        point = v[-1]/v[-1,3]
        projected = p@point
        if np.any(projected[:,2]<=0):
            continue
        error = np.linalg.norm(projected[:,:2]/projected[:,2:]-uv,axis=1).max()
        err[t,j] = error
        if error<=max_error:
            xyz[t,j] = point[:3]
    return xyz,err


def track(video,seeds,output):
    """Manually seeded Lucas-Kanade. Drop occluded/unreliable points, never upload."""
    src = cv2.VideoCapture(str(video))
    ok,frame = src.read()
    if not ok:
        raise ValueError("No video frames")
    previous = cv2.cvtColor(frame, cv2.COLOR_BGR2GRAY)
    pts = np.array(json.loads(seeds.read_text()),np.float32).reshape(-1,1,2)
    h,w = previous.shape
    if not np.isfinite(pts).all() or (pts<0).any() or (pts>=[w,h]).any():
        raise ValueError("Seed outside first frame")
    valid = np.ones(len(pts),bool)
    frames = []
    while True:
        frames.append(np.c_[pts[:,0],valid.astype(float)])
        ok,frame = src.read()
        if not ok:
            break
        gray = cv2.cvtColor(frame, cv2.COLOR_BGR2GRAY)
        new,status,_ = cv2.calcOpticalFlowPyrLK(previous,gray,pts,None)
        back,reverse,_ = cv2.calcOpticalFlowPyrLK(gray,previous,new,None)
        valid &= (status[:,0]>0)&(reverse[:,0]>0)&(np.linalg.norm((back-pts)[:,0],axis=1)<1.5)
        valid &= ((new>=0)&(new<[w,h])).all(axis=(1,2))
        pts[valid] = new[valid]
        previous = gray
    fps = src.get(cv2.CAP_PROP_FPS)
    src.release()
    np.savez_compressed(output,xy=frames,fps=fps,access="private")


def match(query,bank):
    """Exact query by relative body landmarks, root velocity and paw support."""
    def features(data):
        xyz = data['xyz']
        rel = (xyz[:,1:26]-xyz[:,:1]).reshape(len(xyz),-1)
        velocity = np.gradient(xyz[:,0],axis=0)*120
        return np.c_[rel,velocity*0.25,data['contact']*0.15]
    a,b = features(query),features(bank)
    idx = np.arange(0,len(a),12)
    distance = np.stack([np.linalg.norm(b-f,axis=1) for f in a[idx]])
    return idx, distance.argmin(1), distance.min(1)


if __name__=="__main__":
    ap = argparse.ArgumentParser()
    sub = ap.add_subparsers(dest='cmd',required=True)
    sub.add_parser("synthetic").add_argument("folder",type=Path)
    t = sub.add_parser("track")
    for name in ("video","seeds","output"):
        t.add_argument(name,type=Path)
    r = sub.add_parser("triangulate")
    r.add_argument("calibrated")
    r.add_argument("output")
    m = sub.add_parser("match")
    m.add_argument("query")
    m.add_argument("bank")
    m.add_argument("output")
    args = ap.parse_args()
    if args.cmd=="synthetic":
        synthetic(args.folder)
    elif args.cmd=="track":
        track(args.video,args.seeds,args.output)
    elif args.cmd=="triangulate":
        with np.load(args.calibrated) as data:
            xyz,err = reconstruct(data["xy"],data["cameras"])
        np.savez_compressed(args.output,xyz=xyz,max_px=err,access="private")
    else:
        with np.load(args.query) as query,np.load(args.bank) as bank:
            ids,nearest,error = match(query,bank)
        np.savetxt(args.output,np.c_[ids,nearest,error],delimiter=",",header="query_tick,bank_tick,distance")
