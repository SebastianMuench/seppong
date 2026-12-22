# Focused Gortex queries

Start diagnosis and implementation with `explore` using `operation: "task"` and `options: {"max_symbols": 3}`. Batch related symbol IDs in the one permitted focused follow-up, such as a `read` with `target.symbols`. For a narrow text search, set `options.path` and use `options.regexp: true` only when the query is a regular expression. Check `capabilities` when the exact fields are unknown.

Before changing a signature, call `change` with the proposed signatures in `source.changes`:

```json
{
  "operation": "verify",
  "source": {
    "changes": [
      {"symbol_id": "seppong/path/to/file.rs::Type.method", "new_signature": "fn method(&self, value: u32) -> bool"}
    ]
  },
  "output": {"compact": true}
}
```

Review reported callers and update them with the signature change. Follow the active Gortex freshness and edit instructions when verifying and applying changes.
