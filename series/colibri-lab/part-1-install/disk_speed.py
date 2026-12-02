# disk_speed.py - real read speed of the drive that will hold models
import os, sys, time
path = os.path.join(sys.argv[1] if len(sys.argv) > 1 else ".", ".speed")
size, block = 1024**3, 8 * 1024**2            # 1 GiB, in 8 MiB chunks
buf = os.urandom(block)
with open(path, "wb") as f:
    for _ in range(size // block):
        f.write(buf)
    f.flush(); os.fsync(f.fileno())
fd = os.open(path, os.O_RDONLY)
os.posix_fadvise(fd, 0, 0, os.POSIX_FADV_DONTNEED)  # skip the RAM cache
t = time.perf_counter()
while os.read(fd, block):
    pass
gbs = size / (time.perf_counter() - t) / 1e9
os.close(fd); os.remove(path)
verdict = "great" if gbs > 3 else "ok" if gbs > 1 else "slow to stream"
print(f"read {gbs:.2f} GB/s: {verdict}")
