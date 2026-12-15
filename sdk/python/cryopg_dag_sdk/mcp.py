"""Read-only stateless MCP 2026-07-28 stdio subset. No external SDK conformance claim."""
import argparse
import sys
from . import Client, DagError
from .wire import MAX_MESSAGE, decode, encode

VERSION="2026-07-28"
PREFIX="io.modelcontextprotocol/"
TOOL={"name":"dag_analyze","description":"Validate and analyze a CRYODAG v1 graph; never execute tasks.",
      "inputSchema":{"type":"object","properties":{"ir":{"type":"string","maxLength":1048576}},
                     "required":["ir"],"additionalProperties":False}}

def error(code,message,reqid=None,data=None):
    value={"jsonrpc":"2.0","error":{"code":code,"message":message}}
    if reqid is not None: value["id"]=reqid
    if data is not None: value["error"]["data"]=data
    return value

def result(reqid,body):
    return {"jsonrpc":"2.0","id":reqid,"result":{"resultType":"complete",**body}}

def handle(client,msg):
    if not isinstance(msg,dict) or msg.get("jsonrpc")!="2.0" or not isinstance(msg.get("method"),str):
        return error(-32600,"Invalid request")
    if "id" not in msg:
        # Notifications have no side effects and receive no response.
        return None
    reqid=msg["id"]
    if type(reqid) not in (str,int):
        return error(-32600,"Invalid request ID")
    params=msg.get("params")
    if not isinstance(params,dict) or not isinstance(params.get("_meta"),dict):
        return error(-32602,"Request metadata required",reqid)
    meta=params["_meta"]
    requested=meta.get(PREFIX+"protocolVersion")
    if requested!=VERSION:
        return error(-32022,"Unsupported protocol version",reqid,{"supported":[VERSION],"requested":requested if isinstance(requested,str) else ""})
    info=meta.get(PREFIX+"clientInfo")
    caps=meta.get(PREFIX+"clientCapabilities")
    if not isinstance(info,dict) or not all(isinstance(info.get(k),str) and info[k] for k in ("name","version")) or not isinstance(caps,dict):
        return error(-32602,"Client metadata required",reqid)
    method=msg["method"]
    fields={k:v for k,v in params.items() if k!="_meta"}
    if method=="server/discover":
        if fields: return error(-32602,"Unexpected parameters",reqid)
        return result(reqid,{"supportedVersions":[VERSION],"capabilities":{"tools":{}},
                             "_meta":{PREFIX+"serverInfo":{"name":"cryopg-dag","version":"0.1.0"}},
                             "instructions":"Read-only graph analysis; no execution."})
    if method=="ping":
        return result(reqid,{}) if not fields else error(-32602,"Unexpected parameters",reqid)
    if method=="tools/list":
        if fields: return error(-32602,"No pagination cursor",reqid)
        return result(reqid,{"tools":[TOOL]})
    if method=="tools/call":
        args=fields.get("arguments")
        if set(fields)!={"name","arguments"} or fields.get("name")!="dag_analyze" or not isinstance(args,dict) or set(args)!={"ir"} or not isinstance(args["ir"],str):
            return error(-32602,"Invalid tool arguments",reqid)
        try:
            output=client.analyze(args["ir"])
            return result(reqid,{"content":[{"type":"text","text":encode(output).decode("utf-8")}],"isError":False})
        except DagError:
            return result(reqid,{"content":[{"type":"text","text":"Invalid graph or compiler failure"}],"isError":True})
    return error(-32601,"Method not found",reqid)

def serve(client,source,sink):
    for _ in range(10_000):
        line=source.readline(MAX_MESSAGE+1)
        if not line: return
        if len(line)>MAX_MESSAGE:
            sink.write(encode(error(-32600,"Message too large"))+b"\n");sink.flush();return
        try: message=decode(line)
        except ValueError: response=error(-32700,"Parse error")
        else: response=handle(client,message)
        if response is not None:
            sink.write(encode(response)+b"\n");sink.flush()

def main():
    parser=argparse.ArgumentParser()
    parser.add_argument("--binary",required=True)
    args=parser.parse_args()
    serve(Client(args.binary),sys.stdin.buffer,sys.stdout.buffer)

if __name__=="__main__":
    main()
