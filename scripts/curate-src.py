#!/usr/bin/env python3
"""src/ 에 분석 대상 원본 소스를 놓는다 (바이트 그대로 복사: 줄 번호가 원본과 같아야 한다).

    python3 -I scripts/curate-src.py <rust-src-1.97.1 구성 요소를 푼 곳> [--check]

인자는 rust-src-1.97.1/ 디렉터리나 그 안의 library/ 디렉터리
(rust-src/lib/rustlib/src/rust/library) 중 어느 쪽이든 된다.  rust-src는
https://static.rust-lang.org/dist/rust-src-1.97.1.tar.xz 를 받아 풀면 있다.
rustup 설치(~/.rustup, ~/.cargo)는 건드리지 않는다.

복사 규칙 (목록은 src.manifest.json 하나뿐이다):
  src/std/core/src/… 등   src.manifest.json 의 "std/…" 경로 -> library/ 아래의 같은 상대 경로
  src/std/LICENSE-…       구성 요소 뿌리의 라이선스 파일 (MIT / Apache-2.0 / COPYRIGHT)
  src/minikv/w06/…        course/w06/…          6주차 minikv (브라우저 실습 코드)
  src/minikv/w07/…        course/w07/…          7주차 minikv (마일스톤 1)
  src/minikv/reference/…  pc/minikv/…           완성 참고본 (9~15주차)

--check: 복사하지 않고 src/ 의 파일이 원본과 바이트 단위로 같은지, 목록에 없는
파일이 src/ 에 남아 있지는 않은지 확인한다 (다르면 종료 코드 1).
"""
import hashlib
import json
import os
import shutil
import sys

SITE = os.path.dirname(os.path.dirname(os.path.abspath(__file__)))
SRC = os.path.join(SITE, "src")
VERSION = "1.97.1"
COMMIT = "8bab26f4f68e0e26f0bb7960be334d5b520ea452"
LIB_REL = os.path.join("rust-src", "lib", "rustlib", "src", "rust", "library")

LICENSES = ["COPYRIGHT", "LICENSE-APACHE", "LICENSE-MIT"]

COURSE = {
    "minikv/w06/": os.path.join(SITE, "course", "w06"),
    "minikv/w07/": os.path.join(SITE, "course", "w07"),
    "minikv/reference/": os.path.join(SITE, "pc", "minikv"),
}


def sha256(path):
    with open(path, "rb") as f:
        return hashlib.sha256(f.read()).hexdigest()


def locate(given):
    """인자에서 (구성 요소 뿌리, library 디렉터리)를 찾는다."""
    given = os.path.abspath(given)
    if os.path.basename(given) == "library" and os.path.isfile(os.path.join(given, "core", "Cargo.toml")):
        library = given
    elif os.path.isdir(os.path.join(given, LIB_REL)):
        library = os.path.join(given, LIB_REL)
    elif os.path.isdir(os.path.join(given, "rust-src", "lib", "rustlib", "src", "rust", "library")):
        library = os.path.join(given, "rust-src", "lib", "rustlib", "src", "rust", "library")
    else:
        sys.exit(f"not a rust-src component or library directory: {given}")
    # 구성 요소 뿌리: version 파일이 있는 곳까지 올라간다 (…/rust-src-1.97.1).
    component = library
    while True:
        component = os.path.dirname(component)
        if os.path.isfile(os.path.join(component, "version")):
            return component, library
        if os.path.dirname(component) == component:
            sys.exit("no 'version' file above the library directory: is this an unpacked rust-src component?")


def main():
    argv = sys.argv[1:]
    check = "--check" in argv
    args = [a for a in argv if not a.startswith("--")]
    if len(args) != 1:
        sys.exit(__doc__)
    component, library = locate(args[0])
    print(f"rust-src component: {component}")

    # 풀어 놓은 것이 정말 1.97.1 인지: 구성 요소 뿌리의 version, git-commit-hash
    try:
        with open(os.path.join(component, "version"), encoding="utf-8") as f:
            version = f.read().strip()
        with open(os.path.join(component, "git-commit-hash"), encoding="utf-8") as f:
            commit = f.read().strip()
    except OSError as e:
        sys.exit(f"cannot read version / git-commit-hash: {e}")
    print(f"version = {version!r}, commit = {commit}")
    if not version.startswith(VERSION + " ") or commit != COMMIT:
        sys.exit(f"expected rust-src {VERSION} ({COMMIT[:9]}): refusing to copy")

    with open(os.path.join(SITE, "src.manifest.json"), encoding="utf-8") as f:
        manifest = json.load(f)

    wanted = set()
    copies = []
    n_std = n_course = 0
    for area in manifest["areas"]:
        for rel in area["files"]:
            wanted.add(rel)
            course = next((p for p in COURSE if rel.startswith(p)), None)
            if course:
                src = os.path.join(COURSE[course], rel[len(course):])
                n_course += 1
            elif rel.startswith("std/"):
                src = os.path.join(library, rel[len("std/"):])
                n_std += 1
            else:
                sys.exit(f"{rel}: neither under std/ nor a course area")
            if not os.path.isfile(src):
                sys.exit(f"missing: {src}")
            copies.append((src, os.path.join(SRC, rel)))

    for name in LICENSES:
        src = os.path.join(component, name)
        if not os.path.isfile(src):
            sys.exit(f"missing: {src}")
        wanted.add(os.path.join("std", name))
        copies.append((src, os.path.join(SRC, "std", name)))

    # 목록에 없는 파일은 src/ 에 두지 않는다 (예전 목록의 남김).
    stale = []
    for d, _, files in os.walk(SRC):
        for fn in files:
            p = os.path.relpath(os.path.join(d, fn), SRC)
            if p not in wanted:
                stale.append(p)
    if stale:
        print(f"not in manifest ({len(stale)}): " + ", ".join(sorted(stale)[:8]) + (" …" if len(stale) > 8 else ""))
        if not check:
            for p in stale:
                os.remove(os.path.join(SRC, p))
            print("  removed")

    same = changed = 0
    for src, dst in copies:
        if os.path.isfile(dst) and sha256(src) == sha256(dst):
            same += 1
            continue
        changed += 1
        if not check:
            os.makedirs(os.path.dirname(dst), exist_ok=True)
            shutil.copyfile(src, dst)
    present = [os.path.join(SRC, w) for w in wanted if os.path.isfile(os.path.join(SRC, w))]
    total = sum(os.path.getsize(p) for p in present)
    lines = sum(1 for p in present if p.endswith((".rs", ".c")) for _ in open(p, "rb"))
    print(f"{n_std} std files + {n_course} course files + {len(LICENSES)} license files: "
          f"{same} identical, {changed} {'would differ' if check else 'copied'}; "
          f"src/ has {len(present)} files, {lines:,} source lines, {total:,} bytes")
    if check and (changed or stale):
        sys.exit(1)


if __name__ == "__main__":
    main()
