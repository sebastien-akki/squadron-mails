## 0.2.2 · 2026-12-11

- Construite avec la bibliothèque d’extensions que publie Squadron, sans rien changer à ce que vous voyez.

## 0.2.1 · 2026-12-09

- Les messages de l’extension arrivent dans la langue de Squadron dès le premier, telle que Squadron la donne, et la suivent quand vous la changez.
- Demande Squadron 0.86.0.

## 0.2.0 · 2026-12-09

- Plusieurs mailers par projet, un onglet chacun dans le panneau : le Mailpit ou le MailHog Lando du projet en Local, puis ceux que vous ajoutez pour une préprod ou la production.
- Mailpit, MailHog, MailCatcher, smtp4dev et Mailtrap.
- Extensions › Mails, dans l’en-tête, réunit les mailers de tous les projets et les projets où chacun s’affiche. Le + et Modifier d’un panneau l’ouvrent. Il remplace le réglage de l’adresse de Mailpit.
- Les mots de passe et les jetons Mailtrap restent dans le trousseau du système ; Squadron ne les envoie qu’à leur hôte.
- Les mailers de production sont en lecture seule et fermés aux agents par défaut, avec une étiquette PROD dans le panneau.
- Nouveau panneau : le dernier mail ouvert avec ses liens d’abord, les autres mails groupés par jour au-dessus, des puces de recherche, une barre d’état, la surveillance toutes les 5 secondes et le clavier.
- Les liens d’un mail s’ouvrent dans votre navigateur.
- Tout effacer dit combien de mails partent, ceux de toute la boîte, même pendant une recherche.
- Quand un mailer ne répond pas, la dernière liste reste grisée et un guide dit quoi vérifier.
- `mails_list` et `mails_read` prennent un `mailer`.
- Le panneau et ses messages suivent la langue de Squadron, même quand vous la changez (à partir de Squadron 0.86).
- Demande Squadron 0.81.0.

## 0.1.0 · 2026-11-24

- Première version : les mails attrapés par le Mailpit du projet dans un panneau, avec recherche, texte, liens et HTML.
- Les agents peuvent les retrouver et les lire avec `mails_list` et `mails_read`.
