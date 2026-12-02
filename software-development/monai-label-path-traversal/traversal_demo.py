# traversal_demo.py - the MONAI Label bug pattern vs the PR #1915 fix
import os
BASE = os.path.realpath("datastore/images")
def vulnerable(image_id, ext):   # ext from the upload name; no check
    return os.path.realpath(os.path.join(BASE, image_id + ext))  # !!
def confine(path, base=BASE):         # the fix: resolve, then contain
    real = os.path.realpath(path)     # follows ../ and symlinks
    try:
        if os.path.commonpath([real, base]) == base:  # whole components
            return real
    except ValueError:                # different drives etc: fail closed
        pass
    raise PermissionError(f"blocked: {path!r} escapes {base}")
def fixed(image_id, ext):
    name = os.path.basename(image_id)                 # layer 2: endpoint
    if name in ("", ".", "..") or name.startswith("."):
        raise ValueError("bad image id")              # -> HTTP 400
    return confine(os.path.join(BASE, name + ext))
