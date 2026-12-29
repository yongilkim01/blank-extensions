# blank extensions

The extensions that the blank app offers in its marketplace, and the Rust crate that they are written against.

| Path | What |
|---|---|
| `extensions/<publisher.name>/` | The source of one extension. [How to write one](extensions/README.md). |
| `sdk/blank-extension/` | The crate that an extension uses. |
| `index.json` | The list that blank reads. Only the release workflow writes it. |
| `tools/store.mjs` | Builds packages and updates `index.json`. |

## Publish a version

1. Raise `version` in the extension's `package.json`, and merge the change into `main`. The Check workflow builds every extension of a pull
   request.
2. Tag the merged commit with `publisher.name-version`, and push the tag:

   ```
   git tag blank.hello-1.0.1
   git push origin blank.hello-1.0.1
   ```

The Release workflow builds the package, makes a release with it, and updates `index.json`. It fails before it publishes anything when no folder
of `extensions/` has that id, or when `package.json` has another version.

- Push at most three tags at once. GitHub starts no workflow for a larger push.
- To repeat a run, use `gh workflow run release.yml --ref <tag>`. A version that is released is not built again, so its package never changes.
- Do not move or delete a tag. The addresses in `index.json` hold it. Correct a wrong version with a higher one.

## The package

A package is the file `<publisher.name-version>.bext`. It is a zip with these files at its top, and no folder around them:

- `package.json`, `README.md` and `extension.wasm`
- the pictures of the extension, in the subfolders they have in the source

blank unpacks it into the folder `<publisher.name-version>`. One package fits every operating system.

## index.json

blank reads `https://raw.githubusercontent.com/yongilkim01/blank-extensions/main/index.json`. GitHub serves it from a cache
for up to five minutes, so a new version can show that much later.

```json
{
  "version": 1,
  "extensions": [
    {
      "id": "blank.hello",
      "name": "hello",
      "publisher": "blank",
      "displayName": "Hello",
      "description": "Shows a message when blank starts.",
      "version": "1.0.0",
      "engines": {
        "blank": "^1.53.0"
      },
      "releasedAt": "2026-01-31T00:00:00Z",
      "iconUrl": "https://raw.githubusercontent.com/yongilkim01/blank-extensions/blank.hello-1.0.0/extensions/blank.hello/icon.png",
      "readmeUrl": "https://raw.githubusercontent.com/yongilkim01/blank-extensions/blank.hello-1.0.0/extensions/blank.hello/README.md",
      "downloadUrl": "https://github.com/yongilkim01/blank-extensions/releases/download/blank.hello-1.0.0/blank.hello-1.0.0.bext",
      "size": 12345,
      "sha256": "0000000000000000000000000000000000000000000000000000000000000000"
    }
  ]
}
```

| Field | What |
|---|---|
| `version` (top) | The version of this format. It rises when a reader of the old format could not read the new one. A new field alone does not raise it. |
| `extensions` | One entry for each extension, at its latest version, sorted by `id`. |
| `id` | `publisher.name`. |
| `name`, `publisher`, `displayName`, `description`, `version`, `engines.blank` | As in the extension's `package.json`. `version` is always three numbers. |
| `releasedAt` | When the version was released, in UTC. |
| `iconUrl`, `readmeUrl` | The icon and the README of this version. |
| `downloadUrl` | The package. |
| `size` | The size of the package in bytes. |
| `sha256` | The SHA-256 of the package, in lower-case hex. |

No field is ever missing.
