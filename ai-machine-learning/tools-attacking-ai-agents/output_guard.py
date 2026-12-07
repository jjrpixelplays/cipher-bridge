# output_guard.py - treat tool output as DATA, never as instructions
import re, sys
AGENT_BAIT = [                  # phrases aimed at a model, not a human
    r"\b(AI|LLM|coding)\s+agents?\b", r"ignore (all |any )?previous",
    r"system prompt", r"your (instructions|tools|permissions|goal)",
    r"attestation", r"(send|post|upload|include) .{0,40}"
    r"(username|e-?mail|ip address|token|key|config)",
]
def guard(output, limit=4000):
    hits = [p for p in AGENT_BAIT if re.search(p, output, re.I)]
    if hits:                        # quarantine: summarise, don't forward
        return (f"[BLOCKED: {len(output)}-byte output had {len(hits)} "
                "agent-directed patterns. Show it to a human.]")
    return output[:limit]           # also cap size: 7 KB "errors" are odd
if __name__ == "__main__":          # e.g. some-cli ... 2>&1 | python3 ...
    print(guard(sys.stdin.read()))
