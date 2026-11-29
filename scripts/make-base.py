#!/usr/bin/env python3
"""Makes images/base.cpio.gz, the small Alpine Linux base of the guest
(musl, BusyBox, nano, ncurses), from python-lab's initramfs by leaving out
Python, the Python course code and python-lab's own system files.

    scripts/make-base.py path/to/python-lab/images/rootfs.cpio.gz

images/base.cpio.gz is committed, so this is only needed to refresh the base
(for example after python-lab moves to a newer Alpine or kernel).  To build
the base from Alpine packages directly, see python-lab's scripts/build-images.sh.
"""
import gzip, os, sys

REPO = os.path.dirname(os.path.dirname(os.path.abspath(__file__)))
src = gzip.decompress(open(sys.argv[1], "rb").read())

DROP_PREFIX = ("home/student/", "usr/lib/python3", "usr/lib/libpython3", "opt/py",
               "usr/bin/python", "usr/bin/pip", "usr/bin/pydoc", "usr/bin/idle", "usr/bin/2to3",
               "usr/bin/flask", "usr/local/bin/", "etc/profile.d/", "usr/lib/libsqlite3", "usr/lib/libmpdec")
DROP = {"init", "etc/inittab", "etc/hostname", "etc/hosts", "etc/profile", "sbin/lab-shell"}

out, kept, dropped, i = [], 0, 0, 0
while True:
    assert src[i:i+6] == b"070701", i
    f = [int(src[i+6+8*k:i+14+8*k], 16) for k in range(13)]
    name_start = i + 110
    name = src[name_start:name_start+f[11]-1].decode()
    end = (((name_start + f[11] + 3) & ~3) + f[6] + 3) & ~3
    if name == "TRAILER!!!":
        break
    n = name[2:] if name.startswith("./") else name
    if n in DROP or n.startswith(DROP_PREFIX):
        dropped += 1
    else:
        out.append(src[i:end]); kept += 1
    i = end
nb = b"TRAILER!!!\0"
h = b"070701" + b"".join(b"%08X" % v for v in (0, 0, 0, 0, 1, 0, 0, 0, 0, 0, 0, len(nb), 0)) + nb
blob = b"".join(out) + h + b"\0" * ((-(len(h))) % 4)
blob += b"\0" * ((-len(blob)) % 512)
dst = os.path.join(REPO, "images/base.cpio.gz")
with gzip.GzipFile(dst, "wb", compresslevel=9, mtime=0) as g:
    g.write(blob)
print(f"kept {kept}, dropped {dropped} entries -> images/base.cpio.gz ({os.path.getsize(dst)} bytes)")
