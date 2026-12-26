import json
import unittest
from pathlib import Path

root = Path(__file__).resolve().parent
def load(file):
    return json.loads((root/file).read_text(encoding="utf8"))

d = load("evidence.json")

class Trial(unittest.TestCase):
    def test_coverage(self):
        ids = {t["id"] for t in load("../tasks.json")}
        self.assertEqual(ids, {k[:3] for k in d if k.startswith("A")})
        self.assertEqual(load("report.json")["originalCounts"], {"unverified":20})
        self.assertEqual(load("report.json")["counts"]["pass"],5)
        for k,v in d.items():
            self.assertEqual(v["exit"],v["expected"],k)
            if "scenario" in v:
                summary = v["output"][-1]
                self.assertEqual(summary["assertions"],len(v["scenario"]["assertions"]),k)
                self.assertEqual(summary["frame"],v["scenario"]["frames"],k)
                self.assertEqual(summary["passed"],v["expected"]==0,k)

    def test_waves(self):
        self.assertEqual(d["A04"]["roster"],{"29":[],"30":["w1"],"59":["w1"],"60":["w1","w2"],"61":["w1","w2"]})
        self.assertEqual(d["A08 bad"]["roster"]["60"],["w1"])

    def test_failures(self):
        for k,f,a in [("A07 bad",3,550),("A08 bad",60,None),("A09 bad",3,525),("A14 before",3,0)]:
            error=d[k]["output"][-1]["firstFailure"]
            self.assertEqual((error["code"],error["frame"],error["actual"]),("VM_ASSERT",f,a))
        self.assertEqual(d["A06 bad"]["output"]["code"],"E203")
        self.assertEqual(d["A11 bad"]["output"]["code"],"E314")
        self.assertEqual(d["A14 before"]["scenario"],d["A14 after"]["scenario"])

    def test_contracts_and_export(self):
        self.assertTrue(d["A12"]["source"].startswith(d["A12 old"]["source"]))
        for k in ["A11","A12 old","A12"]:
            self.assertEqual({v["status"] for v in d[k]["output"]["verification"]},{"proved"})
        self.assertEqual(d["A13"]["output"]["result"]["assertions"][0]["equals"],500)
        summary=json.loads(d["A13 replay"]["output"].splitlines()[-1].split("]",1)[1])
        self.assertTrue(summary["passed"])
        self.assertEqual(summary["assertions"],1)

    def test_map(self):
        self.assertEqual(len(d["A17"]["output"]["dynamic"]),1)
        self.assertEqual({r["name"] for r in d["A20 refs"]["output"]["references"]},{"guard01","敌军基地-1"})
        self.assertEqual(d["A18 100"]["scenario"]["units"],d["A20"]["scenario"]["units"])
        self.assertEqual(d["A20"]["source"],d["A20 moved"]["source"])
        self.assertEqual(len(d["A19"]["scenario"]["units"]),18)

if __name__=="__main__":
    unittest.main()
