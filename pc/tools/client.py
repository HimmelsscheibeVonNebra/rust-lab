import socket, sys, threading, time

def talk(port, lines, timeout=5.0):
    s = socket.create_connection(("127.0.0.1", port), timeout=timeout)
    f = s.makefile("rw", encoding="utf-8", newline="\n")
    out = []
    for line in lines:
        f.write(line + "\n"); f.flush()
        out.append(f.readline().rstrip("\n"))
    s.close()
    return out

def incr_many(port, n):
    talk(port, ["incr hits"] * n, timeout=30)

if __name__ == "__main__":
    port = int(sys.argv[1]); mode = sys.argv[2]
    if mode == "basic":
        print(talk(port, ["set name Alice", "get name", "fly", "incr n", "quit"]))
    elif mode == "race":
        ts = [threading.Thread(target=incr_many, args=(port, 1000)) for _ in range(2)]
        t0 = time.time(); [t.start() for t in ts]; [t.join() for t in ts]
        print("hits =", talk(port, ["get hits"])[0], "in %.2fs" % (time.time() - t0))
    elif mode == "idle":
        n = int(sys.argv[3]); held = []
        for _ in range(n):
            held.append(socket.create_connection(("127.0.0.1", port), timeout=5))
        try:
            print("with %d idle connections, new client got:" % n, talk(port, ["count"], timeout=3))
        except Exception as e:
            print("with %d idle connections, new client FAILED: %s" % (n, type(e).__name__))
        for s in held: s.close()
