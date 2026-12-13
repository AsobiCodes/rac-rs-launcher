"""Makes the Linux download of the launcher: a .tar.gz whose launcher keeps the run bit (mode 0755), so a file manager can extract it
and a double-click starts it (a browser saves a bare program without the run bit and Nautilus then says "no app installed for Executable").
Usage: python -I pack_tar.py <launcher binary> <README-first-steps.txt> <icon.png> <out.tar.gz>
Layout: rac-rs-launcher/{rac-rs-launcher (0755), README-first-steps.txt, OFL-NotoSansJP.txt and rac-rs-launcher.png (0644)}.
The file is reproducible (fixed owner, mtime of the binary, sorted)."""
import gzip
import io
import os
import sys
import tarfile

TOP = "rac-rs-launcher"


def add(tar, name, data, mode, mtime, is_dir=False):
    info = tarfile.TarInfo(name)
    info.mode = mode
    info.mtime = mtime
    info.uid = info.gid = 0
    info.uname = info.gname = "root"
    if is_dir:
        info.type = tarfile.DIRTYPE
        tar.addfile(info)
    else:
        info.size = len(data)
        tar.addfile(info, io.BytesIO(data))


def main(argv):
    if len(argv) != 5:
        print(__doc__)
        return 2
    binary, readme, icon, out = argv[1:]
    mtime = int(os.path.getmtime(binary))
    raw = open(binary, "rb").read()
    if raw[:4] != b"\x7fELF":
        print("not a Linux program:", binary)
        return 1
    with open(out, "wb") as f:
        # gzip with mtime 0 so the same input gives the same file
        with gzip.GzipFile(filename="", mode="wb", fileobj=f, mtime=0, compresslevel=9) as gz:
            with tarfile.open(fileobj=gz, mode="w", format=tarfile.GNU_FORMAT) as tar:
                add(tar, TOP, None, 0o755, mtime, is_dir=True)
                add(tar, TOP + "/rac-rs-launcher", raw, 0o755, mtime)
                add(tar, TOP + "/README-first-steps.txt", open(readme, "rb").read(), 0o644, mtime)
                licence = os.path.join(os.path.dirname(__file__), "..", "launcher", "OFL-NotoSansJP.txt")
                add(tar, TOP + "/OFL-NotoSansJP.txt", open(licence, "rb").read(), 0o644, mtime)
                add(tar, TOP + "/rac-rs-launcher.png", open(icon, "rb").read(), 0o644, mtime)
    print("wrote", out, os.path.getsize(out), "bytes")
    return 0


if __name__ == "__main__":
    sys.exit(main(sys.argv))
