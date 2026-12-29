import csv
import math
from pathlib import Path
import tempfile
import unittest
from verify import EXPECTED, validate

class VerifierTests(unittest.TestCase):
    def test_mutations(self):
        meta = dict(n_paths=10000,n_steps=256,t=1.0,x0=100.0,sha256="a"*64)
        fields = ["impl","scheme","payoff","width","process","n_paths","n_steps","mc_mean","mc_stderr",
                  "ns_per_path_step","paths_per_s","fixture_sha256","rng"]
        rows=[]
        analytic=math.exp(-0.5*0.15**2)/(math.sqrt(2*math.pi)*20)
        for i,s,p in sorted(EXPECTED):
            rng="independent-elworthy" if i=="elworthy" and p=="none" else "shared"
            mean,se=(105.0,0.2) if p=="none" else ((0.0,0.0) if p=="digital_naive" else (analytic,0.0003))
            timing=(2.0,5e8) if p=="none" else (-1,-1)
            rows.append(dict(zip(fields,[i,s,p,"scalar","gbm",10000,256,mean,se,*timing,meta["sha256"],rng])))
        with tempfile.TemporaryDirectory() as tmp:
            path=Path(tmp)
            def write(values):
                with (path/"rows.csv").open("w") as f:
                    writer=csv.DictWriter(f,fieldnames=fields)
                    writer.writeheader()
                    writer.writerows(values)
            write(rows)
            self.assertEqual(validate(path,meta)["rows"],len(EXPECTED))
            for bad in (rows[:-1],rows+[rows[0]], [dict(rows[0],mc_mean="nan")]+rows[1:],
                        [dict(rows[0],fixture_sha256="b"*64)]+rows[1:], [dict(rows[0],n_paths=9)]+rows[1:],
                        [dict(rows[0],mc_stderr=-1)]+rows[1:], [dict(rows[0],rng="bad")]+rows[1:]):
                write(bad)
                with self.assertRaises(ValueError):
                    validate(path,meta)
if __name__=="__main__":
    unittest.main()
