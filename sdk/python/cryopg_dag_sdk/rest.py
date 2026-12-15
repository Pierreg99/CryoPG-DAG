"""Single-request-at-a-time loopback REST adapter, not a public service."""
import argparse
from http.server import BaseHTTPRequestHandler, HTTPServer
from . import Client, DagError
from .wire import MAX_MESSAGE, decode, encode

def make_server(client, port=0):
    class Handler(BaseHTTPRequestHandler):
        def setup(self):
            self.request.settimeout(5)
            super().setup()
        def log_message(self, *_):
            pass
        def respond(self, code, body):
            raw = encode(body)
            self.send_response(code)
            self.send_header("Content-Type","application/json")
            self.send_header("Cache-Control","no-store")
            self.send_header("X-Content-Type-Options","nosniff")
            self.send_header("Content-Length",str(len(raw)))
            self.send_header("Connection","close")
            self.end_headers()
            self.wfile.write(raw)
            self.close_connection = True
        def allowed(self):
            if (self.headers.get_all("Host") != [f"127.0.0.1:{self.server.server_port}"]
                    or self.headers.get("Origin") is not None
                    or self.headers.get("Transfer-Encoding") is not None):
                self.respond(403,{"error":"local request denied"})
                return False
            return True
        def do_GET(self):
            if not self.allowed(): return
            if self.path == "/v1/health":
                self.respond(200,{"status":"ok","version":1})
            else: self.respond(404,{"error":"not found"})
        def do_POST(self):
            if not self.allowed(): return
            if self.path != "/v1/analyze":
                self.respond(404,{"error":"not found"});return
            lengths = self.headers.get_all("Content-Length") or []
            if self.headers.get_content_type() != "application/json" or len(lengths)!=1 or not lengths[0].isascii() or not lengths[0].isdigit():
                self.respond(400,{"error":"invalid content headers"});return
            if len(lengths[0])>8 or int(lengths[0])>MAX_MESSAGE:
                self.respond(413,{"error":"request too large"});return
            try:
                raw=self.rfile.read(int(lengths[0]))
                if len(raw)!=int(lengths[0]): raise ValueError("truncated")
                body=decode(raw)
                if not isinstance(body,dict) or set(body)!={"ir"}: raise ValueError("invalid fields")
                result=client.analyze(body["ir"])
            except (ValueError,DagError,TimeoutError):
                self.respond(400,{"error":"invalid graph or request"});return
            self.respond(200,result)
    return HTTPServer(("127.0.0.1",port),Handler)

def main():
    parser=argparse.ArgumentParser()
    parser.add_argument("--binary",required=True)
    parser.add_argument("--port",type=int,default=8001)
    args=parser.parse_args()
    with make_server(Client(args.binary),args.port) as server:
        print(server.server_port,flush=True)
        server.serve_forever()

if __name__=="__main__":
    main()
