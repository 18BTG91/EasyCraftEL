"""Extracts EasyEL toolbar icons from ECWLANG.DLL into assets/icons.bin.

Usage: python tools/extract_icons.py "EasyEL Demo/ECWLANG.DLL" assets/icons.bin

Output format, repeated: u16 name length, ASCII name (upper case, without the
24/32/48 size suffix), u8 width, u8 height, width*height*4 bytes RGBA.
"""
import io
import re
import struct
import sys

from PIL import Image


def resources(path):
    data = open(path, 'rb').read()
    pe = struct.unpack_from('<I', data, 0x3c)[0]
    sections = struct.unpack_from('<H', data, pe + 6)[0]
    optional_size = struct.unpack_from('<H', data, pe + 20)[0]
    optional = pe + 24
    magic = struct.unpack_from('<H', data, optional)[0]
    directories = optional + (96 if magic == 0x10b else 112)
    resource_rva = struct.unpack_from('<I', data, directories + 2 * 8)[0]
    table = []
    for index in range(sections):
        vsize, va, raw_size, raw = struct.unpack_from('<IIII', data, optional + optional_size + index * 40 + 8)
        table.append((va, max(vsize, raw_size), raw))

    def offset(rva):
        for va, size, raw in table:
            if va <= rva < va + size:
                return rva - va + raw
        raise ValueError(hex(rva))

    base = offset(resource_rva)

    def name(value):
        if value & 0x80000000:
            at = base + (value & 0x7fffffff)
            length = struct.unpack_from('<H', data, at)[0]
            return data[at + 2:at + 2 + 2 * length].decode('utf-16le')
        return value

    def entries(at):
        named, ids = struct.unpack_from('<HH', data, at + 12)
        for index in range(named + ids):
            key, child = struct.unpack_from('<II', data, at + 16 + 8 * index)
            yield name(key), child & 0x7fffffff

    found = {}
    for kind, types in entries(base):
        for key, languages in entries(base + types):
            for _, leaf in entries(base + languages):
                rva, size = struct.unpack_from('<II', data, base + leaf)
                found[(kind, key)] = data[offset(rva):offset(rva) + size]
                break
    return found


def group_image(found, group):
    """Builds a one-image .ico for the group's entry closest to 24 px and decodes it."""
    count = struct.unpack_from('<H', group, 4)[0]
    best = None
    for index in range(count):
        width, height, colours, _, planes, bits, size, icon_id = struct.unpack_from('<BBBBHHIH', group, 6 + 14 * index)
        width = width or 256
        score = (abs(width - 24), -bits)
        if best is None or score < best[0]:
            best = (score, (width, height, colours, planes, bits, icon_id))
    width, height, colours, planes, bits, icon_id = best[1]
    image = found.get((3, icon_id))
    if image is None:
        return None
    header = struct.pack('<HHH', 0, 1, 1) + struct.pack(
        '<BBBBHHII', width % 256, height % 256, colours, 0, planes, bits, len(image), 22)
    return Image.open(io.BytesIO(header + image)).convert('RGBA')


def main(dll, output):
    found = resources(dll)
    groups = {key: value for (kind, key), value in found.items() if kind == 14 and isinstance(key, str)}
    chosen = {}
    for key in groups:
        base = re.sub(r'(24|32|48)$', '', key.upper())
        # Prefer the explicit 24 px group, otherwise the unsuffixed one.
        rank = 0 if key.upper() == base + '24' else 1 if key.upper() == base else 2
        if base not in chosen or rank < chosen[base][0]:
            chosen[base] = (rank, key)
    with open(output, 'wb') as out:
        written = 0
        for base, (_, key) in sorted(chosen.items()):
            image = group_image(found, groups[key])
            if image is None or image.width > 255 or image.height > 255:
                continue
            encoded = base.encode('ascii')
            out.write(struct.pack('<H', len(encoded)) + encoded)
            out.write(struct.pack('<BB', image.width, image.height))
            out.write(image.tobytes())
            written += 1
    print(f'{written} icons written to {output}')


if __name__ == '__main__':
    main(*sys.argv[1:3])
