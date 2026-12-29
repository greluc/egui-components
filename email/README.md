# Email signature

Open [the default dark signature](signature.html) or [the light edition](signature-light.html) and copy the rendered three lines into the signature editor. Keep the name, brand and address as selectable text. For plain-text messages and clients that strip styling use [the text version](signature.txt). Check the new-message and reply settings separately in [Gmail](https://support.google.com/mail/answer/8395?hl=en) or [Outlook](https://support.microsoft.com/en-gb/office/create-and-add-an-email-signature-in-outlook-776d9006-abdf-444e-b5b7-c01c967dcb23).

The signature is language-neutral. Keep greetings in the message, for example “Viele Grüße” or “Kind regards”. Use the approved sender name and full email address. Add a role, phone number or legal information only if supplied and required by the sender.

## Delivery check

Each edition uses a fixed, opaque background and an underlined link. Edit the [plain text](signature.txt) and run [the token exporter](../tokens/README.md#maintain-the-exports) to keep both versions in sync. Keep the three lines in one block. This keeps foreground and background [paired](https://www.w3.org/WAI/WCAG22/Techniques/failures/F24). The client may transform both or discard styling. Respect forced colours. System fallbacks avoid remote font requests, images and trackers. The signature depends on no scripts, embedded web fonts or external stylesheets. [Gmail documents its supported CSS](https://developers.google.com/workspace/gmail/design/css).

Before deployment, inspect a received message and quoted reply in light, dark, increased contrast and plain text. Check the recipient, address, link, wrapping and reading order at narrow widths and enlarged text. Record each client and version. Browser rendering alone cannot establish mail delivery behaviour.
