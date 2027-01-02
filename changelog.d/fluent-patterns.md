### Changed

- Named Fluent catalogues reject cycles and patterns above 16 KiB after
  expanding references. Recheck translations with their corrections before
  switching catalogues. Use the source path, line and typed cause to report
  the affected message, term or attribute. Trusted anonymous application
  resources keep their existing loading policy.
