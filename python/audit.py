"""Independent surface checks on the default model sampled at 30 Hz."""
import json
import subprocess
import sys
import numpy as np

# Parts 5:33 are the four seven-element limbs (3 shafts, pad, 3 toes).
def rotation(q):
    x,y,z,w=q
    return np.array([[1-2*(y*y+z*z),2*(x*y-z*w),2*(x*z+y*w)],
                     [2*(x*y+z*w),1-2*(x*x+z*z),2*(y*z-x*w)],
                     [2*(x*z-y*w),2*(y*z+x*w),1-2*(x*x+y*y)]])

def audit(exe):
    samples=np.arange(256)+0.5
    angle=samples*np.pi*(3-np.sqrt(5))
    y=1-2*samples/len(samples)
    width=np.sqrt(1-y*y)
    sphere=np.c_[width*np.cos(angle),y,width*np.sin(angle)]
    floor=0
    hits=[0]*4
    frames=0
    with subprocess.Popen([exe,"model"],stdout=subprocess.PIPE,text=True) as proc:
        for line in proc.stdout:
            tick,_,parts=json.loads(line)
            frames+=1
            for i in range(4):
                intersects=False
                for p in parts[8+7*i:12+7*i]:
                    mesh=(sphere*p["radii"])@rotation(p["rotation"]).T+p["center"]
                    floor=min(floor,float(mesh[:,1].min()))
                    intersects |= bool(((np.abs(mesh[:,0]-2)<0.55)&(mesh[:,1]<0.055)&
                                        (np.abs(mesh[:,2]+0.64)<0.022)).any())
                hits[i]+=int(intersects)
        assert proc.wait()==0 and frames==451
    print(json.dumps(dict(frames=frames,points_per_ellipsoid=len(samples),
                          paw_surface_overlap_frames=hits,lowest_paw_mm=floor*1000),indent=2))

if __name__=="__main__":
    audit(sys.argv[1])
