"""Check shared rules and bilingual examples without constraining translations."""
from pathlib import Path
import re

ROOT = Path(__file__).resolve().parents[1]


def read(name):
    return (ROOT / name).read_text(encoding="utf-8")


def signature(text):
    links = re.findall(r'\]\(([^)]+)\)', text)
    links = ["#using-rust-memory-operations-from-other-languages"
             if link == "#rust-のメモリ操作を他言語から使う" else link for link in links]
    return (len(re.findall("^## ", text, re.M)),
            re.findall(r"```.*?```", text, re.S),
            sorted(re.sub(r"docs/memory/(ja|en)/", "docs/memory/", link)
                   for link in links))


def check():
    rules = read("AI.md").splitlines()
    for prefix in ("At project start,", "- Server and SSR", "- Minimize markup",
                   "- Target FastAPI", "- Use versionless trusted GraphQL"):
        expected = [line for line in rules if line.startswith(prefix)]
        if len(expected) != 1:
            raise SystemExit(f"AI.md: expected one rule starting with {prefix}")
        for name in ("AGENTS.md", "CLAUDE.md", "GEMINI.md"):
            if expected[0] not in read(name).splitlines():
                raise SystemExit(f"{name}: inconsistent rule starting with {prefix}")
    en, ja = map(read, ("README.md", "README.japan.md"))
    if en == ja or not re.search("[ぁ-ん]", ja):
        raise SystemExit("Expected a separate Japanese translation")
    for field, a, b in zip(("section count", "examples", "links"),
                           signature(en), signature(ja)):
        if not a or a != b:
            raise SystemExit(f"README mismatch: {field}")


if __name__ == "__main__":
    check()

