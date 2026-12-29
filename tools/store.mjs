// The store's tool. .github/workflows runs it, and it runs the same on your own computer:
//
//   node tools/store.mjs check-tag <publisher.name-version>          fails unless the tag names an extension at its present version
//   node tools/store.mjs package [<publisher.name> ...]              builds dist/<publisher.name-version>.bext, of every extension without a name
//   node tools/store.mjs index --released-at <time> <file.bext>      writes the package's entry into index.json
//   node tools/store.mjs index --check <file.bext> ...               checks index.json and the packages, and writes nothing
import { spawnSync } from 'node:child_process';
import { createHash } from 'node:crypto';
import fs from 'node:fs';
import os from 'node:os';
import path from 'node:path';
import { fileURLToPath } from 'node:url';
import { parseArgs } from 'node:util';
import { unzip, zip } from './zip.mjs';

const REPO = path.resolve(path.dirname(fileURLToPath(import.meta.url)), '..');
const REPOSITORY = 'yongilkim01/blank-extensions';
const INDEX = path.join(REPO, 'index.json');
const TARGET = 'wasm32-unknown-unknown';
const CODE = 'extension.wasm';
const PICTURE = /\.(png|jpe?g|gif|bmp|webp|ico)$/i;
const NAME = /^[a-z0-9][a-z0-9-]*$/;
const VERSION = /^(0|[1-9]\d*)\.(0|[1-9]\d*)\.(0|[1-9]\d*)$/;

/** Reads a package.json, and fails when it lacks something that the store or blank needs. */
export function readManifest(text) {
  const manifest = JSON.parse(text);
  const need = (holds, what) => {
    if (!holds) throw new Error(`package.json: ${what}`);
  };
  for (const field of ['name', 'publisher']) need(NAME.test(manifest[field] ?? ''), `"${field}" must be lower-case letters, digits and "-"`);
  for (const field of ['displayName', 'description', 'icon']) need(typeof manifest[field] === 'string' && manifest[field], `"${field}" is missing`);
  need(VERSION.test(manifest.version), '"version" must be three numbers, such as 1.0.0');
  need(manifest.main === CODE, `"main" must be "${CODE}"`);
  need(typeof manifest.engines?.blank === 'string' && manifest.engines.blank, '"engines.blank" is missing');
  return { ...manifest, id: `${manifest.publisher}.${manifest.name}` };
}

function readExtension(id) {
  const folder = path.join(REPO, 'extensions', id);
  const manifest = readManifest(fs.readFileSync(path.join(folder, 'package.json'), 'utf8'));
  if (manifest.id !== id) throw new Error(`extensions/${id} holds the extension ${manifest.id}`);
  return { folder, manifest };
}

/** The id that a tag names. */
export function checkTag(tag) {
  const [, id, version] = /^([a-z0-9-]+\.[a-z0-9-]+)-(\d+\.\d+\.\d+)$/.exec(tag) ?? [];
  if (!id) throw new Error(`the tag ${tag} is not publisher.name-version`);
  if (!fs.existsSync(path.join(REPO, 'extensions', id))) throw new Error(`the tag ${tag} names no folder of extensions/`);
  const { manifest } = readExtension(id);
  if (manifest.version !== version) throw new Error(`the tag ${tag} names version ${version}, and package.json has ${manifest.version}`);
  return id;
}

function buildCode(folder) {
  const cargoHome = process.env.CARGO_HOME ?? path.join(os.homedir(), '.cargo');
  // A panic message holds the path of its source file. These flags keep the builder's own folders out of the package.
  const flags = [`--remap-path-prefix=${cargoHome}=/cargo`, `--remap-path-prefix=${REPO}=/blank-extensions`];
  const built = spawnSync('cargo', ['build', '--locked', '--release', '--lib', '--target', TARGET, '--message-format=json-render-diagnostics'], {
    cwd: folder,
    env: { ...process.env, CARGO_ENCODED_RUSTFLAGS: flags.join('\x1f') },
    encoding: 'utf8',
    maxBuffer: 1 << 28,
    stdio: ['ignore', 'pipe', 'inherit'],
  });
  if (built.status !== 0) throw new Error(`${folder} did not build`);
  const made = built.stdout.split('\n').filter(Boolean).map((line) => JSON.parse(line)).filter((message) => message.target?.kind.includes('cdylib'));
  const file = made.flatMap((message) => message.filenames ?? []).find((name) => name.endsWith('.wasm'));
  if (!file) throw new Error(`${folder} is no "cdylib" library`);
  return fs.readFileSync(file);
}

/** Builds an extension's .bext: its package.json, README.md, pictures and code, at the top of the zip. */
function packageExtension(id) {
  const { folder, manifest } = readExtension(id);
  const shipped = fs.readdirSync(folder, { recursive: true }).map((file) => file.replaceAll('\\', '/'));
  const files = new Map(shipped.filter((file) => file === 'package.json' || file === 'README.md' || PICTURE.test(file)).map((file) => [file, fs.readFileSync(path.join(folder, file))]));
  for (const file of ['README.md', manifest.icon]) if (!files.has(file)) throw new Error(`extensions/${id} has no ${file}`);
  files.set(CODE, buildCode(folder));
  const target = path.join(REPO, 'dist', `${id}-${manifest.version}.bext`);
  fs.mkdirSync(path.dirname(target), { recursive: true });
  fs.writeFileSync(target, zip(files));
  return target;
}

/** The entry of index.json for a package. README.md of this repository describes its fields. */
export function readEntry(bytes, releasedAt) {
  const manifest = readManifest(unzip(bytes).get('package.json').toString('utf8'));
  const tag = `${manifest.id}-${manifest.version}`;
  const source = `https://raw.githubusercontent.com/${REPOSITORY}/${tag}/extensions/${manifest.id}`;
  return {
    id: manifest.id,
    name: manifest.name,
    publisher: manifest.publisher,
    displayName: manifest.displayName,
    description: manifest.description,
    version: manifest.version,
    engines: { blank: manifest.engines.blank },
    releasedAt,
    iconUrl: `${source}/${manifest.icon}`,
    readmeUrl: `${source}/README.md`,
    downloadUrl: `https://github.com/${REPOSITORY}/releases/download/${tag}/${tag}.bext`,
    size: bytes.length,
    sha256: createHash('sha256').update(bytes).digest('hex'),
  };
}

function isNewer(version, other) {
  const [a, b] = [version, other].map((text) => text.split('.').map(Number));
  const at = a.findIndex((number, index) => number !== b[index]);
  return at >= 0 && a[at] > b[at];
}

/** The index with `entry` in it, sorted by id. An index that already has a newer version of the extension stays as it is. */
export function updateIndex(index, entry) {
  const present = index.extensions.find((one) => one.id === entry.id);
  if (present && isNewer(present.version, entry.version)) return index;
  const others = index.extensions.filter((one) => one.id !== entry.id);
  return { ...index, extensions: [...others, entry].sort((a, b) => (a.id < b.id ? -1 : 1)) };
}

const writeText = (index) => `${JSON.stringify(index, null, 2)}\n`;

/** Reads the text of index.json, and fails when it is not as this tool writes it. */
export function readIndex(text) {
  const index = JSON.parse(text);
  if (index.version !== 1) throw new Error('index.json: "version" is not 1');
  const ids = index.extensions.map((one) => one.id);
  if (writeText(index) !== text || ids.some((id, at) => at > 0 && ids[at - 1] >= id)) throw new Error('index.json is not as tools/store.mjs writes it');
  return index;
}

function runIndex(files, { check, 'released-at': releasedAt }) {
  const index = readIndex(fs.readFileSync(INDEX, 'utf8'));
  if (check) {
    for (const file of files) console.log(writeText(readEntry(fs.readFileSync(file))));
    return;
  }
  if (files.length !== 1 || !/^\d{4}-\d\d-\d\dT\d\d:\d\d:\d\dZ$/.test(releasedAt)) throw new Error('index needs one package and --released-at 2026-01-31T00:00:00Z');
  fs.writeFileSync(INDEX, writeText(updateIndex(index, readEntry(fs.readFileSync(files[0]), releasedAt))));
}

function main() {
  const { values, positionals } = parseArgs({ allowPositionals: true, options: { check: { type: 'boolean' }, 'released-at': { type: 'string' } } });
  const [command, ...rest] = positionals;
  if (command === 'check-tag') {
    console.log(checkTag(rest[0] ?? ''));
  } else if (command === 'package') {
    const every = () => fs.readdirSync(path.join(REPO, 'extensions'), { withFileTypes: true }).filter((entry) => entry.isDirectory()).map((entry) => entry.name);
    for (const id of rest.length ? rest : every()) console.log(packageExtension(id));
  } else if (command === 'index') {
    runIndex(rest, values);
  } else {
    throw new Error('the commands are check-tag, package and index');
  }
}

if (process.argv[1] === fileURLToPath(import.meta.url)) {
  try {
    main();
  } catch (error) {
    console.error(`error: ${error.message}`);
    process.exitCode = 1;
  }
}
