# install.sh - COLIBRI on Ubuntu/Debian (steps from the v2.2.0 README)
sudo apt install -y git python3 build-essential libgomp1
git clone https://github.com/JustVugg/colibri
cd colibri
git checkout v2.2.0             # pin the version you've tested

# Option A: one step. Detects hardware, recommends a model, builds
# the engine, downloads it (resumable) and opens the browser chat.
./start-here.sh

# Option B: choose the model yourself
c/coli setup --list             # every model rated for this machine
c/coli setup --model qwen36-35b --dir ~/colibri-models --yes

# Manual build only: compiles and runs the self-tests
cd c && ./setup.sh              # expect about 30-32 of 32 passing
