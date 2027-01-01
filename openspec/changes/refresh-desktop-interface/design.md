## Decisions

Use the existing build constant in a shared header. Render the illustration locally and use semantic color tokens in both themes. Keep forms usable in short windows. Share one set of key fields across list widths to preserve inline editing. Use the existing get_api_key command for explicit reveal, discard the revealed value when details close, and reserve copy_to_clipboard for Copy.

Group filtered metadata by the exact stored app name. Keep unnamed entries together and last. Store only the view preference across sessions. Group expansion belongs to the current view. Keep the same key actions and inline editors in both views. Use transparent PNGs for the UI and derive desktop icon sizes with the Tauri CLI.

## Verification

Check setup, PIN and Windows Hello entry, populated and empty vaults, search, dialogs, responsive layouts and both themes with fake data. Verify the version and reveal/copy boundary in component tests.
