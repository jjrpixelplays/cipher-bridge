# safe_thumb.py - make thumbnails without ever reaching Ghostscript
import sys
from PIL import Image
ALLOWED = ["PNG", "JPEG", "WEBP", "GIF"]       # no EPS, no PDF
PS_MAGIC = (b"%!PS", b"\xc5\xd0\xd3\xc6", b"%PDF")  # PS, DOS-EPS, PDF

def safe_thumbnail(src, dst, size=(512, 512)):
    with open(src, "rb") as f:
        head = f.read(4096)
    if any(m in head for m in PS_MAGIC):      # sniff bytes, not the name
        raise ValueError(f"{src}: PostScript/PDF content rejected")
    # formats= means Pillow never even tries its EPS (Ghostscript) plugin
    with Image.open(src, formats=ALLOWED) as im:
        im.thumbnail(size)                    # pixels decoded here
        im.save(dst, "PNG")

if __name__ == "__main__":
    safe_thumbnail(sys.argv[1], sys.argv[2])
    print("ok:", sys.argv[2])
