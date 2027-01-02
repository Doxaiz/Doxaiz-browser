#!/usr/bin/env node
// Render Doxaiz's app-icon master in the formats used by each platform.
// Requires `sharp@0.35.6` (npm install --prefix /tmp/doxaiz-icon-tool sharp@0.35.6); then run
// with NODE_PATH=/tmp/doxaiz-icon-tool/node_modules node tools/render-doxaiz-icons.mjs.
import { readFile, writeFile } from "node:fs/promises";
import { createRequire } from "node:module";
import { fileURLToPath } from "node:url";
import path from "node:path";

const require = createRequire(import.meta.url);
const sharp = require("sharp");
const root = path.resolve(path.dirname(fileURLToPath(import.meta.url)), "..");
const master = await readFile(path.join(root, "packaging/icons/doxaiz-1024.png"));
const png = async (size) => sharp(master).resize(size, size).png({ compressionLevel: 9 }).toBuffer();
const write = async (file, data) => writeFile(path.join(root, file), data);

// Settings → About (also the in-app ProductMark) and the Linux launcher.
await write("crates/ui/web/src/assets/icon.png", await png(128));
await write("packaging/linux/doxaiz.png", await png(512));

// A Windows ICO directory whose images are PNG-backed (Vista and later).
const icoSizes = [16, 24, 32, 48, 64, 128, 256];
const icoImages = await Promise.all(icoSizes.map(png));
let offset = 6 + 16 * icoSizes.length;
const entries = icoImages.map((image, i) => {
  const size = icoSizes[i];
  const entry = Buffer.alloc(16);
  entry.writeUInt8(size === 256 ? 0 : size, 0);
  entry.writeUInt8(size === 256 ? 0 : size, 1);
  entry.writeUInt16LE(1, 4); // planes
  entry.writeUInt16LE(32, 6); // bits per pixel
  entry.writeUInt32LE(image.length, 8);
  entry.writeUInt32LE(offset, 12);
  offset += image.length;
  return entry;
});
const icoHeader = Buffer.alloc(6);
icoHeader.writeUInt16LE(1, 2);
icoHeader.writeUInt16LE(icoSizes.length, 4);
await write("packaging/windows/doxaiz.ico", Buffer.concat([icoHeader, ...entries, ...icoImages]));

// Apple's PNG-backed ICNS chunks, from 16 px through the 1024 px source.
const icnsSizes = [
  [16, "icp4"], [32, "icp5"], [64, "icp6"], [128, "ic07"],
  [256, "ic08"], [512, "ic09"], [1024, "ic10"],
];
const chunks = await Promise.all(icnsSizes.map(async ([size, type]) => {
  const image = await png(size);
  const header = Buffer.alloc(8);
  header.write(type, 0, 4, "ascii");
  header.writeUInt32BE(image.length + 8, 4);
  return Buffer.concat([header, image]);
}));
const body = Buffer.concat(chunks);
const icnsHeader = Buffer.alloc(8);
icnsHeader.write("icns", 0, 4, "ascii");
icnsHeader.writeUInt32BE(body.length + 8, 4);
await write("crates/app/resources/mac/doxaiz.icns", Buffer.concat([icnsHeader, body]));
