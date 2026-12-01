"""Tiny pure-Python PNG read/write (8-bit RGBA/RGB/grey+alpha, non-interlaced). No dependencies."""
import struct, zlib

def read(path):
    data = open(path, 'rb').read()
    assert data[:8] == b'\x89PNG\r\n\x1a\n', 'not a PNG'
    pos, idat = 8, b''
    while pos < len(data):
        ln, = struct.unpack('>I', data[pos:pos+4]); typ = data[pos+4:pos+8]
        body = data[pos+8:pos+8+ln]; pos += 12 + ln
        if typ == b'IHDR':
            w, h, bd, ct, _, _, il = struct.unpack('>IIBBBBB', body)
            assert bd == 8 and ct in (2, 4, 6) and il == 0, (bd, ct, il)
            bpp = {6: 4, 2: 3, 4: 2}[ct]
        elif typ == b'IDAT':
            idat += body
    raw = zlib.decompress(idat); stride = w * bpp
    out = bytearray(); prev = bytearray(stride); i = 0
    for _ in range(h):
        f = raw[i]; line = bytearray(raw[i+1:i+1+stride]); i += 1 + stride
        for x in range(stride):
            a = line[x-bpp] if x >= bpp else 0; b = prev[x]; c = prev[x-bpp] if x >= bpp else 0
            if f == 1: line[x] = (line[x] + a) & 255
            elif f == 2: line[x] = (line[x] + b) & 255
            elif f == 3: line[x] = (line[x] + ((a + b) >> 1)) & 255
            elif f == 4:
                p = a + b - c; pa, pb, pc = abs(p-a), abs(p-b), abs(p-c)
                pr = a if pa <= pb and pa <= pc else (b if pb <= pc else c)
                line[x] = (line[x] + pr) & 255
        out += line; prev = line
    if bpp == 3:
        rgba = bytearray()
        for k in range(0, len(out), 3): rgba += out[k:k+3] + b'\xff'
        out = rgba
    elif bpp == 2:  # grey + alpha
        rgba = bytearray()
        for k in range(0, len(out), 2): rgba += bytes((out[k], out[k], out[k], out[k+1]))
        out = rgba
    return w, h, out

def write(path, w, h, rgba, rgb=False):
    """Write RGBA pixels; rgb=True drops alpha (smaller file, for opaque backgrounds)."""
    if rgb:
        rows = []
        for y in range(h):
            row = rgba[y*w*4:(y+1)*w*4]
            rows.append(b'\x00' + bytes(b for k, b in enumerate(row) if k % 4 != 3))
        ct = 2
    else:
        rows = [b'\x00' + bytes(rgba[y*w*4:(y+1)*w*4]) for y in range(h)]
        ct = 6
    def chunk(t, b): return struct.pack('>I', len(b)) + t + b + struct.pack('>I', zlib.crc32(t + b) & 0xffffffff)
    png = b'\x89PNG\r\n\x1a\n' + chunk(b'IHDR', struct.pack('>IIBBBBB', w, h, 8, ct, 0, 0, 0))
    png += chunk(b'IDAT', zlib.compress(b''.join(rows), 9)) + chunk(b'IEND', b'')
    open(path, 'wb').write(png)
