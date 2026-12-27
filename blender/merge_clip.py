"""Blender may export a separate clip per animated node in SCENE mode."""
import json
import struct
import sys
from pathlib import Path

def merge(path):
    buf = path.read_bytes()
    size, = struct.unpack_from("<I",buf,12)
    doc = json.loads(buf[20:20+size])
    clip = {"name":"Felis001","channels":[],"samplers":[]}
    seen = set()
    for anim in doc["animations"]:
        offset = len(clip["samplers"])
        for channel in anim["channels"]:
            target = channel["target"]
            key = (target["node"],target["path"])
            if key in seen:
                raise ValueError("Overlapping channels")
            seen.add(key)
            channel["sampler"] += offset
            clip["channels"].append(channel)
        clip["samplers"].extend(anim["samplers"])
    doc["animations"] = [clip]
    text = json.dumps(doc,separators=(",",":")).encode()
    text += b" "*(-len(text)%4)
    chunks = struct.pack("<I4s",len(text),b"JSON")+text+buf[20+size:]
    path.write_bytes(struct.pack("<4sII",b"glTF",2,len(chunks)+12)+chunks)

if __name__=="__main__":
    merge(Path(sys.argv[-1]))
