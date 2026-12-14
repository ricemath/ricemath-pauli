"""Put the real outputs (from the blessed test run) in the text blocks of README.md. Worker tool."""
outs = open("docs/worker-notes/outputs.txt", encoding="utf-8").read().split("\u0001")[:-1]
text = open("README.md", encoding="utf-8").read()
parts = text.split("```text\nPENDING\n```")
assert len(parts) == len(outs) + 1, (len(parts), len(outs))
res = parts[0]
for o, p in zip(outs, parts[1:]):
    res += "```text\n" + o + "```" + p
open("README.md", "w", encoding="utf-8").write(res)
