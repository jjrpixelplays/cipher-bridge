# worker.py - overnight queue: COLIBRI reviews git diffs while you sleep
import os, sqlite3, subprocess, sys, requests
API = os.getenv("COLI_API", "http://127.0.0.1:8000/v1/chat/completions")
HDR = {"Authorization": f"Bearer {os.environ['COLI_API_KEY']}"}
db = sqlite3.connect("jobs.db", isolation_level=None)   # autocommit
db.execute("CREATE TABLE IF NOT EXISTS jobs (ref TEXT PRIMARY KEY,"
           " diff TEXT, review TEXT)")         # review NULL = to do
if sys.argv[1] == "add":                   # worker.py add main..feature
    diff = subprocess.run(["git", "diff", sys.argv[2]], check=True,
                          capture_output=True, text=True).stdout
    db.execute("INSERT OR IGNORE INTO jobs VALUES (?, ?, NULL)",
               (sys.argv[2], diff[:40000]))
todo = "SELECT ref, diff FROM jobs WHERE review IS NULL"
for ref, diff in db.execute(todo).fetchall() * (sys.argv[1] == "run"):
    msgs = [{"role": "user", "content": "Review this diff as a strict "
             "reviewer: bugs, security issues, fixes.\n\n" + diff}]
    out = requests.post(API, headers=HDR, json={"model": "local",
        "messages": msgs}).json()["choices"][0]["message"]["content"]
    db.execute("UPDATE jobs SET review=? WHERE ref=?", (out, ref))
