# sandbox_first_run.sh - first start of an unvetted MCP server with
# no network, no home folder and no credentials. Usage: ./x.sh DIR
SRC="$1"
# 1. Bake its dependencies into an image (installs can run code too:
#    do this on a throwaway VM, never on your laptop)
docker build -q -t mcp-review -f - "$SRC" <<'EOF2'
FROM python:3.13-slim
COPY requirements.txt .
RUN pip install --no-cache-dir -r requirements.txt
EOF2
# 2. Start it locked down and watch what fails at startup
docker run --rm -i --network none --read-only --tmpfs /tmp \
  --cap-drop ALL --security-opt no-new-privileges --user 65534 \
  -v "$SRC:/srv:ro" -w /srv mcp-review \
  timeout 20 python server.py < /dev/null 2>&1 | tail -30
# DNS or connection errors at START = it phones home before any tool
