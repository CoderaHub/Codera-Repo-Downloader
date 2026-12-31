"""Check reachable Git objects. Never print matches or file contents."""
import re
import subprocess
import sys

rules = {
    "Hugging Face": rb"\bhf_[a-zA-Z0-9]{24,}\b",
    "GitHub": rb"(?:gh[pousr]_[a-zA-Z0-9]{30,}|github_pat_[a-zA-Z0-9_]{40,})",
    "key": rb"-----BEGIN (?:RSA |EC |OPENSSH |DSA |ENCRYPTED )?PRIVATE KEY-----",
    "AWS": rb"(?:AKIA|ASIA)[A-Z0-9]{16}",
    "personal": rb"[\w.+-]+@(?:hotmail|outlook|gmail|yahoo)\.[a-z]{2,}",
    "literal": rb"""(?:client_secret|access_token|refresh_token|password|api_key)["']?\s*[:=]\s*["'][\w./+=-]{16,}["']""",
}
patterns = {name: re.compile(expr, re.I) for name, expr in rules.items()}
refs = sys.argv[1:] or ["--all"]
objects = subprocess.check_output(["git", "rev-list", "--objects", "--no-object-names", *refs]).splitlines()
if not objects:
    sys.exit("No history to inspect")
hits = 0
with subprocess.Popen(["git", "cat-file", "--batch"], stdin=subprocess.PIPE, stdout=subprocess.PIPE) as git:
    for oid in objects:
        git.stdin.write(oid + b"\n")
        git.stdin.flush()
        obj, kind, size = git.stdout.readline().split()
        data = git.stdout.read(int(size))
        if obj != oid or len(data) != int(size) or git.stdout.read(1) != b"\n":
            sys.exit("Incomplete object read")
        for name, pattern in patterns.items():
            if pattern.search(data):
                print(name, kind.decode(), oid[:12].decode())
                hits += 1
    git.stdin.close()
    if git.wait():
        sys.exit("Git read failed")
print(len(objects), "objects checked,", hits, "findings")
sys.exit(bool(hits))
