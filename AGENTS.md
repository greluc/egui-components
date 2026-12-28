# egui-components working rules

Read [the contribution guide](CONTRIBUTING.md) and [component contract](docs/components.md).
Use English and small, focused modules. Follow the current [Google Rust Style Guide](https://google.github.io/styleguide/rustguide.html)
except Chromium-only rules. Obtain explicit owner approval for each deviation and record it in an ADR.

- Start with a failing public API test, implement the smallest useful component and run the complete checks.
- Use semantic roles and logical points. Accept the host's localised copy and theme. Keep state, commands,
  rendering backends, assets, network calls and persistence in the application.
- Use stable caller identities, keyboard tests and AccessKit assertions for interactive widgets.
  Confirm long copy, scaling, both colour schemes and disabled states where applicable.
- Change the egui version only with an explicit compatibility review and a tested consumer.
- Sign commits with Git sign-off and a message file. Preserve contributor work. Obtain explicit
  approval for remote changes and releases. Keep release preparation separate from publication.

On the owner's PC use PowerShell 7 or later. Codex worktrees belong under
`D:\Coding\Agents\Worktrees\codex\egui-components\<name>` and scratch files under
`D:\Coding\Agents\Temp\codex\<task>`. Keep the main checkout clean.
