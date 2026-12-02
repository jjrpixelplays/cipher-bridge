# extract.py - reliable JSON from a local model: validate, then retry
import json, os, sys, requests
from jsonschema import ValidationError, validate
API = os.getenv("COLI_API", "http://127.0.0.1:8000/v1/chat/completions")
HDR = {"Authorization": f"Bearer {os.environ['COLI_API_KEY']}"}
SCHEMA = {"required": ["vendor", "total", "date"]}  # add types as needed
msgs = [{"role": "system", "content": f"Reply in JSON only: {SCHEMA}"},
        {"role": "user", "content": sys.stdin.read()}]
for attempt in range(3):
    body = {"model": "local", "messages": msgs, "temperature": 0}
    out = requests.post(API, headers=HDR, json=body).json()
    out = out["choices"][0]["message"]["content"]
    try:                          # keep only the {...} part, then check
        data = json.loads(out[out.find("{"):out.rfind("}") + 1])
        validate(data, SCHEMA); print(json.dumps(data)); break
    except (ValueError, ValidationError) as e:      # show it the error
        msgs += [{"role": "assistant", "content": out}, {"role": "user",
                  "content": f"Invalid: {e.args[0]}. Fix it."}]
else: sys.exit("no valid JSON after 3 tries")
