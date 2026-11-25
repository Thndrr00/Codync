/**
 * A ZIP of whole files, stored without compression: a batch export hands the user one file to open, and the
 * artifacts are already small text. No dependency is involved, so the archive is written here the way the format
 * says: each file's local header and bytes, then the central directory and its end record.
 */

/** One file in the archive: `name` is its path inside the ZIP. */
export interface ZipEntry {
  name: string
  bytes: Uint8Array
}

const CRC_TABLE = (() => {
  const table = new Uint32Array(256)
  for (let n = 0; n < 256; n++) {
    let c = n
    for (let k = 0; k < 8; k++) c = c & 1 ? 0xedb88320 ^ (c >>> 1) : c >>> 1
    table[n] = c >>> 0
  }
  return table
})()

/** The CRC-32 the ZIP format stores for each file. */
export function crc32(bytes: Uint8Array): number {
  let crc = 0xffffffff
  for (const byte of bytes) crc = CRC_TABLE[(crc ^ byte) & 0xff] ^ (crc >>> 8)
  return (crc ^ 0xffffffff) >>> 0
}

/** The DOS date and time ZIP headers carry, from an epoch-ms time. */
function dosTime(at: number): { date: number; time: number } {
  const when = new Date(at)
  return {
    date: ((when.getFullYear() - 1980) << 9) | ((when.getMonth() + 1) << 5) | when.getDate(),
    time: (when.getHours() << 11) | (when.getMinutes() << 5) | Math.floor(when.getSeconds() / 2),
  }
}

/** A name safe inside the archive: path separators and control characters become `-`. */
export function zipName(name: string): string {
  return name.replace(/[/\\\x00-\x1f\x7f]/g, '-').replace(/^[. ]+|[. ]+$/g, '').slice(0, 180) || 'artifact'
}

/** The archive's bytes: every entry, then the central directory that names them. */
export function zipArchive(entries: ZipEntry[], at = Date.now()): Uint8Array<ArrayBuffer> {
  const encoder = new TextEncoder()
  const stamp = dosTime(at)
  const locals: Uint8Array[] = []
  const central: Uint8Array[] = []
  let offset = 0
  for (const entry of entries) {
    const name = encoder.encode(zipName(entry.name))
    const crc = crc32(entry.bytes)
    const local = new Uint8Array(30 + name.length)
    const view = new DataView(local.buffer)
    view.setUint32(0, 0x04034b50, true)
    view.setUint16(4, 20, true)
    view.setUint16(6, 0x0800, true)
    view.setUint16(8, 0, true)
    view.setUint16(10, stamp.time, true)
    view.setUint16(12, stamp.date, true)
    view.setUint32(14, crc, true)
    view.setUint32(18, entry.bytes.length, true)
    view.setUint32(22, entry.bytes.length, true)
    view.setUint16(26, name.length, true)
    view.setUint16(28, 0, true)
    local.set(name, 30)
    locals.push(local, entry.bytes)

    const header = new Uint8Array(46 + name.length)
    const centralView = new DataView(header.buffer)
    centralView.setUint32(0, 0x02014b50, true)
    centralView.setUint16(4, 20, true)
    centralView.setUint16(6, 20, true)
    centralView.setUint16(8, 0x0800, true)
    centralView.setUint16(10, 0, true)
    centralView.setUint16(12, stamp.time, true)
    centralView.setUint16(14, stamp.date, true)
    centralView.setUint32(16, crc, true)
    centralView.setUint32(20, entry.bytes.length, true)
    centralView.setUint32(24, entry.bytes.length, true)
    centralView.setUint16(28, name.length, true)
    centralView.setUint16(30, 0, true)
    centralView.setUint16(32, 0, true)
    centralView.setUint16(34, 0, true)
    centralView.setUint16(36, 0, true)
    centralView.setUint32(38, 0, true)
    centralView.setUint32(42, offset, true)
    header.set(name, 46)
    central.push(header)
    offset += local.length + entry.bytes.length
  }
  const directorySize = central.reduce((sum, part) => sum + part.length, 0)
  const end = new Uint8Array(22)
  const endView = new DataView(end.buffer)
  endView.setUint32(0, 0x06054b50, true)
  endView.setUint16(8, entries.length, true)
  endView.setUint16(10, entries.length, true)
  endView.setUint32(12, directorySize, true)
  endView.setUint32(16, offset, true)
  const size = offset + directorySize + end.length
  const archive = new Uint8Array(size)
  let at2 = 0
  for (const part of [...locals, ...central, end]) {
    archive.set(part, at2)
    at2 += part.length
  }
  return archive
}
