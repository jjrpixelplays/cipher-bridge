#!/usr/bin/env sh
# Build the image, run it, and try every endpoint. Needs Docker + curl.
set -eu
cd "$(dirname "$0")"
[ -f Cargo.lock ] || cargo generate-lockfile   # Dockerfile uses --locked
docker build -t notes-api:0.1.0 .
docker run -d --rm --name notes-api -p 8080:8080 notes-api:0.1.0
sleep 1
curl -s localhost:8080/health; echo
curl -s -i -X POST localhost:8080/notes -H 'content-type: application/json' \
     -d '{"title":"Rust Lab","body":"Part 5"}' | head -1
curl -s -X POST localhost:8080/notes -H 'content-type: application/json' \
     -d '{"title":"","body":"x"}'; echo        # 422 + message
curl -s localhost:8080/notes; echo
docker images notes-api:0.1.0                    # check the size
docker stop notes-api                            # sends SIGTERM
