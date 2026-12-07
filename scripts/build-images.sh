#!/usr/bin/env bash
# Builds the guest images of the Rust Lab (no Docker needed):
#
#   images/9p/              the Rust toolchain, served lazily over 9p
#                           (fs.json + base/<sha256>.bin.zst, fetched on first use)
#   images/rootfs.cpio.gz   initramfs: BusyBox + nano (Alpine base) + links to the
#                           toolchain + rootfs/overlay + course/ (-> /home/student)
#   images/rust-version     "rustc 1.xx.x" for the pages
#
# The toolchain is Ubuntu's 32-bit (i386) rustc/cargo/gcc: v86 emulates a
# 32-bit x86 CPU, and Ubuntu is the distribution that still ships a current
# rustc for i386.  The packages are downloaded with apt into a private
# directory (nothing is installed on this computer) and unpacked with dpkg-deb.
#
#   scripts/build-images.sh              full build
#   SUITE=resolute scripts/build-images.sh    another Ubuntu release
#
# Needs (Debian/Ubuntu host): apt-get, dpkg-deb, binutils (strip), python3 with
# the "zstandard" module (pip install zstandard), gzip.
# After changing only course/ or rootfs/overlay/:  scripts/repack-initramfs.py
set -euo pipefail

REPO=$(cd "$(dirname "$0")/.." && pwd)
SUITE=${SUITE:-stonking}                       # Ubuntu 26.10: rustc 1.97
MIRROR=${MIRROR:-http://archive.ubuntu.com/ubuntu}
WORK=${WORK:-$REPO/.build}
PACKAGES=${PACKAGES:-"rustc cargo libstd-rust-dev gcc libc6-dev"}
TRIPLE=i386-linux-gnu

A=$WORK/apt-$SUITE
T=$WORK/toolchain-root          # the unpacked packages
N=$WORK/9p-tree                 # what the guest sees at /mnt/9p
mkdir -p "$A/etc" "$A/lists/partial" "$A/cache/archives/partial"
: > "$A/status"

# ---- 1. download the i386 packages (and their dependencies) privately
KEYRING=/usr/share/keyrings/ubuntu-archive-keyring.gpg
if [ -r "$KEYRING" ]; then OPT="arch=i386 signed-by=$KEYRING"; else OPT="arch=i386 trusted=yes"; echo "warning: $KEYRING not found, package signatures are not checked"; fi
{
	echo "deb [$OPT] $MIRROR $SUITE main universe"
	echo "deb [$OPT] $MIRROR $SUITE-updates main universe"
	echo "deb [$OPT] $MIRROR $SUITE-security main universe"
} > "$A/etc/sources.list"
cat > "$A/apt.conf" <<CONF
Dir::Etc::sourcelist "$A/etc/sources.list";
Dir::Etc::sourceparts "/dev/null";
Dir::State::lists "$A/lists";
Dir::Cache "$A/cache";
Dir::State::status "$A/status";
APT::Architecture "i386";
APT::Architectures { "i386"; };
APT::Install-Recommends "false";
Debug::NoLocking "true";
Acquire::Languages "none";
CONF
export APT_CONFIG=$A/apt.conf
apt-get update -q > "$WORK/apt-update.log" 2>&1 || { tail -5 "$WORK/apt-update.log"; exit 1; }
# shellcheck disable=SC2086
apt-get install --download-only -y -q $PACKAGES > "$WORK/apt-download.log" 2>&1 || { tail -5 "$WORK/apt-download.log"; exit 1; }
unset APT_CONFIG

# ---- 2. unpack
python3 - "$T" "$N" <<'PY'
import shutil, sys
for d in sys.argv[1:]:
    shutil.rmtree(d, ignore_errors=True)
PY
mkdir -p "$T" "$N/host" "$N/u"
# Only the packages this install needs (the cache may hold others).
export APT_CONFIG=$A/apt.conf
# shellcheck disable=SC2086
apt-get install -s -y $PACKAGES | sed -n 's/^Inst \([^ ]*\) .*/\1/p' | sort > "$WORK/wanted.txt"
unset APT_CONFIG
count=0
for deb in "$A/cache/archives"/*.deb; do
	if grep -qx "$(dpkg-deb -f "$deb" Package)" "$WORK/wanted.txt"; then dpkg-deb -x "$deb" "$T"; count=$((count + 1)); fi
done
echo "unpacked $count packages"

RUSTLIB=$(echo "$T"/usr/lib/rust-*)             # usr/lib/rust-1.97
RUSTDIR=$(basename "$RUSTLIB")
GCCV=$(basename "$(echo "$T"/usr/lib/gcc/i686-linux-gnu/*)")

# ---- 3. prune what the labs never use, and make linking cheaper
#  - documentation, man pages, locales
#  - LTO front ends, sanitizer and OpenMP runtimes of gcc (C is only used for
#    the small FFI example)
#  - debug sections of the std rlibs: they made every "hello" 8 MB and its
#    link in the emulator ~15 s; .rmeta files must stay (rustc needs them)
python3 - "$T" "$GCCV" <<'PY'
import glob, os, shutil, sys
T, gccv = sys.argv[1:]
drop = ["usr/share", "usr/lib/python3", "usr/lib/valgrind", "usr/lib/debug",
        f"usr/libexec/gcc/i686-linux-gnu/{gccv}/lto1",
        f"usr/lib/gcc/i686-linux-gnu/{gccv}/plugin",
        "usr/bin/lto-dump-" + gccv, "usr/bin/i686-linux-gnu-lto-dump-" + gccv]
for pat in ["libasan*", "liblsan*", "libtsan*", "libubsan*", "libhwasan*", "libgomp*", "libitm*", "libquadmath*"]:
    drop += [os.path.relpath(p, T) for p in glob.glob(f"{T}/usr/lib/gcc/i686-linux-gnu/{gccv}/{pat}")]
    drop += [os.path.relpath(p, T) for p in glob.glob(f"{T}/usr/lib/i386-linux-gnu/{pat}")]
for rel in drop:
    p = os.path.join(T, rel)
    if os.path.islink(p) or os.path.isfile(p): os.remove(p)
    elif os.path.isdir(p): shutil.rmtree(p)
PY
find "$RUSTLIB/lib/rustlib" -name '*.rlib' -exec strip --strip-debug {} +

# The dynamic std (rustc -C prefer-dynamic) where the loader looks
for so in "$RUSTLIB"/lib/rustlib/i686-unknown-linux-gnu/lib/libstd-*.so; do
	ln -sfn "../$RUSTDIR/lib/rustlib/i686-unknown-linux-gnu/lib/$(basename "$so")" "$T/usr/lib/$TRIPLE/$(basename "$so")"
done
ln -sfn gcc "$T/usr/bin/cc"

# ---- 4. the 9p tree: /mnt/9p/u/usr = the toolchain, /mnt/9p/host = uploads
cp -a "$T/usr" "$N/u/usr"
rm -rf "$REPO/images/9p"
mkdir -p "$REPO/images/9p/base"
python3 "$REPO/scripts/v86/fs2json.py" --zstd --out "$REPO/images/9p/fs.json" "$N"
python3 "$REPO/scripts/v86/copy-to-sha256.py" --zstd "$N" "$REPO/images/9p/base" > /dev/null 2>&1

# ---- 5. links from the initramfs (musl/BusyBox world) into the toolchain
#  glibc programs find their loader at /lib/ld-linux.so.2 and their libraries
#  in /usr/lib/i386-linux-gnu; rustc finds its sysroot next to its real path.
#  The links are written as a list (rootfs/toolchain-links.tsv), not created in
#  the repository: GitHub Pages refuses sites with links pointing outside them.
U=/mnt/9p/u/usr
{
	echo "# Symbolic links the initramfs needs to reach the toolchain on 9p: <path in the guest><TAB><target>."
	echo "# Written by scripts/build-images.sh, read by scripts/repack-initramfs.py.  Kept as a list, not as"
	echo "# real symlinks: GitHub Pages refuses to build a site that contains links pointing outside it."
	{
		printf '%s\t%s\n' "lib/ld-linux.so.2"  "$U/lib/$TRIPLE/ld-linux.so.2"
		printf '%s\t%s\n' "lib/$TRIPLE"        "$U/lib/$TRIPLE"
		printf '%s\t%s\n' "usr/lib/$TRIPLE"    "$U/lib/$TRIPLE"
		printf '%s\t%s\n' "usr/lib/$RUSTDIR"   "$U/lib/$RUSTDIR"
		printf '%s\t%s\n' "usr/lib/gcc"        "$U/lib/gcc"
		printf '%s\t%s\n' "usr/libexec/gcc"    "$U/libexec/gcc"
		printf '%s\t%s\n' "usr/include"        "$U/include"
		for f in "$T"/usr/bin/*; do
			b=$(basename "$f")
			printf '%s\t%s\n' "usr/bin/$b" "$U/bin/$b"
		done
	} | LC_ALL=C sort
} > "$REPO/rootfs/toolchain-links.tsv"
VERSION=$(dpkg-deb -f "$(ls "$A/cache/archives"/rustc-1*_i386.deb | tail -1)" Version | sed 's/+.*//')
echo "$VERSION" > "$REPO/images/rust-version"

# ---- 6. initramfs = images/base.cpio.gz + toolchain links + overlay + course
python3 "$REPO/scripts/repack-initramfs.py"
echo "toolchain: $(du -sh "$N/u" | cut -f1) unpacked, $(du -sh "$REPO/images/9p" | cut -f1) as zstd blobs ($(ls "$REPO/images/9p/base" | wc -l) files); rustc $VERSION"
