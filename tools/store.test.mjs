import assert from 'node:assert/strict';
import test from 'node:test';
import { checkTag, readEntry, readIndex, readManifest, updateIndex } from './store.mjs';
import { unzip, zip } from './zip.mjs';

const manifest = (more) => ({ name: 'box', publisher: 'acme', displayName: 'Box', description: 'A box.', version: '1.9.0', icon: 'icon.png', main: 'extension.wasm', engines: { blank: '^1.53.0' }, ...more });
const pack = (more) => zip(new Map([['package.json', Buffer.from(JSON.stringify(manifest(more)))], ['extension.wasm', Buffer.from('\0asm')]]));
const entry = (more) => readEntry(pack(more), '2026-01-31T00:00:00Z');
const EMPTY = { version: 1, extensions: [] };

test('a package gives back its files, and the same files give the same bytes', () => {
  const files = new Map([['b/ü.txt', Buffer.from('text')], ['a', Buffer.alloc(0)]]);
  assert.deepEqual(unzip(zip(files)), new Map([...files].reverse()));
  assert.deepEqual(zip(files), zip(new Map([...files].reverse())));
});

test('an entry replaces the one of its extension and no other, and the list stays sorted', () => {
  const both = updateIndex(updateIndex(EMPTY, entry({ name: 'chest' })), entry());
  assert.deepEqual(both.extensions.map((one) => one.id), ['acme.box', 'acme.chest']);
  const newer = updateIndex(both, entry({ version: '1.10.0' }));
  assert.deepEqual(newer.extensions.map((one) => one.version), ['1.10.0', '1.9.0']);
  assert.deepEqual(newer.extensions[1], both.extensions[1]);
});

test('the same package twice changes nothing, and an older version does not come back', () => {
  const once = updateIndex(EMPTY, entry({ version: '1.10.0' }));
  assert.deepEqual(updateIndex(once, entry({ version: '1.10.0' })), once);
  assert.deepEqual(updateIndex(once, entry()), once);
});

test('a manifest that the store cannot serve is refused', () => {
  for (const wrong of [{ name: 'Box' }, { publisher: undefined }, { version: '1.0' }, { version: '1.0.0-beta' }, { main: 'code.wasm' }, { engines: {} }, { icon: undefined }]) {
    assert.throws(() => readManifest(JSON.stringify(manifest(wrong))), /package\.json/, JSON.stringify(wrong));
  }
});

test('a tag names a folder of extensions/ at its present version', () => {
  for (const tag of ['blank.hello', 'blank.hello-0.0.0', 'blank.nothing-1.0.0', 'hello-1.0.0', '../x.y-1.0.0']) assert.throws(() => checkTag(tag), /the tag/, tag);
});

test('an index that was edited by hand is refused', () => {
  const text = `${JSON.stringify(updateIndex(EMPTY, entry()), null, 2)}\n`;
  assert.equal(readIndex(text).extensions.length, 1);
  assert.throws(() => readIndex(text.trim()));
  assert.throws(() => readIndex(text.replace('"version": 1,', '"version": 2,')));
});
