# client.py - stream from COLIBRI's OpenAI-compatible API, retry on 429
import json, os, time, requests
API = os.getenv("COLI_API", "http://127.0.0.1:8000/v1/chat/completions")
HDR = {"Authorization": f"Bearer {os.environ['COLI_API_KEY']}"}
def ask(prompt, slot=None, model="qwen36-local", tries=5):
    body = {"model": model, "stream": True, "max_tokens": 512,
            "messages": [{"role": "user", "content": prompt}]}
    if slot is not None: body["cache_slot"] = slot    # reuse a KV slot
    for n in range(tries):
        r = requests.post(API, json=body, headers=HDR, stream=True)
        if r.status_code == 429: time.sleep(2 ** n); continue  # busy
        r.raise_for_status()
        for line in r.iter_lines(decode_unicode=True):
            if line.startswith("data: {"):        # one SSE chunk
                d = json.loads(line[6:])["choices"][0]["delta"]
                print(d.get("content") or "", end="", flush=True)
        return print()
    raise RuntimeError("still busy after retries")
ask("Explain Mixture-of-Experts in 3 lines.")
