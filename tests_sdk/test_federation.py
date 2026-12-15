import json
import os
from pathlib import Path
import unittest
from cryopg_dag_sdk import Client,DagError
from cryopg_dag_sdk.federation import accept_manifest,analyze

ROOT=Path(__file__).resolve().parents[1]
MANIFEST=(ROOT/"federation/manifest.json").read_bytes()
EX=(ROOT/"examples/diamond.dag").read_text()

class FederationTests(unittest.TestCase):
    def test_actual_local_contract_adapter(self):
        client=Client(Path(os.environ["DAG_BINARY"]).resolve())
        self.assertEqual(analyze(client,MANIFEST,EX)["critical"]["duration"],"8")
    def test_unknown_version(self):
        for v in (2,True,"1"):
            m=json.loads(MANIFEST);m["apiVersion"]=v
            with self.assertRaises(DagError):accept_manifest(json.dumps(m).encode())
    def test_permission_escalation(self):
        for key in ("execute","network"):
            m=json.loads(MANIFEST);m["permissions"][key]=True
            with self.assertRaises(DagError):accept_manifest(json.dumps(m).encode())
    def test_unknown_transport_and_capability(self):
        for key,v in (("transport","remote"),("capabilities",["graph.execute"])):
            m=json.loads(MANIFEST);m[key]=v
            with self.assertRaises(DagError):accept_manifest(json.dumps(m).encode())
    def test_malformed_and_oversize(self):
        for m in (b"{}",b"x"*4097,b'{"apiVersion":1,"apiVersion":2}'):
            with self.assertRaises(DagError):accept_manifest(m)
