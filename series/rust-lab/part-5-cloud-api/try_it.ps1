# Build the image, run it, and try every endpoint. Needs Docker Desktop.
# Windows PowerShell 5.1 or PowerShell 7.   (Linux/macOS: try_it.sh)
# curl.exe ships with Windows 10 and 11. JSON bodies come from files, so
# there are no quoting problems: note.json and bad_note.json.
Push-Location $PSScriptRoot
if (-not (Test-Path Cargo.lock)) { cargo generate-lockfile }  # Dockerfile uses --locked
docker build -t notes-api:0.1.0 .
docker run -d --rm --name notes-api -p 8080:8080 notes-api:0.1.0
Start-Sleep -Seconds 2
curl.exe -s http://localhost:8080/health; ''
curl.exe -s -i -X POST http://localhost:8080/notes `
    -H 'content-type: application/json' --data '@note.json' | Select-Object -First 1
curl.exe -s -X POST http://localhost:8080/notes `
    -H 'content-type: application/json' --data '@bad_note.json'; ''   # 422 + message
curl.exe -s http://localhost:8080/notes; ''
docker images notes-api:0.1.0       # check the size
docker stop notes-api               # sends SIGTERM
Pop-Location
