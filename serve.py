import http.server, socketserver, os, sys
os.chdir(os.path.join(os.path.dirname(os.path.abspath(__file__)), "dist"))
socketserver.ThreadingTCPServer.allow_reuse_address = True
port = int(sys.argv[1]) if len(sys.argv) > 1 else 8091
s = socketserver.ThreadingTCPServer(("127.0.0.1", port), http.server.SimpleHTTPRequestHandler)
print(f"serving dist on 127.0.0.1:{port}", flush=True)
s.serve_forever()
