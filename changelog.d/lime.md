### Changed

- The greluc default pairs violet and lime with neutral grey workspaces
  across Flieder UI, web, email, print, drawings and presentations.
  Controls, focus and status messages use stronger colours. The web gallery
  highlights selector edges on violet. HTML slides use wider control and
  table edges in high contrast.
  `Theme::Violet` selects this default. Personal seeds and installed packs
  keep their colours. Retain the selected theme ID, start surface overrides
  from `profile.surfaces(mode)` and update any bundled copies of the brand
  palette. The token contract adds `brand.highlight`.
