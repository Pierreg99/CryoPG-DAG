import http.client
import json
import os
from pathlib import Path
import subprocess
import sys
import threading
import unittest

from cryopg_dag_sdk import Client, DagError, MAX_IR
from cryopg_dag_sdk.rest import make_server

ROOT=Path(__file__).resolve().parents[1]
BIN=Path(os.environ["DAG_BINARY"]).resolve()
EX=(ROOT/"examples/diamond.dag").read_text()
META={"io.modelcontextprotocol/protocolVersion":"2026-07-28",
      "io.modelcontextprotocol/clientInfo":{"name":"fixture","version":"1"},
      "io.modelcontextprotocol/clientCapabilities":{}}

class SdkTests(unittest.TestCase):
    def test_real_compiler(self):
        c=Client(BIN)
        self.assertTrue(c.validate(EX))
        self.assertEqual(c.analyze(EX),{"canonical":EX,"order":["a","b","c","d"],"critical":{"duration":"8","nodes":["a","b","d"]}})

    def test_invalid_graph_and_size(self):
        c=Client(BIN)
        for value in ("invalid","x"*(MAX_IR+1),None):
            with self.assertRaises(DagError): c.analyze(value)
        with self.assertRaises(DagError): Client("relative")

    def test_rest_real_http(self):
        with make_server(Client(BIN)) as server:
            worker=threading.Thread(target=server.serve_forever,daemon=True);worker.start()
            try:
                def post(payload,headers=None):
                    conn=http.client.HTTPConnection("127.0.0.1",server.server_port,timeout=10)
                    conn.request("POST","/v1/analyze",payload,headers or {"Content-Type":"application/json"})
                    response=conn.getresponse();data=json.loads(response.read());conn.close();return response.status,data
                code,value=post(json.dumps({"ir":EX}))
                self.assertEqual(code,200);self.assertEqual(value["critical"]["duration"],"8")
                self.assertEqual(post(json.dumps({"path":"/etc/passwd"}))[0],400)
                self.assertEqual(post('{"ir":"a","ir":"b"}')[0],400)
                self.assertEqual(post(json.dumps({"ir":EX}),{"Content-Type":"application/json","Origin":"https://untrusted.example"})[0],403)
                self.assertEqual(post(json.dumps({"ir":EX}),{"Content-Type":"application/json","Host":"untrusted.example"})[0],403)
            finally: server.shutdown();worker.join(timeout=3)

    def test_actual_mcp_stdio(self):
        def msg(i,method,fields=None,meta=META):
            return {"jsonrpc":"2.0","id":i,"method":method,"params":{"_meta":meta,**(fields or {})}}
        requests=[msg(1,"server/discover"),msg(2,"tools/list"),
                  msg(3,"tools/call",{"name":"dag_analyze","arguments":{"ir":EX}}),
                  msg(4,"tools/call",{"name":"dag_analyze","arguments":{"ir":"invalid"}}),
                  msg(5,"tools/call",{"name":"dag_analyze","arguments":{"path":"/etc/passwd"}}),
                  msg(6,"tools/list",meta={**META,"io.modelcontextprotocol/protocolVersion":"1900-01-01"}),
                  {"jsonrpc":"2.0","id":7,"method":"tools/list","params":{}},
                  {"jsonrpc":"2.0","method":"notifications/ignored"}]
        wire="".join(json.dumps(x)+"\n" for x in requests)
        proc=subprocess.run([sys.executable,"-m","cryopg_dag_sdk.mcp","--binary",str(BIN)],input=wire,text=True,capture_output=True,timeout=20)
        self.assertEqual(proc.returncode,0,proc.stderr)
        responses=[json.loads(line) for line in proc.stdout.splitlines()]
        self.assertEqual(len(responses),7)
        self.assertEqual(responses[0]["result"]["supportedVersions"],["2026-07-28"])
        self.assertEqual(responses[1]["result"]["tools"][0]["name"],"dag_analyze")
        self.assertEqual(json.loads(responses[2]["result"]["content"][0]["text"])["critical"]["duration"],"8")
        self.assertTrue(responses[3]["result"]["isError"])
        self.assertEqual(responses[4]["error"]["code"],-32602)
        self.assertEqual(responses[5]["error"]["code"],-32022)
        self.assertEqual(responses[6]["error"]["code"],-32602)

if __name__=="__main__":unittest.main()
