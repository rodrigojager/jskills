"""Send the user-approved items of an inventory to the system trash, one by one. Every removal can be undone.

Usage:
  python -I recycle.py --inventory inventory.json --approve PATH [PATH ...] [--dry-run]

Refuses, per item: anything not in the inventory; anything not named in --approve; a BLOCK verdict; an item whose
modification time changed since the inventory (run the inventory again for it).

Where items go: the Recycle Bin on Windows, the Trash on macOS, the freedesktop.org trash on Linux and other
systems (through `gio trash` when it is installed). A link (symlink or junction) is removed as a link, never by
going into its target. An item that cannot be sent to the trash is refused, including one the Windows Recycle Bin
cannot hold (Windows would delete it for good). This script never deletes permanently.

Python 3.8+, standard library only.
"""
import argparse
import datetime
import json
import os
import shutil
import subprocess
import sys
import urllib.parse

HOME = os.path.expanduser("~")
# The path travels in an environment variable, so that no quoting of it can go wrong inside the command.
ITEM_VARIABLE = "SAFE_CLEANUP_ITEM"
SIZE_VARIABLE = "SAFE_CLEANUP_BYTES"
# Windows deletes for good, without asking, an item its Recycle Bin cannot hold. The first lines refuse that case:
# a location with no Recycle Bin, a drive whose bin is turned off, an item larger than the bin.
WINDOWS_COMMAND = r"""
$ErrorActionPreference = 'Stop'
$item = $env:SAFE_CLEANUP_ITEM
try { $volume = (Get-Volume -FilePath $item).UniqueId } catch { throw 'this location has no Recycle Bin' }
$volume = ($volume -replace '^\\\\\?\\Volume', '') -replace '\\$', ''
$bin = Get-ItemProperty -Path "HKCU:\Software\Microsoft\Windows\CurrentVersion\Explorer\BitBucket\Volume\$volume" -ErrorAction SilentlyContinue
if ($bin -and $bin.NukeOnDelete -eq 1) { throw 'the Recycle Bin is turned off for this drive' }
if ($bin -and $bin.MaxCapacity -and ([double]$env:SAFE_CLEANUP_BYTES -gt ([double]$bin.MaxCapacity * 1MB))) { throw 'the item is larger than the Recycle Bin of this drive' }
Add-Type -AssemblyName Microsoft.VisualBasic
if (Test-Path -LiteralPath $item -PathType Container) {
    [Microsoft.VisualBasic.FileIO.FileSystem]::DeleteDirectory($item, 'OnlyErrorDialogs', 'SendToRecycleBin')
} else {
    [Microsoft.VisualBasic.FileIO.FileSystem]::DeleteFile($item, 'OnlyErrorDialogs', 'SendToRecycleBin')
}
"""
MACOS_SCRIPT = (
    'set target to POSIX file (system attribute "SAFE_CLEANUP_ITEM") as alias',
    'tell application "Finder" to delete target',
)


def key(path):
    return os.path.normcase(os.path.abspath(path))


def is_link(path):
    return os.path.islink(path) or (hasattr(os.path, "isjunction") and os.path.isjunction(path))


def remove_link(path):
    """Remove the link itself. Neither call goes into the target: rmdir fails on a real folder that has content."""
    try:
        os.unlink(path)
    except OSError:
        os.rmdir(path)


def command(arguments, path, size=0):
    environment = {**os.environ, ITEM_VARIABLE: path, SIZE_VARIABLE: str(size)}
    result = subprocess.run(arguments, capture_output=True, text=True, encoding="utf-8", errors="replace", timeout=600, env=environment)
    return result.returncode, (result.stderr or result.stdout).strip()


def free_name(folders, name):
    """A name that is free in every one of the folders, the second with the given suffix."""
    candidate, number = name, 1
    while any(os.path.lexists(os.path.join(folder, candidate + suffix)) for folder, suffix in folders):
        number += 1
        candidate = f"{name}.{number}"
    return candidate


def trash_windows(path, size):
    code, output = command(["powershell", "-NoProfile", "-NonInteractive", "-Command", WINDOWS_COMMAND], path, size)
    if code != 0 or os.path.lexists(path):
        raise RuntimeError(output.splitlines()[0] if output else "the Recycle Bin refused the item")


def trash_macos(path):
    arguments = ["osascript"]
    for line in MACOS_SCRIPT:
        arguments += ["-e", line]
    code, output = command(arguments, path)
    if code == 0 and not os.path.lexists(path):
        return
    # Finder is not reachable from every session (a remote shell, a missing permission). The user's own Trash
    # folder takes the item when it is on the same volume, where a move is a rename and copies nothing.
    trash = os.path.join(HOME, ".Trash")
    if not os.path.isdir(trash) or os.stat(trash).st_dev != os.lstat(path).st_dev:
        raise RuntimeError(f"Finder refused ({output.splitlines()[0] if output else 'no reason given'}) and the item is not on the volume of the home Trash")
    os.rename(path, os.path.join(trash, free_name([(trash, "")], os.path.basename(path))))


def volume_root(path):
    """The top folder of the volume that holds the item."""
    device = os.lstat(path).st_dev
    current = os.path.dirname(os.path.abspath(path))
    while True:
        parent = os.path.dirname(current)
        if parent == current or os.stat(parent).st_dev != device:
            return current
        current = parent


def existing_ancestor(path):
    while not os.path.isdir(path):
        path = os.path.dirname(path)
    return path


def trash_freedesktop(path):
    """The freedesktop.org trash: the home trash for items on its volume, else the trash folder of the item's volume."""
    if shutil.which("gio"):
        code, _ = command(["gio", "trash", "--", path], path)
        if code == 0 and not os.path.lexists(path):
            return
    data = os.environ.get("XDG_DATA_HOME") or os.path.join(HOME, ".local", "share")
    if os.stat(existing_ancestor(data)).st_dev == os.lstat(path).st_dev:
        trash, recorded = os.path.join(data, "Trash"), os.path.abspath(path)
    else:
        top = volume_root(path)
        trash, recorded = os.path.join(top, f".Trash-{os.getuid()}"), os.path.relpath(os.path.abspath(path), top)
    files, info = os.path.join(trash, "files"), os.path.join(trash, "info")
    os.makedirs(files, mode=0o700, exist_ok=True)
    os.makedirs(info, mode=0o700, exist_ok=True)
    name = free_name([(files, ""), (info, ".trashinfo")], os.path.basename(path))
    record = os.path.join(info, name + ".trashinfo")
    with open(record, "x", encoding="utf-8") as handle:  # created first and exclusively: it reserves the name
        handle.write(f"[Trash Info]\nPath={urllib.parse.quote(recorded)}\nDeletionDate={datetime.datetime.now():%Y-%m-%dT%H:%M:%S}\n")
    try:
        os.rename(path, os.path.join(files, name))
    except OSError:
        os.remove(record)
        raise


def trash(path, size):
    if os.name == "nt":
        trash_windows(path, size)
    elif sys.platform == "darwin":
        trash_macos(path)
    else:
        trash_freedesktop(path)


def main():
    parser = argparse.ArgumentParser(description="Send the approved items of an inventory to the system trash.")
    parser.add_argument("--inventory", required=True, help="the file written by inventory.py --out")
    parser.add_argument("--approve", nargs="+", required=True, metavar="PATH", help="the exact paths the user approved")
    parser.add_argument("--dry-run", action="store_true", help="show what would happen and remove nothing")
    args = parser.parse_args()
    sys.stdout.reconfigure(encoding="utf-8")

    with open(args.inventory, encoding="utf-8") as handle:
        known = {key(item["path"]): item for item in json.load(handle)["items"]}
    done = refused = 0
    for raw in args.approve:
        full = os.path.abspath(raw)
        item = known.get(key(full))
        if item is None:
            print(f"REFUSED  {full}  (not in the inventory)")
            refused += 1
        elif item["verdict"] == "BLOCK":
            print(f"REFUSED  {full}  (verdict BLOCK: {'; '.join(item['reasons'])})")
            refused += 1
        elif not os.path.lexists(full):
            print(f"SKIPPED  {full}  (already gone)")
        elif abs(os.lstat(full).st_mtime - float(item["mtime"])) > 2:
            print(f"REFUSED  {full}  (changed since the inventory)")
            refused += 1
        elif args.dry_run:
            print(f"WOULD    {full}")
        else:
            try:
                if is_link(full):
                    target = os.path.realpath(full)
                    remove_link(full)
                    print(f"UNLINKED {full}  (target kept: {target})")
                else:
                    trash(full, item.get("bytes", 0))
                    print(f"RECYCLED {full}")
                done += 1
            except Exception as error:  # whatever the system reports, the item stays and the reason is shown
                print(f"REFUSED  {full}  (could not be sent to the trash: {error})")
                refused += 1
    print(f"summary: {done} removed, {refused} refused")
    return 1 if refused else 0


if __name__ == "__main__":
    sys.exit(main())
