// Boots the guest once and checks the toolchain itself (not the examples):
//   node tests/smoke-test.mjs
import { bootGuest } from "./guest.mjs";

const g = await bootGuest("");
console.log(`boot ${g.bootSeconds.toFixed(1)}s`);
let failed = 0;
async function check(name, cmd, expect, timeoutMs = 240_000) {
  const t0 = Date.now();
  const r = await g.sh(cmd, timeoutMs);
  const ok = !r.timedOut && r.status === 0 && r.out.includes(expect);
  if (!ok) failed++;
  console.log(`${ok ? "PASS" : "FAIL"}  ${name}  (${((Date.now() - t0) / 1000).toFixed(1)}s)${ok ? "" : "\n" + r.out.slice(-600)}`);
}
await check("user and home", "whoami; pwd", "student");
await check("rustc", "rustc -V", "rustc 1.");
await check("cargo", "cargo -V", "cargo 1.");
await check("rustc hello.rs", "rustc hello.rs && echo Mina | ./hello", "Hello, Mina!");
await check("grades.rs writes a file", "rustc grades.rs && ./grades && cat grades.csv", "Mina,91.67,A");
await check("cargo new + run", "cargo new -q --vcs none /tmp/app && cd /tmp/app && cargo run -q; cd", "Hello, world!");
await check("cargo test", "cd /tmp/app && printf '#[test]\\nfn t() { assert_eq!(1 + 1, 2); }\\n' >> src/main.rs && cargo test 2>&1; cd", "1 passed");
await check("panic shows file:line", "cd /tmp/app && printf 'fn main() { let v: Vec<i32> = Vec::new(); println!(\"{}\", v[0]); }\\n' > src/main.rs && cargo run -q 2>&1; cd; true", "src/main.rs:1:");
await check("gcc (the linker; C for the FFI lab)", "printf '#include <stdio.h>\\nint main(void){ puts(\"c ok\"); return 0; }\\n' > /tmp/c.c && gcc -o /tmp/c /tmp/c.c && /tmp/c", "c ok");
await check("upload directory", "touch /mnt/host/x && ls /mnt/host", "x");
await check("no network: cargo fails fast", "cd /tmp/app && (cargo add rand 2>&1 | tail -2; true); cd", "", 60_000);
await g.destroy();
console.log(failed ? `${failed} failed` : "all passed");
process.exit(failed ? 1 : 0);
