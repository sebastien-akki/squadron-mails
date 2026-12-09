const { h, icon, brand } = ui
const { send, mine } = ui.sender()

const t = ui.texts({
  en: {
    loading: 'Loading…',
    hint: 'Mailers belong to Squadron, not to one project: tie each one to the projects whose Mails panel shows it, as a tab. A project’s Lando mailer needs nothing here.',
    foundItself: 'Found by itself',
    landoName: 'The Lando app of each project',
    landoLine: ['Its Mailpit or MailHog, found with ', ' when the project’s panel opens. It shows as the Local tab, nothing to set.'],
    landoAria: 'Look for the Lando app of each project',
    on: 'On',
    off: 'Off',
    mailersCap: 'Mailers',
    find: 'Find a mailer',
    project: 'Project',
    allProjects: 'All projects',
    newMailer: 'New mailer',
    noMatch: 'No mailer matches.',
    noProject: 'No project',
    noPassword: ' · no password',
    emptyTitle: 'No mailer yet',
    emptyHint: 'Add a Mailpit, MailHog, MailCatcher or smtp4dev on a server or on this computer, or a Mailtrap sandbox.',
    staging: 'Staging',
    readonlyMark: 'Read-only',
    readonlyTitle: 'Read-only: no Delete all in the panel',
    noAgents: 'No agents',
    noAgentsTitle: 'Agents cannot read its mails',
    deletedFlash: (name) => `${name} was deleted.`,
    back: 'All mailers',
    openedFrom: (p) => `Opened from ${p}`,
    reader: 'Reader',
    kinds: {
      mailpit: 'Read state and full search',
      mailhog: 'No read state',
      mailcatcher: 'No read state, searched here',
      smtp4dev: 'Read state, word search',
      mailtrap: 'Online sandbox, with an API token',
    },
    identity: 'Identity',
    name: 'Name',
    nameHint: 'The tab’s name in the project’s panel. Keep it short: Staging, Recette, Prod.',
    namePh: 'Staging',
    environment: 'Environment',
    envs: { local: 'Local', staging: 'Staging', production: 'Production' },
    envHelp: {
      local: 'On this computer, next to the project.',
      staging: 'A test server: its mails are test mails.',
      production: 'Real people’s mails: read-only and closed to agents unless you change it below.',
    },
    address: 'Address',
    webAddress: 'Web address',
    addressHint: 'As you open it in a browser, on this computer or on a server.',
    mailtrapHint: 'The sandbox’s address in your browser, https://mailtrap.io/sandboxes/…',
    access: 'Access',
    signIn: 'Sign-in',
    signInPwd: 'A user and password in front of the mailer (HTTP basic auth), common on servers.',
    signInNone: 'The mailer opens without a password.',
    none: 'None',
    userPwd: 'User and password',
    kept: ['Kept by Squadron in your system keyring and sent only to ', '. This page never sees it. The button opens Squadron’s form in Settings › Extensions › Mails: come back here after saving, the form waits for you.'],
    theHost: 'the mailer’s host',
    setPwd: 'Set the user and password…',
    token: 'API token',
    setToken: 'Set the API token…',
    change: 'Change…',
    httpsOnly: 'A password is only sent over https://. Use the mailer’s https address.',
    safety: 'Safety',
    readonly: 'Read-only',
    readonlyHint: 'No Delete all in the panel.',
    agents: 'Agents can read its mails',
    agentsHint: ['Through ', ' and ', '.'],
    agentsProd: ' Off by default in production.',
    projects: 'Projects',
    projectsHint: 'The mailer shows as a tab in their Mails panel.',
    noProjectYet: 'No project yet: the mailer shows in no panel.',
    addProject: 'Add a project…',
    addAll: (n) => `Add all ${n}`,
    noOther: 'No other project matches.',
    removeProject: (p) => `Remove ${p}`,
    archived: 'archived',
    deleteQ: (name) => `Delete ${name}?`,
    leaves: (names) => `It leaves the Mails panel of ${names}.`,
    tiedToNone: 'It is tied to no project.',
    keyringStays: ' Its password stays in Settings › Extensions › Mails until you remove it there.',
    deleteGroup: 'Delete this mailer',
    cancel: 'Cancel',
    delete: 'Delete',
    duplicate: 'Duplicate',
    test: 'Test the address',
    save: 'Save',
    asking: 'Asking…',
    setFirst: 'Set the user and password, or choose None.',
    setTokenFirst: 'Set the API token first.',
    savedIn: (names) => `Saved. It shows in ${names}.`,
    savedNowhere: 'Saved. Tie it to a project to see it in a panel.',
    accountSaved: (host) => `User and password saved in the keyring for ${host}.`,
    accountClosed: 'The account form closed without saving.',
  },
  fr: {
    loading: 'Chargement…',
    hint: 'Les mailers appartiennent à Squadron, pas à un projet : liez chacun aux projets dont le panneau Mails l’affiche, en onglet. Le mailer Lando d’un projet n’a besoin de rien ici.',
    foundItself: 'Trouvé tout seul',
    landoName: 'L’app Lando de chaque projet',
    landoLine: ['Son Mailpit ou son MailHog, trouvé avec ', ' à l’ouverture du panneau du projet. Il s’affiche dans l’onglet Local, rien à régler.'],
    landoAria: 'Chercher l’app Lando de chaque projet',
    on: 'Activé',
    off: 'Désactivé',
    mailersCap: 'Mailers',
    find: 'Trouver un mailer',
    project: 'Projet',
    allProjects: 'Tous les projets',
    newMailer: 'Nouveau mailer',
    noMatch: 'Aucun mailer ne correspond.',
    noProject: 'Aucun projet',
    noPassword: ' · sans mot de passe',
    emptyTitle: 'Aucun mailer pour l’instant',
    emptyHint: 'Ajoutez un Mailpit, MailHog, MailCatcher ou smtp4dev sur un serveur ou sur cet ordinateur, ou une sandbox Mailtrap.',
    staging: 'Préprod',
    readonlyMark: 'Lecture seule',
    readonlyTitle: 'Lecture seule : pas de Tout effacer dans le panneau',
    noAgents: 'Sans agents',
    noAgentsTitle: 'Les agents ne peuvent pas lire ses mails',
    deletedFlash: (name) => `${name} a été supprimé.`,
    back: 'Tous les mailers',
    openedFrom: (p) => `Ouvert depuis ${p}`,
    reader: 'Lecteur',
    kinds: {
      mailpit: 'État lu et recherche complète',
      mailhog: 'Sans état lu',
      mailcatcher: 'Sans état lu, recherche faite ici',
      smtp4dev: 'État lu, recherche par mot',
      mailtrap: 'Sandbox en ligne, avec un jeton d’API',
    },
    identity: 'Identité',
    name: 'Nom',
    nameHint: 'Le nom de l’onglet dans le panneau du projet. Faites court : Préprod, Recette, Prod.',
    namePh: 'Préprod',
    environment: 'Environnement',
    envs: { local: 'Local', staging: 'Préprod', production: 'Production' },
    envHelp: {
      local: 'Sur cet ordinateur, à côté du projet.',
      staging: 'Un serveur de test : ses mails sont des mails de test.',
      production: 'Des mails de vraies personnes : lecture seule et fermé aux agents, sauf si vous le changez plus bas.',
    },
    address: 'Adresse',
    webAddress: 'Adresse web',
    addressHint: 'Celle que vous ouvrez dans un navigateur, sur cet ordinateur ou sur un serveur.',
    mailtrapHint: 'L’adresse de la sandbox dans votre navigateur, https://mailtrap.io/sandboxes/…',
    access: 'Accès',
    signIn: 'Connexion',
    signInPwd: 'Un utilisateur et un mot de passe devant le mailer (authentification HTTP basique), courant sur les serveurs.',
    signInNone: 'Le mailer s’ouvre sans mot de passe.',
    none: 'Aucune',
    userPwd: 'Utilisateur et mot de passe',
    kept: ['Gardé par Squadron dans le trousseau du système et envoyé seulement à ', '. Cette page ne le voit jamais. Le bouton ouvre le formulaire de Squadron dans Réglages › Extensions › Mails : revenez ici après l’enregistrement, le formulaire vous attend.'],
    theHost: 'l’hôte du mailer',
    setPwd: 'Saisir l’utilisateur et le mot de passe…',
    token: 'Jeton d’API',
    setToken: 'Saisir le jeton d’API…',
    change: 'Changer…',
    httpsOnly: 'Un mot de passe n’est envoyé qu’en https:// : utilisez l’adresse https du mailer.',
    safety: 'Sécurité',
    readonly: 'Lecture seule',
    readonlyHint: 'Pas de Tout effacer dans le panneau.',
    agents: 'Les agents peuvent lire ses mails',
    agentsHint: ['Avec ', ' et ', '.'],
    agentsProd: ' Désactivé par défaut en production.',
    projects: 'Projets',
    projectsHint: 'Le mailer s’affiche en onglet dans leur panneau Mails.',
    noProjectYet: 'Aucun projet : le mailer ne s’affiche dans aucun panneau.',
    addProject: 'Ajouter un projet…',
    addAll: (n) => `Ajouter les ${n}`,
    noOther: 'Aucun autre projet ne correspond.',
    removeProject: (p) => `Retirer ${p}`,
    archived: 'archivé',
    deleteQ: (name) => `Supprimer ${name} ?`,
    leaves: (names) => `Il quitte le panneau Mails de ${names}.`,
    tiedToNone: 'Il n’est lié à aucun projet.',
    keyringStays: ' Son mot de passe reste dans Réglages › Extensions › Mails jusqu’à ce que vous l’y retiriez.',
    deleteGroup: 'Supprimer ce mailer',
    cancel: 'Annuler',
    delete: 'Supprimer',
    duplicate: 'Dupliquer',
    test: 'Tester l’adresse',
    save: 'Enregistrer',
    asking: 'Interrogation…',
    setFirst: 'Saisissez l’utilisateur et le mot de passe, ou choisissez Aucune.',
    setTokenFirst: 'Saisissez d’abord le jeton d’API.',
    savedIn: (names) => `Enregistré. Il s’affiche dans ${names}.`,
    savedNowhere: 'Enregistré. Liez-le à un projet pour le voir dans un panneau.',
    accountSaved: (host) => `Utilisateur et mot de passe enregistrés dans le trousseau pour ${host}.`,
    accountClosed: 'Le formulaire de compte s’est fermé sans enregistrer.',
  },
})

const KINDS = ['mailpit', 'mailhog', 'mailcatcher', 'smtp4dev', 'mailtrap']
const TILES = { mailpit: 'MP', mailhog: 'MH', mailcatcher: 'MC', smtp4dev: 'S4', mailtrap: 'MT', lando: 'L' }
const PLACEHOLDERS = { mailpit: 'http://localhost:8025', mailhog: 'http://localhost:8025', mailcatcher: 'http://localhost:1080', smtp4dev: 'http://localhost:5000', mailtrap: 'https://mailtrap.io/sandboxes/…' }

const pg = { data: null, q: '', pf: '', form: null, pq: '', popen: false, from: null, note: '', ok: false, error: '', busy: false, asking: false, flash: '' }

const hostOf = (url) => (String(url).match(/^https?:\/\/([^/:?#\s]+)/i) || [])[1]?.toLowerCase() || ''
const folder = (dir) => dir.replace(/[\\/][^\\/]*$/, '')
const base = (dir) => dir.split(/[\\/]/).pop()
const proj = (id) => pg.data.projects.find((p) => p.id === id) || { id, name: base(id), gone: true }
const pdot = (p) => h('span', { className: 'pdot', style: p.color ? `--p: ${p.color}` : null })
const tile = (k) => h('span', { className: 'tile', 'aria-hidden': 'true' }, TILES[k] || 'MP')
const names = (ids) => ids.map((id) => proj(id).name).join(', ')

const marks = (m) => [
  m.env === 'production' && h('span', { className: 'prod' }, 'PROD'),
  m.env === 'staging' && h('span', { className: 'envtag' }, t('staging')),
  m.readonly && h('span', { className: 'mark', title: t('readonlyTitle') }, icon('lock', 12), t('readonlyMark')),
  m.agents === false && h('span', { className: 'mark', title: t('noAgentsTitle') }, icon('off', 12), t('noAgents')),
]

function keepDraft() {
  send('draft', { draft: pg.form ? pg.form.draft : null })
}

function edit(m, project) {
  const d = m ? JSON.parse(JSON.stringify(m)) : { id: '', name: '', kind: 'mailpit', env: 'staging', url: '', account: '', readonly: false, agents: true, projects: project ? [project] : [] }
  d.access = d.account || d.kind === 'mailtrap' ? 'password' : 'open'
  Object.assign(pg, { form: { draft: d }, pq: '', popen: false, error: '', note: '', asking: false, busy: false, flash: '' })
  render()
  keepDraft()
  document.querySelector('.pageBody')?.scrollTo(0, 0)
}
function back() {
  Object.assign(pg, { form: null, from: null, error: '', note: '', asking: false })
  keepDraft()
  render()
}
function outgoing() {
  const { access, ...d } = pg.form.draft
  return { ...d, account: access === 'password' || d.kind === 'mailtrap' ? d.account : '' }
}
function act(type, extra) {
  Object.assign(pg, { busy: true, error: '', note: '' })
  render()
  send(type, extra)
}

function listView() {
  const d = pg.data
  const q = pg.q.toLowerCase()
  const list = d.mailers.filter((m) => (!q || `${m.name} ${m.url}`.toLowerCase().includes(q)) && (!pg.pf || m.projects.includes(pg.pf)))
  const lando = h('div', { className: 'crow auto' }, tile('lando'),
    h('span', { className: 'cmain' }, h('span', { className: 'cname' }, t('landoName')),
      h('span', { className: 'cline' }, t('landoLine')[0], h('code', {}, 'lando info'), t('landoLine')[1])),
    h('label', { className: 'switch' }, h('input', { type: 'checkbox', role: 'switch', checked: d.lando, 'aria-label': t('landoAria'), onchange: (e) => act('lando', { on: e.target.checked }) }), d.lando ? t('on') : t('off')))
  return [
    h('p', { className: 'hint' }, t('hint')),
    pg.flash && h('div', { className: 'testbar ok', role: 'status' }, icon('check'), h('span', {}, pg.flash)),
    h('h4', { className: 'cap' }, t('foundItself')),
    lando,
    h('h4', { className: 'cap' }, t('mailersCap'), h('small', {}, String(d.mailers.length))),
    d.mailers.length
      ? [h('div', { className: 'bar' },
          h('div', { className: 'search' }, icon('search', 13), h('input', { type: 'search', 'data-k': 'q', placeholder: t('find'), 'aria-label': t('find'), value: pg.q, oninput: (e) => { pg.q = e.target.value; render() } })),
          h('select', { 'aria-label': t('project'), onchange: (e) => { pg.pf = e.target.value; render() } },
            h('option', { value: '' }, t('allProjects')), d.projects.filter((p) => !p.archived).map((p) => h('option', { value: p.id, selected: pg.pf === p.id }, p.name))),
          h('span', { className: 'grow' }),
          h('button', { className: 'primary', onclick: () => edit(null) }, icon('plus'), t('newMailer'))),
        h('div', { className: 'clist' }, list.length ? list.map((m) => h('button', { className: 'crow', onclick: () => { pg.from = null; edit(m) } },
          tile(m.kind),
          h('span', { className: 'cmain' },
            h('span', { className: 'cname' }, m.name, marks(m)),
            h('span', { className: 'cline' }, h('code', {}, m.url), m.account ? [' · ', icon('key', 11), ` ${(d.accounts[m.account] || {}).user || ''}`] : t('noPassword'))),
          h('span', { className: 'cprojs' }, m.projects.length ? m.projects.map(proj).map((p) => h('span', { className: 'pchip' }, pdot(p), p.name)) : h('span', { className: 'meta' }, t('noProject'))),
          icon('right'))) : h('p', { className: 'meta pad' }, t('noMatch')))]
      : h('div', { className: 'empty' },
          h('div', { className: 'tiles' }, KINDS.map(tile)),
          h('b', {}, t('emptyTitle')),
          h('span', { className: 'meta' }, t('emptyHint')),
          h('button', { className: 'primary', onclick: () => edit(null) }, icon('plus'), t('newMailer'))),
  ]
}

function projectsSection() {
  const d = pg.form.draft
  const q = pg.pq.toLowerCase()
  const left = pg.data.projects.filter((p) => !p.archived && !d.projects.includes(p.id) && (!q || p.name.toLowerCase().includes(q) || p.id.toLowerCase().includes(q)))
  const groups = [...new Set(left.map((p) => folder(p.id)))]
  const add = (ids) => { d.projects = [...d.projects, ...ids]; pg.pq = ''; keepDraft(); render() }
  const drop = pg.popen && h('div', { className: 'pdrop', onmousedown: (e) => e.preventDefault() }, groups.length ? groups.map((g) => {
    const items = left.filter((p) => folder(p.id) === g).sort((a, b) => a.name.localeCompare(b.name))
    return [
      h('div', { className: 'ghd' }, h('b', {}, base(g)), h('code', {}, g.replace(/^(\/home|\/Users)\/[^/]+/, '~')),
        items.length > 1 && h('button', { className: 'small', onclick: () => add(items.map((p) => p.id)) }, icon('plus', 12), t('addAll', items.length))),
      items.map((p) => h('button', { className: 'opt', onclick: () => add([p.id]) }, pdot(p), h('span', { className: 'oname' }, p.name), h('code', {}, base(p.id)))),
    ]
  }) : h('p', { className: 'meta pad' }, t('noOther')))
  const n = d.projects.length
  return h('div', { className: 'projPick' },
    h('h4', { className: 'cap' }, t('projects'), h('small', {}, `${n ? `${n} · ` : ''}${t('projectsHint')}`)),
    h('div', { className: 'oblock picker' },
      n ? h('div', { className: 'pchips' }, d.projects.map(proj).map((p) => h('span', { className: 'pchip' + (p.gone || p.archived ? ' off' : '') }, pdot(p), p.name, p.archived && h('small', {}, t('archived')),
        h('button', { className: 'x', title: t('removeProject', p.name), 'aria-label': t('removeProject', p.name), onclick: () => { d.projects = d.projects.filter((x) => x !== p.id); keepDraft(); render() } }, icon('x', 12)))))
        : h('p', { className: 'meta' }, t('noProjectYet')),
      h('div', { className: 'combo' },
        h('input', { type: 'search', 'data-k': 'pq', placeholder: t('addProject'), 'aria-label': t('addProject'), value: pg.pq,
          onfocus: () => { if (!pg.popen) { pg.popen = true; render() } },
          onblur: () => { pg.popen = false; document.querySelector('.pdrop')?.remove() },
          oninput: (e) => { pg.pq = e.target.value; pg.popen = true; render() },
          onkeydown: (e) => {
            if (e.key === 'Enter' && left[0]) { e.preventDefault(); add([left[0].id]) }
            else if (e.key === 'Escape') { pg.popen = false; document.querySelector('.pdrop')?.remove() }
            else if (e.key === 'Backspace' && !e.target.value && n) { d.projects = d.projects.slice(0, -1); keepDraft(); render() }
          } }),
        drop)))
}

function formView() {
  const d = pg.form.draft
  const trap = d.kind === 'mailtrap'
  const acct = d.account && pg.data.accounts[d.account]
  const sec = (title, ...rows) => [h('h4', { className: 'cap' }, title), h('div', { className: 'oblock' }, rows)]
  const row = (label, help, ctrl, cls = '') => h('div', { className: `orow ${cls}` }, h('div', { className: 'ol' }, h('b', {}, label), help && h('small', {}, help)), h('div', { className: 'oc' }, ctrl))
  const seg = (opts, value, set, label) => h('div', { className: 'seg', role: 'group', 'aria-label': label }, opts.map(([v, l]) => h('button', { 'aria-pressed': String(v === value), onclick: () => { set(v); keepDraft(); render() } }, l)))
  const sw = (checked, set, label) => h('input', { type: 'checkbox', role: 'switch', className: 'sw', checked, 'aria-label': label, onchange: (e) => { set(e.target.checked); keepDraft(); render() } })
  const setEnv = (v) => {
    d.env = v
    if (v === 'production') Object.assign(d, { readonly: true, agents: false })
    if (v === 'local') Object.assign(d, { readonly: false, agents: true })
  }
  const host = trap ? 'mailtrap.io' : hostOf(d.url)
  const setAccount = () => { keepDraft(); send('account', { account: d.account || '', host, user: acct ? acct.user : '' }) }
  const save = () => {
    if (trap && !d.account) { pg.error = t('setTokenFirst'); return render() }
    if (!trap && d.access === 'password' && !d.account) { pg.error = t('setFirst'); return render() }
    act('save', { mailer: outgoing() })
  }
  const credential = acct
    ? h('div', { className: 'acct' }, icon('key'), h('span', {}, h('b', {}, acct.user), h('small', {}, acct.host)), h('button', { className: 'small', onclick: setAccount }, t('change')))
    : h('button', { onclick: setAccount, disabled: !host }, icon('key'), trap ? t('setToken') : t('setPwd'))
  const kept = [t('kept')[0], h('code', {}, host || t('theHost')), t('kept')[1]]
  return h('section', { className: 'form' },
    h('div', { className: 'bar' }, h('button', { onclick: back }, icon('back'), t('back')), h('span', { className: 'grow' }), pg.from && h('span', { className: 'meta' }, t('openedFrom', pg.from))),
    h('div', { className: 'etitle' }, h('h2', {}, d.name || t('newMailer')), marks(d)),
    h('h4', { className: 'cap' }, t('reader')),
    h('div', { className: 'kinds', role: 'group', 'aria-label': t('reader') }, KINDS.map((k) => h('button', { className: 'kind', 'aria-pressed': String(d.kind === k), onclick: () => { d.kind = k; if (k === 'mailtrap') d.access = 'password'; keepDraft(); render() } }, tile(k), h('span', { className: 'kt' }, h('b', {}, brand(k)), h('small', {}, t('kinds')[k]))))),
    sec(t('identity'),
      row(t('name'), t('nameHint'), h('input', { 'data-k': 'name', value: d.name, placeholder: t('namePh'), 'aria-label': t('name'), oninput: (e) => { d.name = e.target.value; document.querySelector('.etitle h2').textContent = d.name || t('newMailer') }, onchange: keepDraft })),
      row(t('environment'), t('envHelp')[d.env], seg(['local', 'staging', 'production'].map((v) => [v, t('envs')[v]]), d.env, setEnv, t('environment')))),
    sec(t('address'),
      row(t('webAddress'), trap ? t('mailtrapHint') : t('addressHint'), h('input', { 'data-k': 'url', className: 'mono', value: d.url, placeholder: PLACEHOLDERS[d.kind], 'aria-label': t('webAddress'), oninput: (e) => { d.url = e.target.value }, onchange: () => { keepDraft(); render() } }))),
    sec(t('access'),
      trap
        ? row(t('token'), kept, credential)
        : [
            row(t('signIn'), d.access === 'password' ? t('signInPwd') : t('signInNone'), seg([['open', t('none')], ['password', t('userPwd')]], d.access, (v) => { d.access = v }, t('signIn'))),
            d.access === 'password' && row(t('userPwd'), kept, credential, 'sub'),
            d.access === 'password' && /^http:\/\//i.test(d.url) && h('div', { className: 'onote err' }, t('httpsOnly')),
          ]),
    sec(t('safety'),
      row([icon('lock', 13), ' ', t('readonly')], t('readonlyHint'), sw(d.readonly, (v) => { d.readonly = v }, t('readonly'))),
      row(t('agents'), [t('agentsHint')[0], h('code', {}, 'mails_list'), t('agentsHint')[1], h('code', {}, 'mails_read'), t('agentsHint')[2], d.env === 'production' ? t('agentsProd') : ''], sw(d.agents, (v) => { d.agents = v }, t('agents')))),
    projectsSection(),
    pg.error && h('div', { className: 'testbar err', role: 'alert' }, icon('x'), h('span', {}, pg.error)),
    pg.asking && h('div', { className: 'testbar ask', role: 'group', 'aria-label': t('deleteGroup') },
      h('span', {}, t('deleteQ', d.name), h('small', {}, (d.projects.length ? t('leaves', names(d.projects)) : t('tiedToNone')) + (d.account ? t('keyringStays') : ''))),
      h('button', { className: 'small', onclick: () => { pg.asking = false; render() } }, t('cancel')),
      h('button', { className: 'small danger', onclick: () => act('delete', { id: d.id }) }, t('delete'))),
    h('div', { className: 'efoot' },
      d.id && h('button', { className: 'danger', disabled: pg.busy || pg.asking, onclick: () => { pg.asking = true; render() } }, icon('trash'), t('delete')),
      d.id && h('button', { disabled: pg.busy, onclick: () => { pg.form.draft = { ...d, id: '', name: `${d.name} (2)`, account: '' }; pg.form.draft.access = trap ? 'password' : 'open'; pg.note = ''; keepDraft(); render() } }, t('duplicate')),
      h('span', { className: 'grow' }),
      pg.note && h('span', { className: 'efnote ' + (pg.ok ? 'ok' : 'err'), role: 'status' }, icon(pg.ok ? 'check' : 'x'), h('span', { title: pg.note }, pg.note)),
      pg.busy && h('span', { className: 'meta' }, t('asking')),
      h('button', { disabled: pg.busy, onclick: () => act('test', { mailer: outgoing() }) }, icon('plug'), t('test')),
      h('button', { className: 'primary', disabled: pg.busy, onclick: save }, t('save'))))
}

function render() {
  const app = document.getElementById('app')
  if (!pg.data) return app.replaceChildren(h('p', { className: 'meta pad' }, t('loading')))
  const a = document.activeElement
  const k = a && a.dataset && a.dataset.k
  const pos = k ? [a.selectionStart, a.selectionEnd] : null
  const top = document.querySelector('.pageBody')?.scrollTop || 0
  app.replaceChildren(h('div', { className: 'pageBody' }, h('div', { className: 'inner' }, pg.form ? formView() : listView())))
  document.querySelector('.pageBody').scrollTop = top
  if (k) {
    const el = app.querySelector(`[data-k="${k}"]`)
    if (el) { el.focus(); try { el.setSelectionRange(...pos) } catch {} }
  }
  stick()
}
const stick = () => document.querySelectorAll('.efoot').forEach((f) => {
  const box = f.closest('.pageBody')
  f.classList.toggle('stuck', box.scrollTop + box.clientHeight < box.scrollHeight - 2)
})
addEventListener('scroll', stick, true)
addEventListener('resize', stick)

function applyIntent(intent) {
  if (!intent) return false
  pg.from = intent.project ? proj(intent.project).name : null
  const m = intent.edit && pg.data.mailers.find((x) => x.id === intent.edit)
  if (m) { edit(m); return true }
  if (intent.new) { edit(null, intent.project); return true }
  return false
}

function refresh(msg) {
  Object.assign(pg.data, { mailers: msg.mailers, projects: msg.projects, accounts: msg.accounts, lando: msg.lando })
}

squadron.on((msg) => {
  if (msg.type === 'intent') { pg.flash = ''; send('intent-done'); return applyIntent(msg.intent) }
  if (msg.type === 'account') {
    if (!pg.form) return
    if (msg.account) {
      pg.data.accounts[msg.account.id] = msg.account
      Object.assign(pg.form.draft, { account: msg.account.id, access: 'password' })
      Object.assign(pg, { note: t('accountSaved', msg.account.host), ok: true, error: '' })
    } else Object.assign(pg, { note: t('accountClosed'), ok: false })
    keepDraft()
    return render()
  }
  if (!mine(msg)) return
  pg.busy = false
  if (msg.type === 'page') {
    const first = !pg.data
    pg.data = { mailers: msg.mailers, projects: msg.projects, accounts: msg.accounts, lando: msg.lando }
    if (first && !applyIntent(msg.intent) && msg.draft) {
      pg.form = { draft: { access: msg.draft.account || msg.draft.kind === 'mailtrap' ? 'password' : 'open', ...msg.draft } }
      if (msg.draft.account && pg.data.accounts[msg.draft.account]) Object.assign(pg, { note: t('accountSaved', pg.data.accounts[msg.draft.account].host), ok: true })
    }
  } else if (msg.type === 'saved') {
    refresh(msg)
    pg.form.draft = { ...msg.mailer, access: msg.mailer.account || msg.mailer.kind === 'mailtrap' ? 'password' : 'open' }
    Object.assign(pg, { note: msg.mailer.projects.length ? t('savedIn', names(msg.mailer.projects)) : t('savedNowhere'), ok: true })
  } else if (msg.type === 'deleted') {
    refresh(msg)
    Object.assign(pg, { form: null, from: null, error: '', note: '', asking: false, flash: t('deletedFlash', msg.name) })
  } else if (msg.type === 'tested') Object.assign(pg, { note: msg.message, ok: msg.ok })
  else if (msg.type === 'error') Object.assign(pg, { error: msg.message, asking: false })
  render()
})

ui.speak(render)
render()
send('ready')
