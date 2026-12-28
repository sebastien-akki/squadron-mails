## 0.3.0 · 2026-12-28

- An open mail lists its attachments with their type and size. Download saves one and shows it in its folder; Open shows for PDFs, images, CSV and office documents.
- A paperclip marks the mails that have attachments, with Mailpit, MailHog and smtp4dev.
- `mails_read` lists the attachments, and the new `mails_attachment` saves one and gives agents its path. A mailer closed to agents keeps its attachments closed too.
- Works with Mailpit, MailHog, MailCatcher, smtp4dev and Mailtrap, with or without a password. The README gives each reader's limits.
- Saved copies are emptied after 7 days, sooner when they pass 500 MB or 200 files.
- A mail deleted from its reader is reported as gone, no longer as a wrong address or an empty mail.

## 0.2.2 · 2026-12-11

- Built with the extension library Squadron publishes, with nothing changed in what you see.

## 0.2.1 · 2026-12-09

- The extension's messages come in Squadron's language from the first one, as Squadron gives it, and follow it when you change it.
- Needs Squadron 0.86.0.

## 0.2.0 · 2026-12-09

- Several mailers per project, one tab each in the panel: the project's Lando Mailpit or MailHog as Local, then those you add for a staging server or production.
- Mailpit, MailHog, MailCatcher, smtp4dev and Mailtrap.
- Extensions › Mails, in the header, holds the mailers of every project and the projects each one shows in. A panel's + and Edit open it. It replaces the Mailpit address setting.
- Passwords and Mailtrap tokens stay in the system keyring; Squadron sends them to their host only.
- Production mailers are read-only and closed to agents by default, with a PROD tag in the panel.
- New panel: the newest mail open with its links first, the other mails grouped by day above it, search chips, a status bar, Watch every 5 seconds and the keyboard.
- Links in a mail open in your browser.
- Delete all says how many mails go, the whole mailbox's, also during a search.
- When a mailer does not answer, the last list stays dimmed and a guide says what to check.
- `mails_list` and `mails_read` take a `mailer`.
- The panel and its messages follow Squadron's language, also when you change it (from Squadron 0.86).
- Needs Squadron 0.81.0.

## 0.1.0 · 2026-11-24

- First version: the mails caught by the project's Mailpit in a panel, with search, text, links and HTML.
- Agents can find and read them with `mails_list` and `mails_read`.
