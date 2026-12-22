# Translated Documentation

Translations of TrustLink docs live under `docs/i18n/<lang>/`, where `<lang>` is a two-letter [ISO 639-1](https://en.wikipedia.org/wiki/List_of_ISO_639_language_codes) code (e.g. `es` for Spanish).

Each translated file should:

- Mirror the filename of the English source it translates (e.g. `docs/quickstart.md` → `docs/i18n/es/quickstart.md`).
- Link back to the English original near the top, like this: *[Read this in English](../quickstart.md)*. Translated files are one folder deeper than this README, so their link starts with `../../` instead of `../` (see [`es/quickstart.md`](es/quickstart.md)).
- Be linked from the English original's "Translations" line.

## Available translations

| Document | Languages |
|---|---|
| [Quickstart](../quickstart.md) | [Español](es/quickstart.md) |
| [Glossary](../glossary.md) | [Español](es/glossary.md) |

To add a new language, create `docs/i18n/<lang>/` and translate the files you want covered — a full set isn't required to start.
