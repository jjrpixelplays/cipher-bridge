# serve.sh - a private API: localhost only, key required
export COLI_MODEL=~/colibri-models/qwen36-35b
export COLI_API_KEY="$(openssl rand -hex 24)"   # keep it in a vault
./coli serve --host 127.0.0.1 --port 8000 --model-id qwen36-local \
  --max-queue 8 --queue-timeout 300 --kv-slots 4 &
sleep 10                                       # loading takes a moment
URL=http://127.0.0.1:8000; AUTH="Authorization: Bearer $COLI_API_KEY"
curl -s $URL/health                            # liveness, no key needed
curl -s $URL/v1/models -H "$AUTH"              # model list
curl -s $URL/v1/chat/completions -H "$AUTH" \
  -H "Content-Type: application/json" -d '{"model": "qwen36-local",
  "messages": [{"role": "user", "content": "Hi in 5 words"}],
  "max_tokens": 32}'
curl -s -o /dev/null -w "no key -> %{http_code}\n" $URL/v1/models
