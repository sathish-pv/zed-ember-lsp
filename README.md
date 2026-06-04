# zed-ember-lsp
## Ember.js LSP Support for Zed editor

A Zed editor extension providing language support for Ember.js/Glimmer projects.

## Features

- **Syntax highlighting** for `.hbs`, `.gts`, `.gjs` files
- **Language server** support with automatic project detection:
  - **Glint v2** (projects with `@glint/tsserver-plugin` or `@glint/ember-tsc`): uses `typescript-language-server` with the Glint tsserver plugin
  - **Glint v1** (projects with `"glint"` in tsconfig.json): uses `glint-language-server` directly

## Supported File Types

| Extension | Language |
|-----------|----------|
| `.hbs`, `.handlebars` | Handlebars |
| `.gts` | Glimmer (TypeScript) |
| `.gjs` | Glimmer (JavaScript) |

## Requirements

### Glint v2 (recommended)

```bash
npm install -D @glint/tsserver-plugin typescript
npm install -g typescript-language-server
```

Your `tsconfig.json` should include a `"glint"` key.

### Glint v1

```bash
npm install -D @glint/core @glint/environment-ember-loose
```

## Tree-sitter Grammars

Grammars from:
- [ember-tooling/tree-sitter-glimmer](https://github.com/ember-tooling/tree-sitter-glimmer)
- [tree-sitter-glimmer-typescript](https://github.com/NullVoxPopuli/tree-sitter-glimmer-typescript)
- [tree-sitter-glimmer-javascript](https://github.com/NullVoxPopuli/tree-sitter-glimmer-javascript)

## License

MIT
