"""Symbol und Versionsangaben in ein fertiges Programm schreiben.
   python stamp.py <programm.exe> <symbol.ico> <version>"""
import ctypes
import struct
import sys
from ctypes import wintypes

exe, ico, version = sys.argv[1:4]
k = ctypes.WinDLL("kernel32", use_last_error=True)
k.BeginUpdateResourceW.restype = wintypes.HANDLE
k.BeginUpdateResourceW.argtypes = [wintypes.LPCWSTR, wintypes.BOOL]
k.UpdateResourceW.argtypes = [wintypes.HANDLE, ctypes.c_void_p, ctypes.c_void_p, wintypes.WORD, ctypes.c_char_p, wintypes.DWORD]
k.EndUpdateResourceW.argtypes = [wintypes.HANDLE, wintypes.BOOL]


def node(key, value=b"", text=False, kids=b""):
    """Ein Knoten der Versionsangaben: Länge, Wertlänge, Art, Name, Wert, Kinder; alles auf vier Byte gerückt."""
    pad = lambda b: b + bytes(-len(b) % 4)
    head = pad(struct.pack("<HHH", 0, len(value) // 2 if text else len(value), 1 if text else 0) + key.encode("utf-16le") + b"\0\0")
    body = head + (pad(value) if kids else value) + kids
    return struct.pack("<H", len(body)) + body[2:]


def join(nodes):
    out = b""
    for n in nodes:
        out += bytes(-len(out) % 4) + n
    return out


parts = ([int(p) for p in version.split(".")] + [0, 0, 0, 0])[:4]
hi, lo = parts[0] << 16 | parts[1], parts[2] << 16 | parts[3]
fixed = struct.pack("<13I", 0xFEEF04BD, 0x10000, hi, lo, hi, lo, 0x3F, 0, 0x40004, 1, 0, 0, 0)
words = {"FileDescription": "DeskKeeper", "ProductName": "DeskKeeper", "CompanyName": "DeskKeeper", "FileVersion": version, "ProductVersion": version, "InternalName": "DeskKeeper", "OriginalFilename": "DeskKeeper.exe"}
strings = join(node(n, (v + "\0").encode("utf-16le"), True) for n, v in words.items())
info = node("VS_VERSION_INFO", fixed, kids=join([
    node("StringFileInfo", kids=node("040704B0", kids=strings)),
    node("VarFileInfo", kids=node("Translation", struct.pack("<HH", 0x0407, 0x04B0))),
]))

data = open(ico, "rb").read()
n = struct.unpack_from("<H", data, 4)[0]
group, images = struct.pack("<HHH", 0, 1, n), []
for i in range(n):
    w, h, colors, zero, planes, bits, size, at = struct.unpack_from("<BBBBHHII", data, 6 + 16 * i)
    group += struct.pack("<BBBBHHIH", w, h, colors, zero, planes, bits, size, i + 1)
    images.append(data[at:at + size])

handle = k.BeginUpdateResourceW(exe, False)
if not handle:
    raise ctypes.WinError(ctypes.get_last_error())
put = [(3, i + 1, b) for i, b in enumerate(images)] + [(14, 1, group), (16, 1, info)]
for kind, name, b in put:
    if not k.UpdateResourceW(handle, kind, name, 0x0407 if kind == 16 else 0, b, len(b)):
        raise ctypes.WinError(ctypes.get_last_error())
if not k.EndUpdateResourceW(handle, False):
    raise ctypes.WinError(ctypes.get_last_error())
print(f"{exe}: {n} Symbole, Version {version}")
