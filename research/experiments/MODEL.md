# Contact MLP 001

Original weights trained locally on synthetic data generated solely from this project. Apache-2.0. Input history is float32 [N,15]. Output logits are [N,4] for LF, RF, LH, RH with zero threshold, six ticks ahead. See research/README.md for feature definitions. The model relies on simulator phase, is sensitive to different phase conventions, and has no validation on ordinary cats. No clinical, animal welfare or safety use. Rebuild with python/train.py and the locked CPU environment.
