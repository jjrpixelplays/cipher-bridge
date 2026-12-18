# Rust Lab, Part 5: Rust in the Cloud: A Tiny API in Docker and Kubernetes

▶️ **Video:** _coming soon_ · Part of the [Rust Lab series](../README.md)

**notes-api** is a small JSON API built with axum 0.8 and tokio. It has input validation, a request-body limit and graceful shutdown on SIGTERM, a two-stage distroless Docker image, and a locked-down Kubernetes deployment.

## Files

| File | What it does |
|---|---|
| `src/main.rs` | Routes `GET /health`, `GET /notes` and `POST /notes`; 16 KiB body limit; graceful shutdown. |
| `src/validate.rs` | Plain-Rust input rules (title 1–100 chars, body ≤ 4,000, no control characters, at most 1,000 notes) + 3 tests. |
| `Dockerfile` | `rust:1.100-slim-trixie` build stage → `gcr.io/distroless/cc-debian13:nonroot` runtime. |
| `k8s/deployment.yaml` | Deployment + Service: non-root, read-only root filesystem, all capabilities dropped, probes, limits. |
| `try_it.sh` | Builds and runs the image, then curls every endpoint. |

## Run it

```bash
cargo run                         # http://localhost:8080/health
sh try_it.sh                      # Docker + curl
kubectl apply -f k8s/deployment.yaml   # after pushing your image; edit the image name
```

## Windows (PowerShell)

If scripts are blocked, run once: `Set-ExecutionPolicy -Scope CurrentUser RemoteSigned`.

```powershell
cargo run                                   # http://localhost:8080/health
curl.exe -s -X POST http://localhost:8080/notes -H 'content-type: application/json' --data '@note.json'
.\try_it.ps1                                # Docker Desktop + curl.exe
```

On Windows, `shutdown()` listens for Ctrl+C; inside the Linux container it also handles SIGTERM.

⚠️ The Windows `.ps1` scripts haven't been run on Windows yet (the test machine was Linux). Tell us if anything differs.

## Tested?

✅ `src/validate.rs`: 3 tests pass and it's clippy-clean (tested on its own with `rustc --test`).
⚠️ **Not compiled or run here:** `src/main.rs`, the `Dockerfile` and `try_it.sh`. The test machine couldn't download crates and had no Docker daemon. The code is written against the axum 0.8.9 and tokio 1.x docs. If something doesn't build, please open an issue.
✅ `k8s/deployment.yaml` parses as valid YAML (not applied to a cluster).

Notes:
- `Cargo.lock` isn't committed: `cargo build` (or `try_it.sh`) creates it, and the Dockerfile builds with `--locked`.
- The unix signal code needs Linux or macOS (use WSL or Docker on Windows).
- Before production, add real storage, TLS and auth, timeouts and rate limits (tower-http), and tracing. Pin base images by digest.

_Checked 14 Dec 2026. Rust 1.100.1 is the current stable release; the code here was tested with Rust 1.97 on Linux and needs Rust 1.85+ (edition 2024)._

[⬅ Rust Lab series](../README.md) · [⬅ All videos](../../../README.md)
