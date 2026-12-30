### Changed

- Web pages detect touch through Rust and WebAssembly. Replace the standalone
  `web/input.js` and refresh offline exports. Existing Rust web applications
  can attach the workspace-only `flieder-web` adapter to their own module.
  When detection is unavailable, controls keep desktop sizes.
