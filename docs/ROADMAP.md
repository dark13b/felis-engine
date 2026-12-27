# Milestones and acceptance gates

| Target | Evidence needed |
|---|---|
| 0.1 | Windows app, CLI, Rust simulator, C and Python SDK, route tests and export |
| 0.2 | Local depth samples and surface-relative contacts on stairs and moving platforms. Replay both directions. Reject unreachable targets. |
| 0.3 | Compare dynamic support, friction, impulse recovery and PD control against kinematics. |
| 0.4 | Separate runtime and reference rigs. Verify joint limits, volume preservation, skin and coat on matched views before adding XPBD. |
| 0.5 | Real calibration and licensed sessions. Start with 25 natural clips and 500–1,000 reviewed frames. Validate CatBCS mapping. |
| 0.6 | Extend retrieval to trajectory and contact-aware temporal selection, blending and foot correction. |
| 0.7 | Compare MLP, temporal and recurrent predictors on held-out animals. Integrate ONNX in Rust only after accuracy and latency checks. |
| 0.8 | Evaluate individual profiles and observable facial, ear and play motions. Keep emotion interpretations separate. |
| 0.9 | Test jumping, landing and traversal, including unreachable targets. |
| 1.0 | Repeat on independent hardware. Audit rights, usability and visuals. Evaluate a separate Unreal adapter only after stability. |

Parallel investigations include 4D reconstruction, reinforcement learning, musculoskeletal forces and learned dynamics. A DOI or paper requires separate publication review. No game content is needed.
