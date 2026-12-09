# Mails

The mails your sites send, caught by Mailpit, MailHog, MailCatcher, smtp4dev or Mailtrap, next to your agents: the project's Lando mailer, and the ones you set for a staging server or production.

## Use

- **Mails** in an agent's toolbar opens the panel, one tab per mailer of the project: **Local**, the Mailpit or MailHog of the project's Lando app found with `lando info`, then the mailers tied to the project in Extensions › Mails. The newest mail is open, its links first, under the list of the others grouped by day. Search with `to:`, `from:`, `subject:`, `is:unread` and words, or with the chips; **Watch** asks every 5 seconds; ↑ ↓, `/`, `U`, `R`, `T` and `H` work from the keyboard. **Delete all**, in ⋯, says how many mails go; a read-only mailer has none.
- **Extensions › Mails**, in the header, holds the mailers of every project: reader, name (the tab's), environment, address, sign-in, read-only, whether agents may read it, and the projects it shows in. Production turns read-only on and agents off. A panel's **+** and **Edit** open it.
- Agents call `mails_list` and `mails_read`, with an optional `mailer`, to check that a mail went out and follow its link. A mailer closed to agents stays out of their reach. Claude Code asks you first.

## Readers

| Reader | Read state | Search |
| --- | --- | --- |
| Mailpit | yes | its own syntax, on the server |
| MailHog | no | one address or word on the server, the rest in the extension |
| MailCatcher | no | in the extension |
| smtp4dev | yes | one word on the server, the rest in the extension |
| Mailtrap | yes | one word on the server, the rest in the extension; needs an API token |

## What it asks Squadron for

- **Run `curl`**: to read the API of the mailers without a password, often local addresses (Lando, `localhost`) that the extension's own network access cannot reach. It runs with `-k`, without checking certificates, since Lando serves https with its own authority. Mailers with a password or a token go through Squadron instead, certificate checked.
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
