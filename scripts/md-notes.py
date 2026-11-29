#!/usr/bin/env python3
"""class-notes/md/<class>.md -> class-notes/<class>.html

The lecture notes are inlined into the chapter pages by scripts/gen-pages.mjs,
which only accepts a small set of tags and no stray "<" or "&".  Rust text is
full of both (&mut, Vec<String>), so the notes are written in a small subset
of Markdown and escaped here:

    ## heading          ### sub-heading
    paragraph text with `code`, **bold** and [example](s2_drop.html) links
    - list item
    | a | b |           table (first row = header)
    ```                 code block
    ```

    scripts/md-notes.py            (then: node scripts/gen-pages.mjs)
"""
import html, os, re, sys

REPO = os.path.dirname(os.path.dirname(os.path.abspath(__file__)))
SRC = os.path.join(REPO, "class-notes", "md")

def inline(text):
    out, pos = [], 0
    for m in re.finditer(r"`([^`]+)`|\*\*([^*]+)\*\*|\[([^\]]+)\]\(([^)]+)\)", text):
        out.append(html.escape(text[pos:m.start()], quote=False))
        if m.group(1) is not None:
            out.append(f"<code>{html.escape(m.group(1), quote=False)}</code>")
        elif m.group(2) is not None:
            out.append(f"<strong>{html.escape(m.group(2), quote=False)}</strong>")
        else:
            out.append(f'<a href="{html.escape(m.group(4))}">{html.escape(m.group(3), quote=False)}</a>')
        pos = m.end()
    out.append(html.escape(text[pos:], quote=False))
    return "".join(out)

def convert(md):
    out, lines, i = [], md.split("\n"), 0
    while i < len(lines):
        line = lines[i]
        if not line.strip():
            i += 1
        elif line.startswith("```"):
            j = i + 1
            while not lines[j].startswith("```"):
                j += 1
            out.append("<pre><code>" + html.escape("\n".join(lines[i + 1:j]), quote=False) + "</code></pre>")
            i = j + 1
        elif line.startswith("### "):
            out.append(f"<h3>{inline(line[4:])}</h3>"); i += 1
        elif line.startswith("## "):
            out.append(f"<h2>{inline(line[3:])}</h2>"); i += 1
        elif line.startswith("- "):
            items = []
            while i < len(lines) and lines[i].startswith("- "):
                items.append(f"  <li>{inline(lines[i][2:])}</li>"); i += 1
            out.append("<ul>\n" + "\n".join(items) + "\n</ul>")
        elif line.startswith("|"):
            rows = []
            while i < len(lines) and lines[i].startswith("|"):
                cells = [c.strip() for c in re.split(r"(?<!\\)\|", lines[i].strip().strip("|"))]
                if not all(re.fullmatch(r":?-+:?", c) for c in cells):
                    rows.append([inline(c.replace("\\|", "|")) for c in cells])
                i += 1
            head = "<thead><tr>" + "".join(f"<th>{c}</th>" for c in rows[0]) + "</tr></thead>"
            body = "\n".join("<tr>" + "".join(f"<td>{c}</td>" for c in r) + "</tr>" for r in rows[1:])
            out.append(f"<table>\n{head}\n<tbody>\n{body}\n</tbody>\n</table>")
        else:
            para = []
            while i < len(lines) and lines[i].strip() and not re.match(r"(#|- |\||```)", lines[i]):
                para.append(lines[i].strip()); i += 1
            out.append(f"<p>{inline(' '.join(para))}</p>")
    return "\n".join(out) + "\n"

names = sys.argv[1:] or sorted(f[:-3] for f in os.listdir(SRC) if f.endswith(".md"))
for name in names:
    with open(os.path.join(SRC, name + ".md"), encoding="utf-8") as f:
        page = convert(f.read())
    with open(os.path.join(REPO, "class-notes", name + ".html"), "w", encoding="utf-8") as f:
        f.write(page)
print(f"class-notes: {len(names)} files")
