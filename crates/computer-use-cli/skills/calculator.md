# Calculator safe examples

Calculator is a safe local target because button presses are non-destructive and do not use the network.

Example:

```bash
computer-use open Calculator --json
computer-use snapshot --app Calculator -i --json
computer-use click @eN --json
computer-use press Enter --json
```

Use refs from the latest snapshot whenever possible.
