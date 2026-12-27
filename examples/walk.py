import json
import felis

cat = felis.Cat()
cat.seek(1200)
pose = json.loads(cat.pose())
print("Paw positions at 10 s", pose["paws"])
assert pose["memory"] and all(cat.contacts())
assert cat.advance()
cat.step(speed=0.2, turn=0.1)
print("Default replay metrics", cat.evaluate())
