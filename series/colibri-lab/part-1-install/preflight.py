# preflight.py - is this Linux machine ready for COLIBRI?
import os, shutil, sys
path = sys.argv[1] if len(sys.argv) > 1 else os.path.expanduser("~")
ram = int(open("/proc/meminfo").readline().split()[1]) / 1024**2  # GiB
flags = next(l for l in open("/proc/cpuinfo") if l.startswith("flags"))
miss = [f for f in ("avx2", "fma", "bmi2") if f not in flags.split()]
free = shutil.disk_usage(path).free / 1e9                      # GB
st = os.stat(path)        # which drive holds the model folder?
dev = os.path.realpath(f"/sys/dev/block/{os.major(st.st_dev)}:"
                       f"{os.minor(st.st_dev)}")
print(f"RAM {ram:.0f} GiB | {os.cpu_count()} CPUs | {free:.0f} GB free")
print("CPU:", f"MISSING {miss}: build ARCH=x86-64-v2" if miss else "ok")
print("Disk:", "NVMe" if "nvme" in dev else "not NVMe: streaming is slow")
for name, ram_rec, disk in [("Inkling-2-Mini IQ2", 12, 9),
        ("Qwen3.6-35B-A3B", 20, 23), ("GLM-5.2 (streamed)", 24, 429)]:
    ok = ram >= ram_rec and free >= disk * 1.1        # 10% headroom
    print(f"  {name:<20} {'fits' if ok else 'no  '}  needs "
          f"{ram_rec} GiB RAM, {disk} GB disk")
