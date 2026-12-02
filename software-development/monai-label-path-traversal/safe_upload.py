# safe_upload.py - an upload endpoint nobody can walk out of (Flask)
import os, uuid
from flask import Flask, abort, request
from werkzeug.utils import secure_filename
app = Flask(__name__)
app.config["MAX_CONTENT_LENGTH"] = 512 * 1024 * 1024  # 512 MB
BASE = os.path.realpath("datastore")
ALLOWED = {".nii", ".nii.gz", ".dcm", ".nrrd", ".png"}  # data, not code
@app.put("/datastore/image")          # add your auth decorator here too
def upload():
    f = request.files.get("file") or abort(400)
    name = secure_filename(f.filename or "").lower()
    ext = os.path.splitext(name)[1]
    if name.endswith(".nii.gz"): ext = ".nii.gz"
    if ext not in ALLOWED: abort(415)   # never .py, .pth, .sh, .so ...
    dest = os.path.realpath(os.path.join(BASE, uuid.uuid4().hex + ext))
    if os.path.commonpath([dest, BASE]) != BASE: abort(400)  # belt+braces
    f.save(dest)                      # the server chose the name
    return {"image": os.path.basename(dest)}, 201
