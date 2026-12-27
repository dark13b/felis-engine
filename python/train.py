"""Contact prediction on generated 001 sessions. No personal data or downloads."""
import json
from pathlib import Path
import argparse
import numpy as np
import torch
from torch import nn
import onnxruntime as ort

def dataset(root):
    splits = {name:[] for name in ("train","validation","test")}
    for i in range(12):
        with np.load(root/f"sim{i:02}.npz") as data:
            meta = json.loads(str(data["metadata"]))
            assert meta["source"]=="Felis 001 procedural"
            tips = data["xyz"][:,[13,17,21,25],:]
            v = np.diff(tips,axis=0)*120
            # 50 ms prediction horizon with strictly causal features.
            x = np.c_[tips[1:-6,:,1]*25,v[:-6,:,1],np.linalg.norm(v[:-6],axis=2),
                      data["speed"][1:-6],np.sin(data["phase"][1:-6]*np.pi*2),
                      np.cos(data["phase"][1:-6]*np.pi*2)]
            splits[meta['split']].append(np.c_[x,data["contact"][1:-6],data["contact"][7:]])
    return {k:torch.tensor(np.concatenate(v),dtype=torch.float32) for k,v in splits.items()}

def run(root,out,resume):
    torch.manual_seed(2026)
    torch.set_num_threads(2)
    samples = dataset(root)
    model = nn.Sequential(nn.Linear(15,64),nn.ReLU(),nn.Linear(64,64),nn.ReLU(),nn.Linear(64,4))
    opt = torch.optim.Adam(model.parameters(),lr=0.002)
    loss = nn.BCEWithLogitsLoss()
    out.mkdir(exist_ok=True,parents=True)
    checkpoint = out/"checkpoint.pt"
    first,best=0,float("inf")
    if resume:
        state = torch.load(checkpoint,map_location="cpu",weights_only=True)
        model.load_state_dict(state['model'])
        opt.load_state_dict(state['opt'])
        torch.set_rng_state(state["rng"])
        first,best=state["epoch"]+1,state["best"]
    train, val, test = (samples[k] for k in ("train","validation","test"))
    for epoch in range(first,20):
        for batch in train[torch.randperm(len(train))].split(256):
            opt.zero_grad()
            err = loss(model(batch[:,:15]),batch[:,-4:])
            err.backward()
            opt.step()
        with torch.no_grad():
            valid = loss(model(val[:,:15]),val[:,-4:]).item()
        if valid<best:
            best = valid
            torch.save(model.state_dict(),out/"best.pt")
        torch.save(dict(epoch=epoch,model=model.state_dict(),opt=opt.state_dict(),
                        rng=torch.get_rng_state(),best=best),out/"next.pt")
        (out/"next.pt").replace(checkpoint)
    model.load_state_dict(torch.load(out/"best.pt",weights_only=True))
    model.eval()
    x = test[:,:15].contiguous()
    path = out/"contact.onnx"
    torch.onnx.export(model,x[:1],path,input_names=["history"],output_names=["logits"],
                      opset_version=17,dynamic_axes={"history":{0:"batch"},"logits":{0:"batch"}},dynamo=False)
    runtime = ort.InferenceSession(str(path),providers=["CPUExecutionProvider"])
    logits, = runtime.run(None,{"history":x.numpy()})
    with torch.no_grad():
        delta = float(np.abs(model(x).numpy()-logits).max())
    np.testing.assert_allclose(model(x).detach().numpy(),logits,rtol=1e-4,atol=1e-4)
    actual = test[:,-4:].numpy()
    score = dict(domain="synthetic 001 only",seed=2026,held_out_sessions=2,horizon_ms=50,
                 persistence_accuracy=float((test[:,15:19].numpy()==actual).mean()),
                 mlp_accuracy=float(((logits>=0)==actual).mean()),onnx_max_logit_delta=delta)
    (out/"result.json").write_text(json.dumps(score,indent=2))
    print(score)

if __name__=="__main__":
    ap = argparse.ArgumentParser()
    ap.add_argument("root",type=Path)
    ap.add_argument("out",type=Path)
    ap.add_argument("--resume",action="store_true")
    a=ap.parse_args()
    run(a.root,a.out,a.resume)
