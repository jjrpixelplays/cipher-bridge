# mcp_inventory.py - list every MCP server your AI clients will launch
import json, os, sys
from redflags import scan                      # next slide
H = os.path.expanduser("~")
CONFIGS = [                                    # add your clients here
    f"{H}/Library/Application Support/Claude/claude_desktop_config.json",
    f"{H}/AppData/Roaming/Claude/claude_desktop_config.json",
    f"{H}/.config/Claude/claude_desktop_config.json",
    f"{H}/.cursor/mcp.json", f"{H}/.claude.json", ".mcp.json",
] + sys.argv[1:]
for cfg in filter(os.path.exists, CONFIGS):
    servers = json.load(open(cfg)).get("mcpServers", {})
    for name, s in servers.items():
        cmd = " ".join([s.get("command", "")] + s.get("args", []))
        print(f"\n[{name}] from {cfg}\n  launches: {cmd}")
        for arg in s.get("args", []):          # local code we can read
            if os.path.exists(arg):
                for hit in scan(arg): print("  [!]", hit)
