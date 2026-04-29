# TextEdit safe examples

TextEdit is suitable for local, non-networked smoke tests. Prefer a new empty document and avoid saving unless the user explicitly asks.

Example:

```bash
computer-use open TextEdit --json
computer-use snapshot --app TextEdit -i --json
computer-use focus @eN --json
computer-use keyboard type "computer-use safe smoke" --json
computer-use snapshot --app TextEdit --json
```

Do not close or discard a user's existing document without confirmation.
