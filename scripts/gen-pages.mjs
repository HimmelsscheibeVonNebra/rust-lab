// Generates the static site from examples-meta/, class-notes/ and the course
// sources in course/.  Every page carries both languages; js/lang.js shows one
// (English by default, the reader's choice is remembered).
//
//   index.html                           hub: every chapter + the playground
//   playground.html                      free practice (hello.rs, grades.rs)
//   setup.html                           installing Docker and running the labs on a PC
//   <chapter>/index.html                 one chapter (chapters.json): one machine
//                                        for all its examples (#ex=<name> picks
//                                        one), steps, source, lecture notes
//
//   node scripts/gen-pages.mjs
//
// Table of contents: chapters.json
//   [{ "id": "w03", "week": 3, "nav": {en, ko}, "title": {en, ko}, "classes": ["..."] }]
//   A chapter is made of one or more classes (parts), in order.  Every class
//   file must belong to a chapter.
//
// Korean (the source of truth for commands and tests):
//   examples-meta/<class>.json
//   {
//     "class": "loops", "title": "...", "summary": "...",
//     "examples": [{
//       "name": "s1_banner",                       page name (also the file slug)
//       "source": "w02/src/bin/s1_banner.rs",    under course/ (or
//                                                 rootfs/overlay/home/student/)
//       "dir": "w02",                             start directory (default:
//                                                 the source's directory)
//       "also": ["w02/Cargo.toml"],               more files to show
//       "summary": "...",
//       "steps": [{ "cmd": "cargo run --bin s1_banner", "note": "...",
//                    "manual": true }],   (a step that waits for typing: not run by the test)
//       "manual": false,       true: needs typing; the test does not run it
//       "expect": "minikv",      text the steps' output must contain (test)
//       "slow": false,         true: a long build; the page says so
//       "notes": "..."         callout under the steps (optional)
//     }]
//   }
//   class-notes/<class>.html     lecture notes (HTML fragment, checked below)
//
// English (text only; commands come from the Korean file):
//   examples-meta/en/<class>.json
//   {
//     "title": "...", "summary": "...",
//     "examples": {
//       "even_sum": { "summary": "...", "notes": "...",
//                     "steps": ["note of step 1", "note of step 2", ...] }
//     }
//   }
//   "steps" has one entry per Korean step (null where the step has no note).
//   class-notes/en/<class>.html  the same notes in English
//
// A class without its English files still builds (its Korean text is shown
// in both languages) and is listed as untranslated at the end.

import fs from "node:fs";
import path from "node:path";
import { fileURLToPath } from "node:url";

const ROOT = path.join(path.dirname(fileURLToPath(import.meta.url)), "..");
const read = (rel) => fs.readFileSync(path.join(ROOT, rel), "utf8");
const exists = (rel) => fs.existsSync(path.join(ROOT, rel));
const SITE = "Rust Lab";

function write(rel, content) {
  const file = path.join(ROOT, rel);
  fs.mkdirSync(path.dirname(file), { recursive: true });
  fs.writeFileSync(file, content);
}

const esc = (s) =>
  String(s).replace(/&/g, "&amp;").replace(/</g, "&lt;").replace(/>/g, "&gt;").replace(/"/g, "&quot;");

// ---------------------------------------------------------------- languages

// Both languages of one piece of text, as HTML.  t = { en, ko } (HTML, already
// escaped).  Identical texts are written once.
function both(t, tag = "span") {
  if (t.en === t.ko) return t.ko;
  return `<${tag} lang="en">${t.en}</${tag}><${tag} lang="ko">${t.ko}</${tag}>`;
}
// Same, from plain text.
const bothText = (en, ko, tag) => both({ en: esc(en ?? ko), ko: esc(ko) }, tag);

// Example files: course/<path>, or the lab's own files in the student's home
// (rootfs/overlay/home/student/<path>, e.g. web/flask_hello/app.py).
const homeFile = (rel) =>
  exists(path.join("course", rel)) ? path.join("course", rel) : path.join("rootfs/overlay/home/student", rel);

const slugOf = (ex) => ex.name.replace(/[^A-Za-z0-9_.-]+/g, "-");
const dirOf = (ex) => ex.dir || path.posix.dirname(ex.source);

// ---------------------------------------------------------------- templates

// The bar at the top of every page: home, the table of contents (a menu of
// every chapter, one click away from anywhere), the playground and the
// language switch.  current: a chapter id, "playground" or "home".
function topbar(root, current) {
  const here = chapters.find((c) => c.id === current);
  return `  <div class="topbar">
    <div class="topbar-inner">
      <a class="brand" href="${root}index.html"><span class="logo" aria-hidden="true">&gt;_</span><span>${SITE}</span></a>
      <details class="toc">
        <summary>${here
          ? `<span class="toc-num">${here.num}</span>${bothText(here.title.en, here.title.ko)}`
          : bothText("Chapters", "목차")}<span class="toc-caret" aria-hidden="true">▾</span></summary>
        <ol class="toc-menu">
${chapters
  .map((c) => `          <li><a href="${root}${c.id}/index.html"${c.id === current ? ' aria-current="page"' : ""}><span class="toc-num">${c.num}</span>${bothText(c.title.en, c.title.ko)}</a></li>`)
  .join("\n")}
          <li class="toc-extra"><a href="${root}playground.html"${current === "playground" ? ' aria-current="page"' : ""}><span class="toc-num">&gt;_</span>${bothText("Playground", "자유 실습")}</a></li>
          <li class="toc-extra"><a href="${root}setup.html"${current === "setup" ? ' aria-current="page"' : ""}><span class="toc-num">PC</span>${bothText("Setup: Docker on your PC", "설치: 내 PC에서 Docker로")}</a></li>
        </ol>
      </details>
      <nav class="chapnav" aria-label="Chapters / 장">
${chapters
  .map((c) => `        <a href="${root}${c.id}/index.html"${c.id === current ? ' aria-current="page"' : ""} title="${esc(c.title.en)} / ${esc(c.title.ko)}">${bothText(c.nav.en, c.nav.ko)}</a>`)
  .join("\n")}
        <a href="${root}setup.html"${current === "setup" ? ' aria-current="page"' : ""} title="Setup: Docker on your PC / 설치: 내 PC에서 Docker로">${bothText("Setup", "설치")}</a>
      </nav>
      <div class="lang-switch" role="group" aria-label="Language / 언어">
        <button type="button" data-set-lang="en" aria-pressed="true">EN</button><button type="button" data-set-lang="ko" aria-pressed="false">한국어</button>
      </div>
    </div>
  </div>`;
}

// title: { en, ko } plain text.
function layout({ title, root, labDir, current, body, withLab }) {
  const full = (s) => (s === SITE ? SITE : `${s} · ${SITE}`);
  return `<!DOCTYPE html>
<html lang="en" data-lang="en" data-title-en="${esc(full(title.en))}" data-title-ko="${esc(full(title.ko))}">
<head>
  <meta charset="UTF-8">
  <meta name="viewport" content="width=device-width, initial-scale=1">
  <title>${esc(full(title.en))}</title>
  <link rel="icon" href="data:image/svg+xml,%3Csvg xmlns='http://www.w3.org/2000/svg' viewBox='0 0 32 32'%3E%3Crect width='32' height='32' rx='7' fill='%23b7410e'/%3E%3Ctext x='5' y='22' font-family='monospace' font-size='16' font-weight='700' fill='%23ffffff'%3E%3E_%3C/text%3E%3C/svg%3E">
  <script src="${root}js/lang.js"></script>
  <link rel="stylesheet" href="${root}css/style.css">
${withLab ? `  <link rel="stylesheet" href="${root}vendor/xterm/xterm.css">
  <script src="${root}vendor/xterm/xterm.js"></script>
  <script src="${root}build/libv86.js"></script>
` : ""}</head>
<body data-root="${root}"${labDir ? ` data-lab-dir="${esc(labDir)}"` : ""}>
${topbar(root, current)}
  <div class="page">
${body}
  </div>
${withLab ? `  <script src="${root}js/lab.js"></script>\n` : ""}</body>
</html>
`;
}

const machine = (hint) => `    <section class="machine">
      <div class="toolbar">
        <button id="reset" type="button">${bothText("Reboot", "재부팅")}</button>
        <label class="upload">${bothText("Upload files", "파일 올리기")}<input id="upload" type="file" multiple hidden></label>
        <form id="download-form" class="download">
          <input id="download-name" type="text" placeholder="/mnt/host/file name" aria-label="File to download (in /mnt/host)" spellcheck="false" autocomplete="off">
          <button type="submit">${bothText("Download", "받기")}</button>
        </form>
        <span id="status" role="status">${bothText("Loading…", "준비 중…")}</span>
      </div>
      <div class="term-window">
        <div class="term-bar" aria-hidden="true"><span class="dots"><i></i><i></i><i></i></span><span>student@rust-lab</span></div>
        <div class="terminal-wrap"><div id="terminal"></div></div>
      </div>
      <p class="hint">${both(hint)}</p>
    </section>`;

const COMMON_HINT = {
  en:
    "Editors: <code>nano</code> (save <kbd>Ctrl</kbd>+<kbd>O</kbd>, quit <kbd>Ctrl</kbd>+<kbd>X</kbd>) and <code>vi</code>. " +
    "Uploaded files appear in <code>/mnt/host</code>. To save a file (your source, a result) to your computer, run <code>cp file /mnt/host/</code>, type its name in the box above and press <b>Download</b>. " +
    "The compiler is downloaded the first time it runs (about 80 MB, cached by the browser), and a build takes 5–20 seconds in the emulator. " +
    "Reloading or rebooting returns the machine to its original state.",
  ko:
    "편집기는 <code>nano</code>(저장 <kbd>Ctrl</kbd>+<kbd>O</kbd>, 종료 <kbd>Ctrl</kbd>+<kbd>X</kbd>)와 <code>vi</code>입니다. " +
    "올린 파일은 <code>/mnt/host</code>에 나타나고, 고친 소스나 결과 파일은 <code>cp 파일 /mnt/host/</code> 후 이름을 입력하고 <b>받기</b>를 누르면 내 컴퓨터에 저장됩니다. " +
    "컴파일러는 처음 실행할 때 내려받고(약 80MB, 브라우저가 캐시), 에뮬레이터 안이라 빌드 한 번에 5~20초가 걸립니다. " +
    "새로고침하거나 재부팅하면 처음 상태로 돌아갑니다.",
};

// steps: [{ cmd, note: { en, ko } | undefined }]
function stepsHtml(steps) {
  return `<ol class="steps">
${steps
  .map(
    (s) => `        <li>
          <div class="cmd"><button type="button" data-cmd="${esc(s.cmd)}" title="Run in the terminal / 터미널에서 실행" aria-label="Run: ${esc(s.cmd)}">▶</button><code>${esc(s.cmd)}</code></div>
${s.note ? `          <p>${bothText(s.note.en, s.note.ko)}</p>\n` : ""}        </li>`
  )
  .join("\n")}
      </ol>`;
}

// path: the file in the guest (/home/student/...).  js/lab.js redraws the
// listing when the file is edited there (lab-srcwatch in the guest).
function sourceHtml(name, text, open, path) {
  const lines = text.replace(/\n$/, "").split("\n");
  return `    <details class="source"${open ? " open" : ""}${path ? ` data-path="${esc(path)}"` : ""}>
      <summary>${esc(name)} <span class="muted src-lines" data-lines="${lines.length}">${bothText(`${lines.length} lines`, `${lines.length}줄`)}</span><span class="src-edited" hidden>${bothText("edited in the terminal", "터미널에서 수정됨")}</span></summary>
      <pre class="code"><code>${lines.map((l) => `<span class="ln">${esc(l) || " "}</span>`).join("\n")}</code></pre>
    </details>`;
}

// Files shown under an example: its source, then "also" (path relative to the
// start directory when it is below it, otherwise relative to /home/student).
function shownName(rel, dir) {
  const r = path.posix.relative(dir, rel);
  return r.startsWith("..") ? rel : r;
}

const callout = (t) => `      <p class="callout">${both(t)}</p>\n`;

// ---------------------------------------------------------------- lecture notes

// class-notes/[en/]<class>.html is an HTML fragment (the class's slides
// written out as prose) inlined into the class index page.  Because it is
// inlined as-is, check it: allowed tags only, properly nested, links resolve.
const NOTE_TAGS = new Set(
  "h2 h3 p ul ol li pre code table thead tbody tr th td strong em a blockquote br kbd".split(" ")
);

function loadNotes(rel, cls) {
  if (!exists(rel)) return "";
  const html = read(rel).trim();
  const slugs = new Set(cls.examples.map(slugOf));
  const problems = [];
  const stack = [];

  for (const m of html.matchAll(/<(\/?)([a-zA-Z][a-zA-Z0-9]*)([^>]*)>/g)) {
    const [, close, rawTag, attrs] = m;
    const tag = rawTag.toLowerCase();
    if (!NOTE_TAGS.has(tag)) {
      problems.push(`tag <${tag}> not allowed`);
      continue;
    }
    if (tag === "br") continue;
    if (close) {
      const open = stack.pop();
      if (open !== tag) problems.push(`</${tag}> closes <${open ?? "nothing"}>`);
      continue;
    }
    stack.push(tag);
    const attrText = attrs.trim();
    if (tag === "a") {
      const href = attrText.match(/^href="([^"]*)"$/);
      if (!href) problems.push(`<a> must have only href: ${attrText}`);
      else if (!/^https?:\/\//.test(href[1]) && !slugs.has(href[1].replace(/\.html$/, "")))
        problems.push(`link to unknown example page: ${href[1]}`);
    } else if (attrText) {
      problems.push(`<${tag}> has attributes: ${attrText}`);
    }
  }
  if (stack.length) problems.push(`unclosed: ${stack.join(", ")}`);
  // A bare "<" or "&" would swallow or garble the text after it.
  const text = html.replace(/<\/?[a-zA-Z][^>]*>/g, "");
  if (/</.test(text)) problems.push('unescaped "<" in text');
  if (/&(?!(amp|lt|gt|quot|#\d+|#x[0-9a-fA-F]+);)/.test(text)) problems.push('unescaped "&" in text');

  if (problems.length) {
    throw new Error(`${rel}:\n  ${[...new Set(problems)].slice(0, 12).join("\n  ")}`);
  }
  return html;
}

// ---------------------------------------------------------------- classes

const untranslated = [];

// Attaches the English overlay as cls.en and ex.en, checking it lines up.
function loadEnglish(cls) {
  const rel = `examples-meta/en/${cls.class}.json`;
  const en = exists(rel) ? JSON.parse(read(rel)) : null;
  const missing = [];
  if (!en) missing.push("meta");
  cls.en = en || {};
  const enExamples = cls.en.examples || {};
  for (const name of Object.keys(enExamples)) {
    if (!cls.examples.some((ex) => ex.name === name)) throw new Error(`${rel}: unknown example "${name}"`);
  }
  for (const ex of cls.examples) {
    ex.en = enExamples[ex.name] || {};
    if (en && !enExamples[ex.name]) missing.push(`example ${ex.name}`);
    const notes = ex.en.steps || [];
    if (en && enExamples[ex.name] && notes.length !== ex.steps.length) {
      throw new Error(`${rel}: ${ex.name} has ${notes.length} step notes, the Korean file has ${ex.steps.length} steps`);
    }
  }
  if (!exists(`class-notes/en/${cls.class}.html`) && exists(`class-notes/${cls.class}.html`)) missing.push("notes");
  if (missing.length) untranslated.push(`${cls.class} (${missing.join(", ")})`);
}

// Chapters (chapters.json) and their classes (examples-meta/<class>.json)
const allClasses = new Map(
  fs
    .readdirSync(path.join(ROOT, "examples-meta"))
    .filter((f) => f.endsWith(".json"))
    .map((f) => JSON.parse(read(path.join("examples-meta", f))))
    .map((c) => [c.class, c])
);
const chapterDefs = JSON.parse(read("chapters.json"));
const listed = new Set(chapterDefs.flatMap((c) => c.classes));
for (const id of allClasses.keys()) {
  if (!listed.has(id)) throw new Error(`examples-meta/${id}.json belongs to no chapter in chapters.json`);
}
// A chapter whose classes are not written yet is left out.
const chapters = chapterDefs
  .map((c) => ({ ...c, classes: c.classes.map((id) => allClasses.get(id)).filter((cls) => cls && cls.examples.length > 0) }))
  .filter((c) => c.classes.length > 0);
// "week" in chapters.json numbers the chapter (week 8 is the midterm: no page).
chapters.forEach((c, i) => { c.num = String(c.week ?? i + 1).padStart(2, "0"); });
const classes = chapters.flatMap((c) => c.classes);
classes.forEach(loadEnglish);

const txt = (enText, koText) => ({ en: enText ?? koText, ko: koText });

let pageCount = 0;
let notesCount = 0;

// Example ids within a chapter page (#ex=<id>): the slug, or class-slug when
// two sessions use the same name.
function exampleIds(chapter) {
  const all = chapter.classes.flatMap((cls) => cls.examples.map((ex) => ({ cls, ex, slug: slugOf(ex) })));
  const count = {};
  all.forEach((e) => { count[e.slug] = (count[e.slug] || 0) + 1; });
  all.forEach((e) => { e.id = count[e.slug] > 1 ? `${e.cls.class}-${e.slug}` : e.slug; });
  return all;
}

function examplePanel({ cls, ex, id }, first) {
  const dir = dirOf(ex);
  const files = [ex.source, ...(ex.also || [])];
  for (const f of files) {
    if (!exists(homeFile(f))) throw new Error(`${cls.class}/${ex.name}: no course/${f}`);
  }
  if (!exists(homeFile(dir))) throw new Error(`${cls.class}/${ex.name}: no course/${dir}`);
  const steps = ex.steps.map((s, k) => ({
    cmd: s.cmd,
    note: s.note ? txt((ex.en.steps || [])[k], s.note) : undefined,
  }));
  const exSummary = txt(ex.en.summary, ex.summary);
  const panel = `      <section class="ex-panel" data-ex="${esc(id)}" data-dir="${esc(dir)}"${first ? "" : " hidden"}>
        <h2>${esc(ex.name)} <span class="muted">~/${esc(dir)}</span></h2>
        <p>${bothText(exSummary.en, exSummary.ko)}</p>
        <h3>${bothText("Steps", "실행 순서")}</h3>
        ${stepsHtml(steps)}
${ex.manual ? callout({
  en: "Some steps need your own typing. Click the terminal and type (stop: <kbd>Ctrl</kbd>+<kbd>C</kbd>).",
  ko: "직접 입력해야 하는 단계가 있습니다. 터미널을 클릭한 뒤 입력하세요 (중단: <kbd>Ctrl</kbd>+<kbd>C</kbd>).",
}) : ""}${ex.slow ? callout({
  en: "This step builds a whole package (or its tests) and takes 20–60 seconds in the emulator. Wait until the prompt comes back.",
  ko: "패키지 전체(또는 테스트)를 빌드하는 단계라 에뮬레이터 안에서 20~60초가 걸립니다. 프롬프트가 다시 나올 때까지 기다리세요.",
}) : ""}${ex.notes ? `      <p class="callout">${bothText(ex.en.notes, ex.notes)}</p>\n` : ""}      </section>`;
  const sources = `    <div class="ex-sources" data-ex="${esc(id)}"${first ? "" : " hidden"}>
${files.map((f, k) => sourceHtml(shownName(f, dir), read(homeFile(f)), k === 0, `/home/student/${f}`)).join("\n")}
    </div>`;
  return { panel, sources };
}

for (const chapter of chapters) {
  const entries = exampleIds(chapter);
  const single = chapter.classes.length === 1;
  const titleOf = (cls) => txt(cls.en.title, cls.title);
  const built = entries.map((e, i) => ({ ...e, ...examplePanel(e, i === 0) }));
  // Links between examples in the notes (<a href="name.html">) pick the example.
  const linkExamples = (html, cls) =>
    html.replace(/href="([A-Za-z0-9_.-]+)\.html"/g, (m, slug) => {
      const e = entries.find((x) => x.slug === slug && x.cls === cls) || entries.find((x) => x.slug === slug);
      return e ? `href="#ex=${e.id}"` : m;
    });

  const picker = chapter.classes
    .map((cls) => {
      const t = titleOf(cls);
      return `      <div class="ex-group">
${single ? "" : `        <h3>${bothText(t.en, t.ko)}</h3>\n`}        <div class="ex-buttons">
${entries
  .filter((e) => e.cls === cls)
  .map((e) => `          <button type="button" data-pick="${esc(e.id)}" aria-pressed="${e === entries[0]}">${esc(e.ex.name)}</button>`)
  .join("\n")}
        </div>
      </div>`;
    })
    .join("\n");

  const notes = chapter.classes
    .map((cls) => {
      const ko = loadNotes(`class-notes/${cls.class}.html`, cls);
      const en = loadNotes(`class-notes/en/${cls.class}.html`, cls) || ko;
      if (!ko) return "";
      notesCount++;
      const t = titleOf(cls);
      return `    <article class="notes" id="notes-${esc(cls.class)}">
      <h2 class="notes-title">${bothText(t.en, t.ko)}</h2>
${both({ en: `\n${linkExamples(en, cls)}\n`, ko: `\n${linkExamples(ko, cls)}\n` }, "div")}
    </article>`;
    })
    .filter(Boolean)
    .join("\n");

  const at = chapters.indexOf(chapter);
  const prev = chapters[at - 1];
  const next = chapters[at + 1];
  const pagerLink = (c, dir) =>
    c
      ? `<a class="${dir}" href="../${c.id}/index.html" title="${esc(c.title.en)} / ${esc(c.title.ko)}">${dir === "prev" ? "← " : ""}${c.num} ${bothText(c.nav.en, c.nav.ko)}${dir === "next" ? " →" : ""}</a>`
      : "<span></span>";
  const counts = {
    en: `${single ? "" : `${chapter.classes.length} parts · `}${entries.length} example${entries.length === 1 ? "" : "s"}`,
    ko: `${single ? "" : `${chapter.classes.length}부분 · `}예제 ${entries.length}개`,
  };
  const intro = single
    ? `<p class="lead">${bothText(txt(chapter.classes[0].en.summary, chapter.classes[0].summary).en, chapter.classes[0].summary)}${
        exists(`class-notes/${chapter.classes[0].class}.html`) ? ` <a href="#notes-${esc(chapter.classes[0].class)}">${bothText("Lecture notes ↓", "강의 내용 ↓")}</a>` : ""
      }</p>`
    : `<ul class="sessions">
${chapter.classes
  .map((cls) => {
    const t = titleOf(cls);
    const sm = txt(cls.en.summary, cls.summary);
    return `      <li><a href="#notes-${esc(cls.class)}"><strong>${bothText(t.en, t.ko)}</strong><span class="sess-sum">${bothText(sm.en, sm.ko)}</span><span class="sess-more">${bothText("Lecture notes ↓", "강의 내용 ↓")}</span></a></li>`;
  })
  .join("\n")}
    </ul>`;

  write(
    `${chapter.id}/index.html`,
    layout({
      title: chapter.title,
      root: "../",
      labDir: dirOf(entries[0].ex),
      withLab: true,
      current: chapter.id,
      body: `  <header class="page-head">
    <div class="page-head-top">
      <span class="eyebrow">${bothText(`Week ${chapter.num} · ${counts.en}`, `${chapter.num}주차 · ${counts.ko}`)}</span>
      <nav class="pager" aria-label="Previous and next chapter / 이전·다음 장">${pagerLink(prev, "prev")}${pagerLink(next, "next")}</nav>
    </div>
    <h1>${bothText(chapter.title.en, chapter.title.ko)}</h1>
    ${intro}
  </header>
  <main>
${machine({
  en: `One machine for the whole page: choosing another example runs <code>cd</code> to its directory in the same terminal, and the files you changed stay as they are (Reboot to start over). All example code is under <code>/home/student</code> (<code>ls ~</code>). ${COMMON_HINT.en}`,
  ko: `이 페이지의 예제는 모두 한 가상 머신에서 실행합니다. 다른 예제를 고르면 같은 터미널에서 그 디렉터리로 <code>cd</code>하며, 고친 파일은 그대로 남습니다 (처음 상태로 돌리려면 재부팅). 예제 코드는 모두 <code>/home/student</code>에 있습니다 (<code>ls ~</code>). ${COMMON_HINT.ko}`,
})}
    <aside class="guide">
      <nav class="ex-picker" aria-label="Examples / 예제">
        <h2>${bothText("Examples", "예제")}</h2>
${picker}
      </nav>
${built.map((b) => b.panel).join("\n")}
    </aside>
  </main>
  <section class="sources">
    <h2>${bothText("Source", "소스")}</h2>
${built.map((b) => b.sources).join("\n")}
  </section>
${notes}`,
    })
  );
  pageCount++;
}

// ---------------------------------------------------------------- playground

const playground = [
  {
    title: txt("01 · The tools", "01 · 도구 확인"),
    summary: txt("Check the compiler and Cargo, then compile and run one file.", "컴파일러와 Cargo를 확인하고, 파일 하나를 컴파일해 실행합니다."),
    steps: [
      { cmd: "rustc --version", note: txt("The compiler (the first run downloads it: wait a moment)", "컴파일러 (처음 실행할 때 내려받습니다. 잠시 기다리세요)") },
      { cmd: "cargo --version", note: txt("Cargo: the build tool and package manager", "Cargo: 빌드 도구이자 패키지 관리자") },
      { cmd: "rustc hello.rs", note: txt("Compiles hello.rs into the program ./hello", "hello.rs를 컴파일해 실행 파일 ./hello를 만듭니다") },
      { cmd: "./hello", note: txt("Type your name in the terminal and press Enter", "터미널에 이름을 입력하고 Enter") },
    ],
  },
  {
    title: txt("02 · A Cargo project", "02 · Cargo 프로젝트"),
    summary: txt("Create a project, build and run it. This is how every lab after week 1 works.", "프로젝트를 만들고 빌드·실행합니다. 2주차부터의 실습은 모두 이 방식입니다."),
    steps: [
      { cmd: "cargo new --vcs none my_app", note: txt("Creates my_app/Cargo.toml and my_app/src/main.rs", "my_app/Cargo.toml과 my_app/src/main.rs가 생깁니다") },
      { cmd: "cd my_app", note: undefined },
      { cmd: "cargo run", note: txt("Build, then run (10–20 s the first time)", "빌드한 뒤 실행 (처음에는 10~20초)") },
      { cmd: "nano src/main.rs", note: txt("Edit the code; save with Ctrl+O, quit with Ctrl+X", "코드를 고칩니다. 저장 Ctrl+O, 종료 Ctrl+X") },
      { cmd: "cargo check", note: txt("Only checks for errors: much faster than a build", "오류만 검사: 빌드보다 훨씬 빠릅니다") },
      { cmd: "cd ~", note: undefined },
    ],
  },
  {
    title: txt("03 · A longer example", "03 · 조금 긴 예제"),
    summary: txt("grades.rs uses a struct, a vector, iterators and file output. Its source is below.", "grades.rs는 구조체·벡터·반복자·파일 쓰기를 씁니다. 소스는 아래에 있습니다."),
    steps: [
      { cmd: "rustc grades.rs", note: undefined },
      { cmd: "./grades", note: txt("Prints the table and writes grades.csv", "표를 출력하고 grades.csv를 씁니다") },
      { cmd: "cat grades.csv", note: txt("The file the program wrote", "프로그램이 쓴 파일의 내용") },
    ],
  },
  {
    title: txt("04 · Exchanging files", "04 · 파일 주고받기"),
    summary: txt("Upload .rs files from your computer, compile them, and download what you wrote here.", "내 컴퓨터의 .rs 파일을 올려 컴파일하고, 여기서 고친 파일을 다시 받습니다."),
    steps: [
      { cmd: "ls -l /mnt/host", note: txt("Files you upload appear here", "파일 올리기로 올린 파일이 여기에 나타납니다") },
      { cmd: "cp /mnt/host/*.rs .", note: txt("Copy them home, then rustc file.rs", "홈 디렉터리로 복사한 뒤 rustc 파일.rs") },
      { cmd: "cp hello.rs /mnt/host/", note: txt("Copy the file to /mnt/host, type its name in the box above and press Download", "받을 파일을 /mnt/host에 복사한 뒤, 위의 입력란에 이름을 적고 받기") },
    ],
  },
];

write(
  "playground.html",
  layout({
    title: txt("Playground", "자유 실습"),
    root: "",
    withLab: true,
    current: "playground",
    body: `  <header class="page-head">
    <h1>${bothText("Playground", "자유 실습")}</h1>
    <p>${both({
      en: "Write a <code>.rs</code> file in an editor and compile it with <code>rustc</code>, or work in a Cargo project. You can also upload files from your computer.",
      ko: "편집기로 <code>.rs</code> 파일을 만들어 <code>rustc</code>로 컴파일하거나, Cargo 프로젝트에서 작업합니다. 내 컴퓨터의 파일을 올릴 수도 있습니다.",
    })}</p>
  </header>
  <main>
${machine({
  en: `Starts as user <code>student</code> in <code>/home/student</code>, where all the example code is (<code>ls</code>). ${COMMON_HINT.en}`,
  ko: `<code>student</code> 사용자로 <code>/home/student</code>에서 시작합니다. 예제 코드가 모두 여기에 있습니다 (<code>ls</code>). ${COMMON_HINT.ko}`,
})}
    <aside class="guide">
${playground
  .map(
    (g, i) => `      <details${i === 0 ? " open" : ""}>
        <summary>${bothText(g.title.en, g.title.ko)}</summary>
        <p>${bothText(g.summary.en, g.summary.ko)}</p>
        ${stepsHtml(g.steps)}
      </details>`
  )
  .join("\n")}
${callout({
  en: "Installed: rustc, cargo and the standard library (plus gcc as the linker). There is no network, so crates from crates.io (rand, clap, tokio …) cannot be added here — those labs are done on your own PC.",
  ko: "rustc·cargo·표준 라이브러리가 들어 있습니다 (링커로 gcc). 네트워크가 없어 crates.io의 크레이트(rand·clap·tokio 등)는 여기서 추가할 수 없습니다 — 그 실습은 자기 PC에서 합니다.",
})}    </aside>
  </main>
  <section class="sources">
    <h2>${bothText("Example source", "예제 소스")}</h2>
${["hello.rs", "grades.rs"].map((f, i) => sourceHtml(f, read(`rootfs/overlay/home/student/${f}`), i === 0, `/home/student/${f}`)).join("\n")}
  </section>`,
  })
);


// ---------------------------------------------------------------- setup

// Installing Docker and running the labs on a PC.  Plain prose, both languages.
const REPO_URL = "https://github.com/HimmelsscheibeVonNebra/rust-lab.git";
const pre = (text) => `<pre><code>${esc(text)}</code></pre>`;
const setupSections = [
  {
    h: txt("Which labs run where", "어떤 실습을 어디서 하나"),
    en: `<p>The browser lab needs nothing installed, but its machine is an emulator without a network: builds are slow and crates from crates.io cannot be downloaded. Everything else is done in a Docker container on your own PC.</p>
<table><thead><tr><th>Weeks</th><th>Browser lab</th><th>Docker on your PC</th></tr></thead><tbody>
<tr><td>1–7</td><td>All 28 examples</td><td>The same code in <code>course/</code>, many times faster. Week 1's guessing game with the real <code>rand</code> crate: <code>pc/w01-guess</code></td></tr>
<tr><td>9–10, 12–13, 15</td><td>Not yet</td><td><code>pc/minikv</code></td></tr>
<tr><td>11 (<code>clap</code>), 14 (<code>tokio</code>)</td><td>Not possible (external crates)</td><td><code>pc/minikv</code></td></tr>
</tbody></table>`,
    ko: `<p>브라우저 실습은 설치할 것이 없지만, 네트워크가 없는 에뮬레이터라 빌드가 느리고 crates.io의 크레이트를 받을 수 없습니다. 그 밖의 실습은 자기 PC의 Docker 컨테이너에서 합니다.</p>
<table><thead><tr><th>주차</th><th>브라우저 실습</th><th>내 PC의 Docker</th></tr></thead><tbody>
<tr><td>1~7</td><td>예제 28개 전부</td><td>같은 코드가 <code>course/</code>에 있고 수십 배 빠릅니다. 1주차 숫자 맞히기의 <code>rand</code> 크레이트 버전: <code>pc/w01-guess</code></td></tr>
<tr><td>9~10, 12~13, 15</td><td>아직 없음</td><td><code>pc/minikv</code></td></tr>
<tr><td>11 (<code>clap</code>), 14 (<code>tokio</code>)</td><td>불가능 (외부 크레이트)</td><td><code>pc/minikv</code></td></tr>
</tbody></table>`,
  },
  {
    h: txt("1. Install Docker", "1. Docker 설치"),
    en: `<ul>
<li><strong>Windows 10/11</strong>: install <a href="https://docs.docker.com/desktop/setup/install/windows-install/">Docker Desktop for Windows</a> with the WSL 2 backend (the installer offers it; if asked, run <code>wsl --install</code> in an administrator PowerShell and reboot first). Start Docker Desktop and wait until it says it is running.</li>
<li><strong>macOS</strong>: install <a href="https://docs.docker.com/desktop/setup/install/mac-install/">Docker Desktop for Mac</a> (choose Apple silicon or Intel) and start it.</li>
<li><strong>Linux</strong>: install <a href="https://docs.docker.com/engine/install/">Docker Engine</a> with the Compose plugin for your distribution, then let your user run it: <code>sudo usermod -aG docker $USER</code> and log in again.</li>
</ul>
<p>You also need <a href="https://git-scm.com/downloads">Git</a>. Check both in a terminal (PowerShell on Windows):</p>
${pre("docker --version\ndocker compose version\ngit --version")}`,
    ko: `<ul>
<li><strong>Windows 10/11</strong>: <a href="https://docs.docker.com/desktop/setup/install/windows-install/">Docker Desktop for Windows</a>를 WSL 2 백엔드로 설치합니다 (설치 프로그램이 안내합니다. WSL이 없다고 하면 관리자 PowerShell에서 <code>wsl --install</code>을 실행하고 재부팅한 뒤 다시 설치). Docker Desktop을 실행하고 "running" 상태가 될 때까지 기다립니다.</li>
<li><strong>macOS</strong>: <a href="https://docs.docker.com/desktop/setup/install/mac-install/">Docker Desktop for Mac</a>을 설치하고 (Apple silicon / Intel 중 자기 것) 실행합니다.</li>
<li><strong>Linux</strong>: 배포판에 맞는 <a href="https://docs.docker.com/engine/install/">Docker Engine</a>과 Compose 플러그인을 설치한 뒤, <code>sudo usermod -aG docker $USER</code>로 자기 계정이 쓸 수 있게 하고 다시 로그인합니다.</li>
</ul>
<p><a href="https://git-scm.com/downloads">Git</a>도 필요합니다. 터미널(Windows는 PowerShell)에서 확인합니다.</p>
${pre("docker --version\ndocker compose version\ngit --version")}`,
  },
  {
    h: txt("2. Get the lab and start the container", "2. 실습 자료를 받고 컨테이너 시작"),
    en: `${pre(`git clone ${REPO_URL}\ncd rust-lab\ndocker compose up -d --build`)}
<p>The first build downloads the official Rust image and the crates the labs use (1–2 GB, a few minutes). After that, starting takes seconds and the labs build without a network.</p>
<p><strong>Linux only</strong>: before <code>docker compose up</code>, run <code>export LAB_UID=$(id -u) LAB_GID=$(id -g)</code> so that files created in the container belong to you. (Add the line to <code>~/.bashrc</code> to keep it.)</p>`,
    ko: `${pre(`git clone ${REPO_URL}\ncd rust-lab\ndocker compose up -d --build`)}
<p>처음에는 공식 Rust 이미지와 실습에 쓰는 크레이트를 내려받습니다 (1~2GB, 몇 분). 그다음부터는 몇 초 만에 시작하고, 실습은 네트워크 없이도 빌드됩니다.</p>
<p><strong>Linux만</strong>: <code>docker compose up</code> 전에 <code>export LAB_UID=$(id -u) LAB_GID=$(id -g)</code>를 실행하면 컨테이너에서 만든 파일이 자기 소유가 됩니다. (<code>~/.bashrc</code>에 넣어 두면 편합니다.)</p>`,
  },
  {
    h: txt("3. Open a shell and check", "3. 셸을 열고 확인"),
    en: `${pre("docker compose exec lab bash")}
<p>You are now inside the container, in <code>/work</code>. Check the tools and run one lab of each kind:</p>
${pre("rustc --version && cargo --version\ncd /work/course/w03 && cargo run --bin s2_drop     # a week 1-7 example\ncd /work/pc/w01-guess && cargo run                # uses the rand crate\ncd /work/pc/minikv && cargo test                  # clap, serde, thiserror, tokio")}
<p><code>exit</code> leaves the shell; the container keeps running. Open a second shell with the same <code>docker compose exec lab bash</code> in another terminal (the server labs of weeks 13–14 need two).</p>`,
    ko: `${pre("docker compose exec lab bash")}
<p>이제 컨테이너 안의 <code>/work</code>입니다. 도구를 확인하고 종류별로 하나씩 실행해 봅니다.</p>
${pre("rustc --version && cargo --version\ncd /work/course/w03 && cargo run --bin s2_drop     # 1~7주차 예제\ncd /work/pc/w01-guess && cargo run                # rand 크레이트 사용\ncd /work/pc/minikv && cargo test                  # clap, serde, thiserror, tokio")}
<p><code>exit</code>로 셸에서 나와도 컨테이너는 계속 돕니다. 다른 터미널에서 같은 <code>docker compose exec lab bash</code>를 실행하면 두 번째 셸이 열립니다 (13~14주차 서버 실습에 셸이 두 개 필요합니다).</p>`,
  },
  {
    h: txt("4. Editing, stopping, updating", "4. 편집, 종료, 업데이트"),
    en: `<ul>
<li><strong>Editing</strong>: <code>course/</code> and <code>pc/</code> of the cloned folder are the same files as <code>/work/course</code> and <code>/work/pc</code> in the container. Edit them with any editor on your PC (VS Code with the rust-analyzer extension is a good choice) and build in the container shell. <code>nano</code> and <code>vi</code> are in the container too.</li>
<li><strong>Build output</strong> goes to a Docker volume (<code>/target</code> in the container), not into your folders. It survives restarts.</li>
<li><strong>Stop</strong>: <code>docker compose down</code>. Your files stay. <code>docker compose up -d</code> starts it again.</li>
<li><strong>Update</strong>: <code>git pull</code>, then <code>docker compose up -d --build</code>.</li>
<li><strong>Remove everything</strong>: <code>docker compose down --volumes --rmi local</code>.</li>
</ul>`,
    ko: `<ul>
<li><strong>편집</strong>: 받은 폴더의 <code>course/</code>와 <code>pc/</code>가 컨테이너의 <code>/work/course</code>, <code>/work/pc</code>와 같은 파일입니다. PC의 편집기(VS Code + rust-analyzer 확장을 권합니다)로 고치고, 빌드는 컨테이너 셸에서 합니다. 컨테이너 안에도 <code>nano</code>와 <code>vi</code>가 있습니다.</li>
<li><strong>빌드 결과물</strong>은 내 폴더가 아니라 Docker 볼륨(컨테이너의 <code>/target</code>)에 쌓이고, 재시작해도 남습니다.</li>
<li><strong>종료</strong>: <code>docker compose down</code>. 내 파일은 그대로입니다. 다시 시작은 <code>docker compose up -d</code>.</li>
<li><strong>업데이트</strong>: <code>git pull</code> 후 <code>docker compose up -d --build</code>.</li>
<li><strong>전부 지우기</strong>: <code>docker compose down --volumes --rmi local</code>.</li>
</ul>`,
  },
  {
    h: txt("Troubleshooting", "문제 해결"),
    en: `<table><thead><tr><th>What you see</th><th>What to do</th></tr></thead><tbody>
<tr><td><code>Cannot connect to the Docker daemon</code> / <code>docker_engine ... pipe</code> not found</td><td>Docker Desktop is not running: start it and wait. On Linux: <code>sudo systemctl start docker</code>.</td></tr>
<tr><td><code>permission denied ... docker.sock</code> (Linux)</td><td>Your user is not in the <code>docker</code> group yet: run the <code>usermod</code> command of step 1 and log in again.</td></tr>
<tr><td><code>port is already allocated</code> (7878 or 7879)</td><td>Another program uses the port. Stop it, or delete the <code>ports:</code> lines in <code>compose.yaml</code> (only needed to reach a server from outside the container).</td></tr>
<tr><td><code>service "lab" is not running</code></td><td>Run <code>docker compose up -d</code> first, in the <code>rust-lab</code> folder.</td></tr>
<tr><td>Files in <code>course/</code> or <code>pc/</code> belong to root (Linux)</td><td>Set <code>LAB_UID</code> and <code>LAB_GID</code> as in step 2, then <code>docker compose up -d</code> again. Fix existing files with <code>sudo chown -R $USER course pc</code>.</td></tr>
<tr><td>The build is very slow on Windows</td><td>Clone the repository inside WSL (<code>\\\\wsl$</code>, e.g. your Ubuntu home), not under <code>C:\\</code>: shared Windows folders are slow.</td></tr>
<tr><td>A school PC where Docker cannot be installed</td><td>Use the browser lab for weeks 1–7, and ask your instructor about the rest.</td></tr>
</tbody></table>`,
    ko: `<table><thead><tr><th>증상</th><th>해결</th></tr></thead><tbody>
<tr><td><code>Cannot connect to the Docker daemon</code> / <code>docker_engine</code> 파이프를 찾을 수 없음</td><td>Docker Desktop이 실행 중이 아닙니다. 실행하고 기다리세요. Linux는 <code>sudo systemctl start docker</code>.</td></tr>
<tr><td><code>permission denied ... docker.sock</code> (Linux)</td><td>계정이 아직 <code>docker</code> 그룹에 없습니다. 1단계의 <code>usermod</code> 명령을 실행하고 다시 로그인하세요.</td></tr>
<tr><td><code>port is already allocated</code> (7878 또는 7879)</td><td>다른 프로그램이 그 포트를 쓰고 있습니다. 그 프로그램을 끄거나 <code>compose.yaml</code>의 <code>ports:</code> 줄을 지우세요 (컨테이너 밖에서 서버에 접속할 때만 필요합니다).</td></tr>
<tr><td><code>service "lab" is not running</code></td><td><code>rust-lab</code> 폴더에서 <code>docker compose up -d</code>를 먼저 실행하세요.</td></tr>
<tr><td><code>course/</code>, <code>pc/</code>의 파일이 root 소유가 됨 (Linux)</td><td>2단계처럼 <code>LAB_UID</code>, <code>LAB_GID</code>를 설정하고 <code>docker compose up -d</code>를 다시 실행하세요. 이미 생긴 파일은 <code>sudo chown -R $USER course pc</code>.</td></tr>
<tr><td>Windows에서 빌드가 매우 느림</td><td>저장소를 <code>C:\\</code> 아래가 아니라 WSL 안(예: Ubuntu의 홈 디렉터리)에 받으세요. Windows 폴더를 공유하면 느립니다.</td></tr>
<tr><td>Docker를 설치할 수 없는 학교 PC</td><td>1~7주차는 브라우저 실습을 쓰고, 나머지는 담당 교수에게 문의하세요.</td></tr>
</tbody></table>`,
  },
  {
    h: txt("Without Docker: rustup", "Docker 없이: rustup"),
    en: `<p>Installing Rust directly also works, and is what you will do after the course: follow <a href="https://www.rust-lang.org/tools/install">rust-lang.org/tools/install</a> (<code>rustup</code>). On Windows, rustup also asks for the Visual Studio C++ Build Tools. Week 15's C interop lab needs a C compiler (<code>gcc</code>, <code>clang</code> or MSVC). The course uses Docker so that everyone has the same environment.</p>`,
    ko: `<p>Rust를 직접 설치해도 되고, 수업이 끝난 뒤에는 그렇게 쓰게 됩니다. <a href="https://www.rust-lang.org/tools/install">rust-lang.org/tools/install</a>의 안내(<code>rustup</code>)를 따르세요. Windows에서는 rustup이 Visual Studio C++ Build Tools도 요구합니다. 15주차의 C 연동 실습에는 C 컴파일러(<code>gcc</code>, <code>clang</code>, MSVC 중 하나)가 필요합니다. 수업에서는 모두가 같은 환경을 쓰도록 Docker를 기준으로 합니다.</p>`,
  },
];

write(
  "setup.html",
  layout({
    title: txt("Setup: Docker on your PC", "설치: 내 PC에서 Docker로"),
    root: "",
    current: "setup",
    body: `  <header class="page-head">
    <h1>${bothText("Setup: Docker on your PC", "설치: 내 PC에서 Docker로")}</h1>
    <p class="lead">${bothText(
      "For the labs the browser cannot run — external crates and weeks 9–15 — and for a fast copy of weeks 1–7.",
      "브라우저에서 할 수 없는 실습(외부 크레이트, 9~15주차)과, 1~7주차를 제 속도로 실행하기 위한 환경입니다."
    )}</p>
  </header>
${setupSections
  .map(
    (sec) => `    <article class="notes">
      <h2 class="notes-title">${bothText(sec.h.en, sec.h.ko)}</h2>
${both({ en: `\n${sec.en}\n`, ko: `\n${sec.ko}\n` }, "div")}
    </article>`
  )
  .join("\n")}`,
  })
);

// ---------------------------------------------------------------- hub

function rustVersion() {
  // Recorded by scripts/build-images.sh.
  const f = "images/rust-version";
  return exists(f) ? read(f).trim() : "";
}

// The one-line summary of a single-part chapter, shortened for a card.
function cls0Summary(chapter) {
  const cls = chapter.classes[0];
  const cut = (t) => {
    const first = t.split(/(?<=[.!?。])\s|(?<=다\.)\s/)[0];
    return first.length > 160 ? first.slice(0, 157) + "…" : first;
  };
  return { en: cut(cls.en.summary ?? cls.summary), ko: cut(cls.summary) };
}

const exampleCount = chapters.reduce((n, c) => n + exampleIds(c).length, 0);

write(
  "index.html",
  layout({
    title: txt(SITE, SITE),
    root: "",
    current: "home",
    body: `  <header class="hero">
    <div class="hero-text">
      <p class="eyebrow">${bothText("Rust Programming · 16 weeks", "Rust 프로그래밍 · 16주")}</p>
      <h1>${bothText("Learn Rust by compiling it, right in your browser", "브라우저에서 바로 컴파일하며 배우는 Rust")}</h1>
      <p class="lead">${bothText(
        `Nothing to install. Each week's page boots a small Linux with rustc and cargo ${rustVersion()} right in your browser — pick an example and press ▶ to type its commands into the terminal.`,
        `설치할 것이 없습니다. 주차 페이지를 열면 브라우저 안에서 rustc·cargo ${rustVersion()}가 든 작은 Linux가 부팅되고, 예제를 고른 뒤 ▶를 누르면 명령이 터미널에 입력됩니다.`
      )}</p>
      <div class="hero-actions">
        <a class="btn primary" href="#chapters">${bothText("Browse the chapters", "목차 보기")}</a>
        <a class="btn" href="playground.html">${bothText("Open the playground", "자유 실습 열기")}</a>
      </div>
      <p class="hero-stats">${bothText(
        `${chapters.length} chapters · ${exampleCount} examples`,
        `${chapters.length}개 장 · 예제 ${exampleCount}개`
      )}</p>
    </div>
    <div class="hero-term" aria-hidden="true">
      <div class="term-bar"><span class="dots"><i></i><i></i><i></i></span><span>student@rust-lab</span></div>
      <pre><span class="p">student@rust-lab:~$</span> rustc hello.rs
<span class="p">student@rust-lab:~$</span> ./hello
What is your name?
Mina
Hello, Mina!
<span class="p">student@rust-lab:~$</span> <span class="cursor"> </span></pre>
    </div>
  </header>

  <section class="howto" aria-label="How to use / 사용법">
    <ol>
      <li><span class="n">1</span><div><strong>${bothText("Pick a chapter", "장 고르기")}</strong><p>${bothText(
        "Use the chapter menu at the top of every page, or the cards below.",
        "모든 페이지 맨 위의 장 메뉴나 아래 카드를 누릅니다."
      )}</p></div></li>
      <li><span class="n">2</span><div><strong>${bothText("Choose an example", "예제 고르기")}</strong><p>${bothText(
        "All of the chapter's examples share one machine; switching just changes directory.",
        "그 장의 예제는 한 머신을 같이 씁니다. 바꾸면 디렉터리만 옮겨 갑니다."
      )}</p></div></li>
      <li><span class="n">3</span><div><strong>${bothText("Press ▶", "▶ 누르기")}</strong><p>${both({
        en: "Each step's command is typed into the terminal. Edit with <code>nano</code> and run it again — the source below follows your edits.",
        ko: "단계마다 명령이 터미널에 입력됩니다. <code>nano</code>로 고쳐 다시 실행해 보세요 — 아래 소스도 고친 대로 바뀝니다.",
      })}</p></div></li>
    </ol>
    <p class="tip">${both({
      en: `Short addresses: add a week to the site address, e.g. <a href="w03/"><code>w03/</code></a>, and <code>#ex=</code> plus an example name to open it directly, e.g. <a href="w03/#ex=s2_drop"><code>w03/#ex=s2_drop</code></a>.`,
      ko: `짧은 주소: 사이트 주소 뒤에 주차를 붙이면 됩니다. 예: <a href="w03/"><code>w03/</code></a>. <code>#ex=</code>와 예제 이름을 더하면 그 예제가 바로 열립니다. 예: <a href="w03/#ex=s2_drop"><code>w03/#ex=s2_drop</code></a>`,
    })}</p>
  </section>

  <main class="list" id="chapters">
    <div class="chapter-grid">
${chapters
  .map((chapter) => {
    const entries = exampleIds(chapter);
    const href = `${chapter.id}/index.html`;
    return `      <article class="chapter-card">
        <a class="chapter-card-head" href="${href}">
          <span class="ch-num">${chapter.num}</span>
          <span class="ch-name">${bothText(chapter.title.en, chapter.title.ko)}<small>${bothText(
            `${entries.length} example${entries.length === 1 ? "" : "s"}`,
            `예제 ${entries.length}개`
          )}</small></span>
          <span class="ch-go" aria-hidden="true">→</span>
        </a>
${chapter.classes.length > 1 ? `        <ul class="ch-parts">
${chapter.classes.map((cls) => `          <li>${bothText(cls.en.title ?? cls.title, cls.title)}</li>`).join("\n")}
        </ul>
` : `        <p class="ch-sum">${bothText(cls0Summary(chapter).en, cls0Summary(chapter).ko)}</p>
`}        <ul class="chips">
${entries.map((e) => `          <li><a href="${href}#ex=${e.id}">${esc(e.ex.name)}</a></li>`).join("\n")}
        </ul>
        <p class="ch-short"><code>${chapter.id}/</code></p>
      </article>`;
  })
  .join("\n")}
      <article class="chapter-card special">
        <a class="chapter-card-head" href="setup.html">
          <span class="ch-num">PC</span>
          <span class="ch-name">${bothText("Setup: Docker on your PC", "설치: 내 PC에서 Docker로")}<small>docker compose · ${bothText("weeks 9–15, external crates", "9~15주차, 외부 크레이트")}</small></span>
          <span class="ch-go" aria-hidden="true">→</span>
        </a>
        <p class="ch-sum">${bothText("Install Docker, start the lab container, and run the labs that need crates.io (rand, clap, serde, tokio) — and weeks 1–7 at full speed.", "Docker를 설치하고 실습 컨테이너를 띄워, crates.io가 필요한 실습(rand·clap·serde·tokio)과 1~7주차를 제 속도로 실행합니다.")}</p>
      </article>
      <article class="chapter-card special">
        <a class="chapter-card-head" href="playground.html">
          <span class="ch-num">&gt;_</span>
          <span class="ch-name">${bothText("Playground", "자유 실습")}<small>rustc · cargo · nano · ${bothText("file exchange", "파일 주고받기")}</small></span>
          <span class="ch-go" aria-hidden="true">→</span>
        </a>
        <p class="ch-sum">${bothText("rustc and cargo on your own code, uploading your files and downloading results.", "rustc와 cargo로 내 코드 실행, 내 컴퓨터의 파일 올리기와 결과 받기.")}</p>
      </article>
    </div>
  </main>`,
  })
);

console.log(
  `generated ${pageCount} chapter pages from ${classes.length} classes (${notesCount} with lecture notes), plus index.html, playground.html and setup.html`
);
if (untranslated.length) console.log(`no English yet: ${untranslated.join("; ")}`);
