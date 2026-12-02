# tune.sh - plan, measure, then keep only what helps (one knob at a time)
export COLI_MODEL=~/colibri-models/glm-5.2
./coli plan --policy quality    # hot (VRAM), warm (RAM), cold (disk)
./coli tune                     # saves a profile only if >=3% faster

DIRECT=1 ./coli chat            # O_DIRECT reads: often faster on NVMe
RAM_GB=48 ./coli chat           # let the expert cache claim more RAM
PIN=auto ./coli chat            # pin hot experts from your history
PILOT=1 PIPE=1 ./coli chat      # prefetch next layer (experimental)
./coli chat --topp 0.7          # 30-40% less disk, but lossy
DRAFT=0 ./coli chat             # MTP speculation off, to compare
COLI_MODEL_MIRROR=/nvme2/glm-5.2 ./coli chat   # read from a 2nd SSD
