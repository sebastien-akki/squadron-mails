# Mails

The mails your sites send, caught by Mailpit, MailHog, MailCatcher, smtp4dev or Mailtrap, next to your agents: the project's Lando mailer, and the ones you set for a staging server or production.

## Use

- **Mails** in an agent's toolbar opens the panel, one tab per mailer of the project: **Local**, the Mailpit or MailHog of the project's Lando app found with `lando info`, then the mailers tied to the project in Extensions › Mails. The newest mail is open, its links first, then its attachments, under the list of the others grouped by day. Search with `to:`, `from:`, `subject:`, `is:unread` and words, or with the chips; **Watch** asks every 5 seconds; ↑ ↓, `/`, `U`, `R`, `T` and `H` work from the keyboard. **Delete all**, in ⋯, says how many mails go; a read-only mailer has none.
- **Attachments** are listed in the open mail with their type and size. **Download** saves one and shows it in its folder; **Open** also shows for the files Squadron opens (PDF, images, CSV, office documents…), not for an archive or a script. A paperclip marks the mails that have some, when the reader's list tells it.
- **Extensions › Mails**, in the header, holds the mailers of every project: reader, name (the tab's), environment, address, sign-in, read-only, whether agents may read it, and the projects it shows in. Production turns read-only on and agents off. A panel's **+** and **Edit** open it.
- Agents call `mails_list` and `mails_read`, with an optional `mailer`, to check that a mail went out and follow its link, and `mails_attachment` to save an attachment and get its path. A mailer closed to agents stays out of their reach, attachments included. Claude Code asks you first.

## Readers

| Reader | Read state | Search | Attachments |
| --- | --- | --- | --- |
| Mailpit | yes | its own syntax, on the server | yes; Mailpit itself converts text files (`text/csv`…) to UTF-8, other files come unchanged |
| MailHog | no | one address or word on the server, the rest in the extension | yes, taken out of the mail's source; a mail of more than about 2.5 MB does not open |
| MailCatcher | no | in the extension | yes, no paperclip in the list |
| smtp4dev | yes | one word on the server, the rest in the extension | yes, sizes are estimates until saved |
| Mailtrap | yes | one word on the server, the rest in the extension; needs an API token | yes, no paperclip in the list; written from Mailtrap's API documentation, not tried on a real account |

A picture shown in the HTML of a mail, such as a logo, is not listed as an attachment.

## Attachments on this computer

Attachments are saved in the extension's data folder, up to 200 MB each, each in a folder of its own so that two files of the same name never replace each other. Their names come from whoever sent the mail: paths, `..`, leading dots and invisible characters are taken out. Nothing is extracted or run.

A copy is emptied after 7 days, sooner when all of them pass 500 MB or 200 files, and when its mailer is removed. This happens when the extension starts and each time an attachment is saved. Squadron gives extensions no way to delete a file, so an empty file of the same name stays.

The folder is an ordinary one of your session: what you save there yourself, even from a mailer closed to agents, can be read by any program or agent you let read your files.

## What it asks Squadron for

- **Run `curl`**: to read the API of the mailers without a password and save their attachments, often local addresses (Lando, `localhost`) that the extension's own network access cannot reach. It runs with `-k`, without checking certificates, since Lando serves https with its own authority. Mailers with a password or a token go through Squadron instead, certificate checked.
- **Run `lando`**: `lando info` in the project's folder, to find its Mailpit or MailHog.
- **Read the projects**: to list them on the Extensions › Mails page and tie mailers to them.
- **Accounts "Mailer passwords and tokens"**: host, user, and password or token, kept in the system keyring. Squadron sends them only to that host, over https, as HTTP basic auth or as Mailtrap's bearer token; the extension and its pages never see them.

## Build

```sh
rustup target add wasm32-wasip2
cargo test
cargo build --release --target wasm32-wasip2
```

Then in Squadron: Settings › Extensions › Add an extension › A folder on this computer.
