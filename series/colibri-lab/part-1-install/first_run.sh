# first_run.sh - your first session (run inside colibri/c)
M=~/colibri-models/qwen36-35b   # the folder setup created; check yours

./coli doctor --model "$M"      # read-only: libraries, files, rights
./coli plan   --model "$M"      # what goes in VRAM, RAM and on disk
./coli chat   --model "$M"      # simple terminal chat
./coli web    --model "$M"      # API + browser chat, 127.0.0.1:8000
./coli tui                      # full-screen chat with an expert map

./coli status                   # is it running? (Windows: coli.cmd)
./coli stop                     # stop it cleanly
