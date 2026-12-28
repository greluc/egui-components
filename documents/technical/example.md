# Draft preview interface

This reference describes the local review form in web/index.html. A maintainer can verify the preview without a server or a saved draft.

## Architecture

The form owns the current values. The script in gallery.js checks the title and writes text into a native dialogue. Closing the dialogue leaves the form available for further edits.

## Interface contract

| Input | Rule | Visible result |
| --- | --- | --- |
| Title | Required | Blank text returns focus to the field. |
| Audience | One choice | The preview names the selected group. |
| Note | Optional | The preview preserves line breaks. |

## Verification

Enter a title with spaces only and choose Preview draft. Check that the title receives focus. Supply a title, open the preview again and press Escape. Verify that the edited title remains in the form.

### Revision record

Revision 1 covers the browser preview. A change to validation requires a new check in both languages and an update to this contract.
