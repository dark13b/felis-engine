# Questions, sources and experimental controls

| Question | Comparison | Metric |
|---|---|---|
| RQ01 Procedural walking | Manually keyed B0 vs planner B1 | Contact phase error and blinded preference |
| RQ02 Capture | B2 with and without real trajectories | Held-out 3D landmark error |
| RQ03 Individuality | Same and different cats at matched speed | Cross-session style retrieval |
| RQ04 Articulation | Shoulder/spine switch with matched route | Landmark error, volume, observer ranking |
| RQ05 Memory | Identical path, memory off vs on | Per-paw overlap ticks |
| RQ06 Muscles | Skeletal vs corrective vs simulated | Section area change and compute cost |
| RQ07 Neural prediction | Persistence vs MLP and temporal models | Held-out paw accuracy, F1 and latency |
| RQ08 Capture views | One vs two vs three synchronized views | Calibrated 3D error and coverage |
| RQ09 Generalization | Unseen slopes, gaps and surfaces | Success rate and pad slip |
| RQ10 Runtime | Same route, fixed step, independent displays | P95 CPU and visual quality |

B2 means procedural gait with IK. B3 requires full physics. B4 requires an integrated neural controller. The first preview implements a kinematic B2-style study with a load-transfer proxy. Neither the ablations nor timing numbers represent all five baselines. Report negative results. Split real observations by cat and session before windowing. Bootstrap confidence intervals over independent sessions when available, never over adjacent ticks from one script.

## Sources

- [CAT](https://web.cs.ucdavis.edu/~neff/papers/CAT_MiG.pdf) motivates drawing a path and coordinating footfalls.
- [CatBCS](https://www.frontiersin.org/journals/veterinary-science/articles/10.3389/fvets.2026.2008594/full), [forelimb neuromechanics](https://github.com/BorisPrilutskyLab/CatForelimbNeuromechanics), [hindlimb modelling](https://pmc.ncbi.nlm.nih.gov/articles/PMC2043500/) and [scapula motion](https://pubmed.ncbi.nlm.nih.gov/1164673/) inform the anatomical validation agenda. No fitted biological parameters were imported.
- [Obstacle memory](https://pubmed.ncbi.nlm.nih.gov/16436604/) motivated the pause. Our height latch is a designed control condition. [Avoidance](https://pubmed.ncbi.nlm.nih.gov/28356468/) and [landing](https://pubmed.ncbi.nlm.nih.gov/31531125/) motivate future tests.
- [XSXB-Mocap](https://github.com/sparklecatta-lang/XSXB-Mocap), [Conceptual Smooth Rigging](https://github.com/gokayfem/conceptual-smooth-rigging), [CatFACS](https://github.com/AnimalFACS/CatFACS) and [Cat Royale](https://zenodo.org/records/24133446) inform evaluation. No clips or rig assets are bundled.
- [AI4Animation](https://github.com/sebastianstarke/AI4Animation), [Learned Motion Matching](https://www.theorangeduck.com/media/uploads/other_stuff/Learned_Motion_Matching.pdf) and [Ozz Rust](https://github.com/SlimeYummy/ozz-animation-rs) are architecture references.
- [ActionMeshV2](https://github.com/facebookresearch/ActionMeshV2), [Animal Avatar](https://github.com/facebookresearch/AnimalAvatar) and [Felis robot](https://frank-zy-dou.github.io/blog/felis/index.html) are separate research projects. There is no affiliation.

All links are references. No permission to reuse third-party datasets, code, images or weights is inferred from this bibliography.
