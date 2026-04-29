# computer-use core guidance

Use `computer-use snapshot -i --json` before actions and prefer element refs like `@e1` over raw coordinates. Re-snapshot after every mutating action because refs expire. Ask the user before destructive, credential, purchase, system-settings, or externally visible send/publish actions.

Safe loop:

1. `computer-use apps --json`
2. `computer-use open <app> --json`
3. `computer-use snapshot --app <app> -i --json`
4. Use `click`, `focus`, `fill`, `type`, `press`, `scroll`, or `action` on refs.
5. Snapshot again before the next action.
