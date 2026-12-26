"""Regenerate times.zip with Python's standard library. Cargo needs only the fixture."""
from pathlib import Path
from struct import pack
from zipfile import ZipFile, ZipInfo

output = Path(__file__).with_name("times.zip")


def ut(seconds):
    return pack("<HHBi", 0x5455, 5, 1, seconds)


def nt(ticks):
    return pack("<HHIHHQQQ", 0x000A, 32, 0, 1, 24, ticks, 0, 0)


with ZipFile(output, "w") as archive:
    def add(name, extra=b"", data=b""):
        info = ZipInfo(name, (2026, 12, 23, 16, 42, 38))
        info.create_system = 3
        info.external_attr = (0o40755 if name.endswith("/") else 0o100644) << 16
        info.extra = extra
        archive.writestr(info, data)

    add("dir/", ut(1700000001))
    add("dir/空.txt", ut(1700000003))
    add("dos", data=b"local")
    add("ntfs", ut(100) + nt(133444736051234567), b"ntfs")
    add("fallback", nt(0) + ut(1700000007))
    add("overflow", nt(2**64 - 1) + ut(1700000009))
    add("local", ut(1700000011))
    add("invalid", data=b"no date")

# Hide UT in the central directory only. Zero both DOS dates of the final entry.
data = bytearray(output.read_bytes())
central = data.index(b"PK\x01\x02")
pos = data.index(ut(1700000011), central)
data[pos:pos+2] = b"xx"
for sig, offset in [(b"PK\x03\x04", 10), (b"PK\x01\x02", 12)]:
    pos = data.rindex(sig) + offset
    data[pos:pos+4] = bytes(4)
output.write_bytes(data)
