const { h, icon, brand } = ui
const { send, mine, number } = ui.sender()
const s = (n) => (n === 1 ? '' : 's')

const t = ui.texts({
  en: {
    looking: 'Looking for this project’s mailers…',
    asking: (name) => `Asking ${name}…`,
    add: 'Add a mailer to this project',
    addMenu: 'Add a mailer to this project…',
    addShort: 'Add a mailer…',
    edit: 'Edit this mailer…',
    editShort: 'Edit',
    silent: 'Does not answer',
    unread: (n) => `${n} unread`,
    search: 'Search, e.g. to:client@example.test subject:order is:unread',
    searchNoRead: 'Search, e.g. to:client@example.test subject:order',
    searchIn: (name) => `Search ${name}`,
    watchHint: 'Asks the mailer every 5 seconds while this panel is open',
    watching: 'Watching',
    watch: 'Watch',
    refresh: 'Refresh',
    refreshKey: 'Refresh (R)',
    more: 'More',
    tabs: 'Mailers of this project',
    filters: 'Filters',
    unreadChip: 'Unread',
    to: (a) => `To ${a}`,
    from: (a) => `From ${a}`,
    writes: (q) => `Writes ${q} in the search`,
    of: (a, b) => `${a} of ${b}`,
    clearSearch: 'Clear search',
    foundLando: 'Found with lando info in this project.',
    setInPage: 'Set in Extensions › Mails.',
    readonlyOff: 'Delete all is off: this mailer is read-only',
    deleteAsk: (n, name) => `Delete all ${n} mails in ${name}?`,
    notOnlySearch: 'Not only this search. ',
    agentsLose: 'Agents testing now lose them too.',
    deleteGroup: 'Delete all mails',
    cancel: 'Cancel',
    deleteN: (n) => `Delete ${n}`,
    deleteAll: 'Delete all mails…',
    stale: 'The list below is the last one received.',
    retry: 'Retry',
    prod: (readonly, agents) => `Real people’s mails. ${readonly ? 'Read-only' : 'Delete all is allowed'}, ${agents ? 'agents can read them.' : 'agents cannot read them.'}`,
    unreadMark: 'Unread',
    noSubject: '(no subject)',
    arrived: 'Just arrived',
    latest: 'Latest',
    selected: 'Selected',
    fresh: 'NEW',
    loading: 'Loading…',
    noLink: 'No link in this mail.',
    open: 'Open',
    httpCopy: 'http: select to copy',
    htmlOf: (subject) => `HTML of ${subject}`,
    noText: '(no text part)',
    previewOf: (subject) => `Preview of ${subject}`,
    newer: 'Newer mail (↑)',
    older: 'Older mail (↓)',
    links: 'Links',
    files: 'Attachments',
    hasFiles: 'Has attachments',
    download: 'Download',
    openFile: (name) => `Open ${name}`,
    downloadFile: (name) => `Save ${name} and show it in its folder`,
    saved: 'saved',
    size: (n, unit, about) => `${about ? 'about ' : ''}${n}\u00a0${unit}B`,
    mail: 'Mail',
    part: 'Part',
    text: 'Text (T)',
    html: 'HTML (H)',
    textLabel: 'Text',
    silentTitle: (who) => `${who} does not answer`,
    asked: (lando) => (lando ? ', the address lando info gave.' : '.'),
    askedStart: 'Squadron asked ',
    startLando: 'Start the project’s Lando app',
    runLando: ['Run ', ' in the project, then try again.'],
    tryAgain: 'Try again',
    reach: 'Can this computer reach the server?',
    vpn: 'A VPN or the office network may be needed.',
    elsewhere: 'The mails go elsewhere?',
    elsewhereHint: 'Add the mailer this project uses, on this computer or on a server.',
    changedQ: 'Address, user or password changed?',
    fixThem: 'Fix them in Extensions › Mails.',
    noMailer: 'No mailer for this project',
    noMailerHint: 'No Lando app was found here, and no mailer is tied to this project in Extensions › Mails.',
    noMatch: 'No mail matches',
    findsNothing: (n, name) => ` finds nothing among the ${n} mails of ${name}.`,
    waiting: 'Watching for mails',
    noMailIn: (name) => `No mail in ${name}`,
    emptyWatch: 'Trigger a mail on the site, an order or a password reset: it opens here as soon as it is caught.',
    emptyIdle: 'Trigger a mail on the site, then refresh. Or watch, and it opens here by itself.',
    watchNew: 'Watch for new mails',
    mails: (n) => `${n} mail${s(n)}`,
    unreadTail: (n) => ` · ${n} unread`,
    noReadState: ' · no read state',
    slowWatch: 'Watching · every 30 s',
    keys: 'Keys: arrows move, slash searches, R refreshes',
    justNow: 'just now',
    minAgo: (n) => `${n} min ago`,
    today: 'Today',
    yesterday: 'Yesterday',
    locale: 'en-GB',
  },
  fr: {
    looking: 'Recherche des mailers de ce projet…',
    asking: (name) => `Interrogation de ${name}…`,
    add: 'Ajouter un mailer à ce projet',
    addMenu: 'Ajouter un mailer à ce projet…',
    addShort: 'Ajouter un mailer…',
    edit: 'Modifier ce mailer…',
    editShort: 'Modifier',
    silent: 'Ne répond pas',
    unread: (n) => `${n} non lu${s(n)}`,
    search: 'Chercher, ex. to:client@exemple.test subject:commande is:unread',
    searchNoRead: 'Chercher, ex. to:client@exemple.test subject:commande',
    searchIn: (name) => `Chercher dans ${name}`,
    watchHint: 'Interroge le mailer toutes les 5 secondes tant que ce panneau est ouvert',
    watching: 'Surveillance',
    watch: 'Surveiller',
    refresh: 'Actualiser',
    refreshKey: 'Actualiser (R)',
    more: 'Plus',
    tabs: 'Mailers de ce projet',
    filters: 'Filtres',
    unreadChip: 'Non lus',
    to: (a) => `À ${a}`,
    from: (a) => `De ${a}`,
    writes: (q) => `Écrit ${q} dans la recherche`,
    of: (a, b) => `${a} sur ${b}`,
    clearSearch: 'Effacer la recherche',
    foundLando: 'Trouvé avec lando info dans ce projet.',
    setInPage: 'Réglé dans Extensions › Mails.',
    readonlyOff: 'Tout effacer est désactivé : ce mailer est en lecture seule',
    deleteAsk: (n, name) => `Effacer les ${n} mails de ${name} ?`,
    notOnlySearch: 'Pas seulement cette recherche. ',
    agentsLose: 'Les agents qui testent en ce moment les perdent aussi.',
    deleteGroup: 'Effacer tous les mails',
    cancel: 'Annuler',
    deleteN: (n) => `Effacer ${n}`,
    deleteAll: 'Effacer tous les mails…',
    stale: 'La liste ci-dessous est la dernière reçue.',
    retry: 'Réessayer',
    prod: (readonly, agents) => `Mails de vraies personnes. ${readonly ? 'Lecture seule' : 'Tout effacer est permis'}, ${agents ? 'les agents peuvent les lire.' : 'les agents ne peuvent pas les lire.'}`,
    unreadMark: 'Non lu',
    noSubject: '(sans objet)',
    arrived: 'Vient d’arriver',
    latest: 'Le dernier',
    selected: 'Sélectionné',
    fresh: 'NOUVEAU',
    loading: 'Chargement…',
    noLink: 'Aucun lien dans ce mail.',
    open: 'Ouvrir',
    httpCopy: 'http : sélectionnez pour copier',
    htmlOf: (subject) => `HTML de ${subject}`,
    noText: '(pas de partie texte)',
    previewOf: (subject) => `Aperçu de ${subject}`,
    newer: 'Mail plus récent (↑)',
    older: 'Mail plus ancien (↓)',
    links: 'Liens',
    files: 'Pièces jointes',
    hasFiles: 'Avec pièces jointes',
    download: 'Télécharger',
    openFile: (name) => `Ouvrir ${name}`,
    downloadFile: (name) => `Enregistrer ${name} et l’afficher dans son dossier`,
    saved: 'enregistrée',
    size: (n, unit, about) => `${about ? 'environ ' : ''}${n}\u00a0${unit}o`,
    mail: 'Mail',
    part: 'Partie',
    text: 'Texte (T)',
    html: 'HTML (H)',
    textLabel: 'Texte',
    silentTitle: (who) => `${who} ne répond pas`,
    asked: (lando) => (lando ? ', l’adresse donnée par lando info.' : '.'),
    askedStart: 'Squadron a interrogé ',
    startLando: 'Démarrez l’app Lando du projet',
    runLando: ['Lancez ', ' dans le projet, puis réessayez.'],
    tryAgain: 'Réessayer',
    reach: 'Cet ordinateur atteint-il le serveur ?',
    vpn: 'Il faut peut-être un VPN ou le réseau du bureau.',
    elsewhere: 'Les mails partent ailleurs ?',
    elsewhereHint: 'Ajoutez le mailer qu’utilise ce projet, sur cet ordinateur ou sur un serveur.',
    changedQ: 'Adresse, utilisateur ou mot de passe changés ?',
    fixThem: 'Corrigez-les dans Extensions › Mails.',
    noMailer: 'Aucun mailer pour ce projet',
    noMailerHint: 'Aucune app Lando trouvée ici, et aucun mailer n’est lié à ce projet dans Extensions › Mails.',
    noMatch: 'Aucun mail ne correspond',
    findsNothing: (n, name) => ` ne trouve rien parmi les ${n} mails de ${name}.`,
    waiting: 'En attente de mails',
    noMailIn: (name) => `Aucun mail dans ${name}`,
    emptyWatch: 'Déclenchez un mail sur le site, une commande ou un mot de passe oublié : il s’ouvre ici dès qu’il est attrapé.',
    emptyIdle: 'Déclenchez un mail sur le site, puis actualisez. Ou surveillez, et il s’ouvrira ici tout seul.',
    watchNew: 'Surveiller les nouveaux mails',
    mails: (n) => `${n} mail${n > 1 ? 's' : ''}`,
    unreadTail: (n) => ` · ${n} non lu${n > 1 ? 's' : ''}`,
    noReadState: ' · sans état lu',
    slowWatch: 'Surveillance · toutes les 30 s',
    keys: 'Touches : flèches pour se déplacer, barre oblique pour chercher, R pour actualiser',
    justNow: 'à l’instant',
    minAgo: (n) => `il y a ${n} min`,
    today: 'Aujourd’hui',
    yesterday: 'Hier',
    locale: 'fr-FR',
  },
})

const state = {
  mailers: null, mailer: null,
  list: null, total: 0, all: 0, unread: 0, url: '', error: '', loading: true,
  query: '', sent: '',
  focus: null, pinned: false, detail: null, part: 'text', openError: '',
  shut: new Set(), opened: new Set(), files: new Map(),
  watch: false, ticks: 0, seen: null, fresh: new Set(),
  menu: false, asking: false,
}
let poll = null
let listSeq = 0

const cur = () => state.mailers && state.mailers.find((m) => m.id === state.mailer)
const readState = () => !!(cur() && cur().readState)
const host = (url) => url.replace(/^https?:\/\//, '').replace(/\/$/, '')
const addr = (v) => (v.match(/<([^>]+)>/) || [, v])[1].trim()
const hm = (iso) => new Date(iso).toLocaleTimeString(t('locale'), { hour: '2-digit', minute: '2-digit' })
const ago = (iso) => {
  const min = Math.round((Date.now() - Date.parse(iso)) / 60000)
  if (min < 1) return t('justNow')
  if (min < 60) return t('minAgo', min)
  return hm(iso)
}
const dayLabel = (iso) => {
  const days = Math.round((new Date().setHours(0, 0, 0, 0) - new Date(iso).setHours(0, 0, 0, 0)) / 86400000)
  if (days === 0) return t('today')
  if (days === 1) return t('yesterday')
  return new Date(iso).toLocaleDateString(t('locale'), { weekday: 'long', day: 'numeric', month: 'long' })
}
const size = (a) => {
  const [n, unit] = a.size < 1e3 ? [a.size, ''] : a.size < 1e6 ? [a.size / 1e3, 'K'] : [a.size / 1e6, 'M']
  return t('size', n.toLocaleString(t('locale'), { maximumFractionDigits: unit && n < 100 ? 1 : 0 }), unit, a.about)
}
const terms = (q) => q.trim().split(/\s+/).filter(Boolean)
const has = (term) => terms(state.query).includes(term)

function pick(id) {
  Object.assign(state, { mailer: id, list: null, url: '', error: '', detail: null, openError: '', focus: null, pinned: false, query: '', sent: '', seen: null, fresh: new Set(), menu: false, asking: false, shut: new Set(), opened: new Set(), files: new Map() })
  load()
  send('counts', { skip: id })
}
function load(quiet) {
  if (!state.mailer) return
  if (!quiet) { state.loading = true; render() }
  state.sent = state.query.trim()
  listSeq = send('list', { mailer: state.mailer, query: state.sent })
}
function show(id, byUser) {
  Object.assign(state, { focus: id, pinned: !!byUser, detail: null, openError: '' })
  send('open', { mailer: state.mailer, id })
  if (!byUser) return
  state.fresh.delete(id)
  render()
  document.querySelector('.row[aria-current="true"]')?.scrollIntoView({ block: 'nearest' })
  document.querySelector('.preview')?.scrollTo(0, 0)
}
function take(id, attachment, open) {
  state.files.set(`${id} ${attachment}`, { busy: open ? 'open' : 'save' })
  send('attachment', { mailer: state.mailer, id, attachment, open })
  render()
}
function toggle(term) {
  state.query = has(term) ? terms(state.query).filter((x) => x !== term).join(' ') : [...terms(state.query), term].join(' ')
  load()
}
function tick() {
  clearTimeout(poll)
  if (!state.watch) return
  poll = setTimeout(() => {
    load(true)
    if (++state.ticks % 12 === 0) send('counts', { skip: state.mailer })
    tick()
  }, state.error ? 30000 : 5000)
}
function setWatch(on) {
  state.watch = on
  tick()
  render()
}
const addMailer = () => { state.menu = false; render(); send('page', { intent: { new: true } }) }
const editMailer = () => { state.menu = false; render(); send('page', { intent: { edit: state.mailer } }) }

const prodTag = (m) => m.env === 'production' && h('span', { className: 'prod' }, 'PROD')
const badge = (m) => (!m.down && m.unread ? h('span', { className: 'n unread', title: t('unread', m.unread) }, String(m.unread)) : null)
const dot = (m) => m.down && h('span', { className: 'st down', title: t('silent'), 'aria-label': t('silent') })

function tabs() {
  if (!state.mailers || state.mailers.length < 2) return null
  const keys = (e) => {
    if (e.key !== 'ArrowRight' && e.key !== 'ArrowLeft') return
    const i = state.mailers.findIndex((m) => m.id === state.mailer)
    const next = state.mailers[(i + (e.key === 'ArrowRight' ? 1 : -1) + state.mailers.length) % state.mailers.length]
    pick(next.id)
    document.querySelector('.tab[aria-selected="true"]')?.focus()
    e.stopPropagation()
  }
  return h('nav', { className: 'tabs' },
    h('div', { role: 'tablist', 'aria-label': t('tabs'), onkeydown: keys },
      state.mailers.map((m) => h('button', { role: 'tab', className: 'tab', 'aria-selected': String(m.id === state.mailer), tabIndex: m.id === state.mailer ? 0 : -1, title: `${brand(m.kind)} · ${m.url}`, onclick: () => m.id !== state.mailer && pick(m.id) },
        dot(m), h('span', {}, m.name), prodTag(m), badge(m)))),
    h('button', { className: 'icon add', title: t('add'), 'aria-label': t('add'), onclick: addMailer }, icon('plus')))
}

function toolbar() {
  const m = cur()
  if (!m) return null
  return h('header', { className: 'tools' },
    h('div', { className: 'search' }, icon('search', 13),
      h('input', { type: 'search', value: state.query, placeholder: readState() ? t('search') : t('searchNoRead'), 'aria-label': t('searchIn', m.name),
        oninput: (e) => { state.query = e.target.value },
        onkeydown: (e) => { if (e.key === 'Enter') load(); if (e.key === 'Escape') { e.target.blur(); if (state.query) { state.query = ''; load() } } } })),
    h('label', { className: 'switch', title: t('watchHint') },
      h('input', { type: 'checkbox', role: 'switch', checked: state.watch, onchange: (e) => setWatch(e.target.checked) }),
      state.watch ? [h('span', { className: 'pulse' }), t('watching')] : t('watch')),
    h('button', { className: 'icon' + (state.loading ? ' spin' : ''), 'aria-label': t('refresh'), title: t('refreshKey'), onclick: () => load() }, icon('refresh')),
    h('div', { className: 'more' },
      h('button', { className: 'icon', 'aria-label': t('more'), title: t('more'), 'aria-haspopup': 'true', 'aria-expanded': String(state.menu), onclick: () => { state.menu = !state.menu; state.asking = false; render() } }, icon('more')),
      state.menu && menu()))
}

function chips() {
  if (!state.list || (!state.list.length && !state.sent)) return null
  const f = state.list.find((x) => x.id === state.focus)
  const set = terms(state.query).filter((x) => /^(to|from):/.test(x))
  const offer = f ? [`to:${addr(f.to.split(',')[0])}`, `from:${addr(f.from)}`].filter((x) => !set.includes(x)) : []
  const chip = (term, label, key) => h('button', { className: 'chip', 'aria-pressed': String(has(term)), title: t('writes', term), onclick: () => toggle(term) }, h('span', {}, label), key && h('kbd', {}, key))
  const say = (term) => t(term.startsWith('to:') ? 'to' : 'from', term.slice(term.indexOf(':') + 1))
  return h('div', { className: 'chips', role: 'group', 'aria-label': t('filters') },
    readState() && chip('is:unread', t('unreadChip'), 'U'),
    [...set, ...offer].map((term) => chip(term, say(term))),
    h('span', { className: 'grow' }),
    state.sent && [h('span', { className: 'res' }, t('of', state.total, state.all)), h('button', { className: 'small', onclick: () => { state.query = ''; load() } }, t('clearSearch'))])
}

function menu() {
  const m = cur()
  const lando = m.source === 'lando'
  return h('div', { className: 'menu', role: 'menu', onkeydown: (e) => { if (e.key === 'Escape') { state.menu = false; render() } } },
    h('div', { className: 'info' }, h('b', {}, `${m.name} · ${brand(m.kind)}`), h('code', {}, state.url || m.url), h('span', {}, lando ? t('foundLando') : t('setInPage'))),
    h('hr'),
    !lando && h('button', { className: 'item', role: 'menuitem', onclick: editMailer }, icon('edit'), t('edit')),
    h('button', { className: 'item', role: 'menuitem', onclick: addMailer }, icon('plus'), t('addMenu')),
    h('hr'),
    m.readonly
      ? h('div', { className: 'item off' }, icon('lock'), h('span', {}, t('readonlyOff')))
      : state.asking
        ? h('div', { className: 'ask', role: 'group', 'aria-label': t('deleteGroup') },
          h('p', {}, t('deleteAsk', state.all, m.name), h('span', {}, (state.sent ? t('notOnlySearch') : '') + t('agentsLose'))),
          h('div', {}, h('button', { className: 'small', onclick: () => { state.asking = false; render() } }, t('cancel')),
            h('button', { className: 'small danger', onclick: () => { Object.assign(state, { menu: false, asking: false, focus: null, detail: null, loading: true, sent: '', query: '' }); render(); listSeq = send('clear', { mailer: m.id }) } }, t('deleteN', state.all))))
        : h('button', { className: 'item danger', role: 'menuitem', disabled: !state.all, onclick: () => { state.asking = true; render(); document.querySelector('.menu .danger')?.focus() } }, icon('trash'), t('deleteAll')))
}

function strip() {
  const m = cur()
  if (!m) return null
  if (state.error && state.list) return h('div', { className: 'strip err', role: 'alert' }, icon('alert'), h('span', {}, `${state.error} ${t('stale')}`), h('button', { className: 'small', onclick: () => load() }, t('retry')))
  if (m.env === 'production') return h('div', { className: 'strip' }, h('span', { className: 'prod' }, 'PROD'), h('span', {}, t('prod', m.readonly, m.agents)), h('button', { className: 'small', onclick: editMailer }, t('editShort')))
  return null
}

function row(m) {
  const unread = readState() && !m.read
  return h('li', {}, h('button', { className: 'row' + (unread ? ' unread' : ''), 'aria-current': String(m.id === state.focus), onclick: () => show(m.id, true) },
    h('span', { className: 'dot', 'aria-label': unread ? t('unreadMark') : null }),
    h('span', { className: 's' }, h('b', {}, m.subject || t('noSubject')), m.snippet && h('span', {}, m.snippet)),
    h('span', { className: 'clip' }, m.attachments > 0 && h('span', { role: 'img', title: t('hasFiles'), 'aria-label': t('hasFiles') }, icon('clip', 13))),
    h('span', { className: 't' }, addr(m.to.split(',')[0])),
    state.fresh.has(m.id) ? h('span', { className: 'pill' }, t('fresh')) : h('time', { dateTime: m.created }, hm(m.created))))
}

function listPane() {
  const groups = []
  for (const m of state.list) {
    const label = dayLabel(m.created)
    let g = groups.find((x) => x.label === label)
    if (!g) groups.push((g = { label, mails: [] }))
    g.mails.push(m)
  }
  return h('div', { className: 'list' }, groups.map((g, i) => {
    const holds = g.mails.some((m) => m.id === state.focus)
    const open = !!state.sent || (i === 0 ? !state.shut.has(g.label) : state.opened.has(g.label) || holds)
    const unread = readState() ? g.mails.filter((m) => !m.read).length : 0
    const flip = () => { const set = i === 0 ? state.shut : state.opened; set.has(g.label) ? set.delete(g.label) : set.add(g.label); render() }
    return h('section', { className: 'day' },
      h('button', { className: 'dh', 'aria-expanded': String(open), onclick: flip }, icon('right', 12), g.label, h('span', { className: 'n' }, String(g.mails.length)), unread ? h('span', { className: 'u' }, t('unread', unread)) : null),
      open && h('ul', { className: 'rows' }, g.mails.map(row)))
  }))
}

function fileRow(id, a, i) {
  const at = state.files.get(`${id} ${i + 1}`) || {}
  const button = (act, name, label, title) => h('button', { className: 'small' + (at.busy === act ? ' spin' : ''), title, 'aria-label': title, disabled: !!at.busy, onclick: () => take(id, i + 1, act === 'open') }, icon(at.busy === act ? 'refresh' : name, 13), label)
  return h('li', {},
    h('span', { className: 'name', title: a.name }, a.name),
    h('span', { className: 'meta' }, [a.kind, size(a), at.saved && t('saved')].filter(Boolean).join(' · ')),
    h('span', { className: 'do' },
      a.opens && button('open', 'out', t('open'), t('openFile', a.name)),
      button('save', 'save', t('download'), t('downloadFile', a.name))),
    at.error && h('p', { className: 'openerr', role: 'alert' }, icon('alert'), at.error))
}

function preview() {
  const m = state.list.find((x) => x.id === state.focus) || state.list[0]
  const d = state.detail && state.detail.mail.id === m.id ? state.detail : null
  const i = state.list.indexOf(m)
  const label = state.fresh.has(m.id) ? t('arrived') : i === 0 && !state.sent ? t('latest') : t('selected')
  let links
  if (state.openError) links = h('p', { className: 'openerr', role: 'alert' }, icon('alert'), state.openError)
  else if (!d) links = h('p', { className: 'nolink' }, t('loading'))
  else if (!d.links.length) links = h('p', { className: 'nolink' }, t('noLink'))
  else links = h('ul', { className: 'links' }, d.links.map((l) => {
    let u
    try { u = new URL(l) } catch { return null }
    const inner = [h('span', { className: 'path' }, u.pathname + u.search), h('span', { className: 'host' }, u.host)]
    return h('li', {}, l.startsWith('https://')
      ? h('a', { href: l, title: l }, inner, h('span', { className: 'go' }, t('open'), icon('out', 12)))
      : h('div', { className: 'plain', title: l }, inner, h('span', { className: 'go' }, t('httpCopy'))))
  }))
  let body = null
  if (d) body = state.part === 'html' && d.html
    ? h('iframe', { className: 'mail', sandbox: '', srcdoc: d.html, title: t('htmlOf', m.subject) })
    : h('pre', { className: 'text' }, d.text || t('noText'))
  return h('section', { className: 'preview', 'aria-label': t('previewOf', m.subject) },
    h('div', { className: 'lbl' }, label, state.fresh.has(m.id) && h('span', { className: 'pill' }, t('fresh')), h('time', { dateTime: m.created }, ago(m.created)),
      h('div', { className: 'nav' }, h('span', {}, `${i + 1} / ${state.list.length}`),
        h('button', { 'aria-label': t('newer'), title: t('newer'), disabled: i <= 0, onclick: () => show(state.list[i - 1].id, true) }, icon('up')),
        h('button', { 'aria-label': t('older'), title: t('older'), disabled: i >= state.list.length - 1, onclick: () => show(state.list[i + 1].id, true) }, icon('down')))),
    h('h2', {}, m.subject || t('noSubject')),
    h('p', { className: 'who' }, addr(m.from), h('span', {}, ' → '), m.to),
    h('h3', {}, t('links'), d && h('span', { className: 'n' }, String(d.links.length))),
    links,
    d && d.attachments.length > 0 && [h('h3', {}, t('files'), h('span', { className: 'n' }, String(d.attachments.length))), h('ul', { className: 'files' }, d.attachments.map((a, k) => fileRow(m.id, a, k)))],
    h('div', { className: 'part' }, h('h3', {}, t('mail')),
      d && d.html && h('div', { className: 'seg', role: 'group', 'aria-label': t('part') },
        h('button', { 'aria-pressed': String(state.part !== 'html'), title: t('text'), onclick: () => { state.part = 'text'; render() } }, t('textLabel')),
        h('button', { 'aria-pressed': String(state.part === 'html'), title: t('html'), onclick: () => { state.part = 'html'; render() } }, 'HTML'))),
    body)
}

function trouble() {
  const m = cur()
  const lando = m.source === 'lando'
  const step = (n, title, hint, action) => h('li', {}, h('span', { className: 'k' }, String(n)), h('b', {}, title), h('p', {}, hint), h('div', { className: 'do' }, action))
  const retry = h('button', { className: 'primary', onclick: () => load() }, t('tryAgain'))
  return h('section', { className: 'guide err', role: 'alert' },
    h('div', { className: 'head' }, icon('alert', 18), h('h2', {}, t('silentTitle', lando ? brand(m.kind) : m.name))),
    h('p', {}, t('askedStart'), h('code', {}, state.url || m.url), t('asked', lando)),
    h('p', { className: 'detail' }, state.error),
    h('ol', { className: 'steps' },
      lando ? step(1, t('startLando'), [t('runLando')[0], h('code', {}, 'lando start'), t('runLando')[1]], retry) : step(1, t('reach'), t('vpn'), retry),
      lando
        ? step(2, t('elsewhere'), t('elsewhereHint'), h('button', { onclick: addMailer }, icon('plus'), t('addShort')))
        : step(2, t('changedQ'), t('fixThem'), h('button', { onclick: editMailer }, icon('edit'), t('edit')))))
}

function body() {
  if (!state.mailers) return h('p', { className: 'loading' }, t('looking'))
  if (!state.mailers.length) return h('div', { className: 'empty' },
    h('div', { className: 'sq' }, icon('mail', 26)),
    h('h2', {}, t('noMailer')),
    h('p', {}, t('noMailerHint')),
    h('div', {}, h('button', { className: 'primary', onclick: addMailer }, icon('plus'), t('addShort'))))
  const m = cur()
  if (state.error && !state.list) return trouble()
  if (state.list === null) return h('p', { className: 'loading' }, t('asking', m.name))
  if (!state.list.length && state.sent) return h('div', { className: 'empty' },
    h('h2', {}, t('noMatch')), h('p', {}, h('code', {}, state.sent), t('findsNothing', state.all, m.name)),
    h('div', {}, h('button', { onclick: () => { state.query = ''; load() } }, t('clearSearch'))))
  if (!state.list.length) return h('div', { className: 'empty' },
    h('div', { className: 'sq' }, icon('mail', 26)),
    h('h2', {}, state.watch ? t('waiting') : t('noMailIn', m.name)),
    h('p', {}, state.watch ? t('emptyWatch') : t('emptyIdle')),
    h('div', {}, state.watch ? null : h('button', { className: 'primary', onclick: () => setWatch(true) }, t('watchNew')), h('button', { onclick: () => load() }, t('refresh'))))
  return h('div', { className: 'split' + (state.error ? ' stale' : '') }, listPane(), preview())
}

function status() {
  const m = cur()
  if (!m) return null
  return h('footer', { className: 'status', role: 'status' },
    h('span', { className: 'st ' + (state.error ? 'down' : state.list ? 'up' : '') }),
    h('span', { className: 'src' }, h('b', {}, m.name), ` · ${brand(m.kind)} · `, h('code', { title: m.url }, host(state.url || m.url)), m.source === 'lando' ? ' · lando info' : ''),
    h('span', { className: 'grow' }),
    state.list && !state.error && h('span', {}, t('mails', state.all), readState() ? t('unreadTail', state.unread) : t('noReadState')),
    state.watch && h('span', {}, state.error ? t('slowWatch') : t('watching')),
    h('span', { className: 'keys', 'aria-label': t('keys') }, h('kbd', {}, '↑↓'), h('kbd', {}, '/'), readState() && h('kbd', {}, 'U'), h('kbd', {}, 'R')))
}

function render() {
  const app = document.getElementById('app')
  const typing = document.activeElement && document.activeElement.matches('.search input')
  app.replaceChildren(...[tabs(), toolbar(), chips(), strip(), h('main', { className: 'main' }, body()), status()].filter(Boolean))
  if (typing) { const i = app.querySelector('.search input'); i?.focus(); i?.setSelectionRange(i.value.length, i.value.length) }
}

function move(step) {
  if (!state.list || !state.list.length) return
  const i = Math.max(0, state.list.findIndex((m) => m.id === state.focus))
  const next = state.list[Math.min(state.list.length - 1, Math.max(0, i + step))]
  if (next.id !== state.focus) show(next.id, true)
}
document.addEventListener('keydown', (e) => {
  if (!(e.target instanceof Element) || e.target.matches('input, textarea, select') || e.ctrlKey || e.metaKey || e.altKey) return
  if (e.key === 'Escape' && state.menu) { state.menu = state.asking = false; render() }
  else if (e.key === '/') document.querySelector('.search input')?.focus()
  else if (e.key === 'ArrowDown' || e.key === 'j') move(1)
  else if (e.key === 'ArrowUp' || e.key === 'k') move(-1)
  else if (e.key === 'u' && readState()) toggle('is:unread')
  else if (e.key === 'r') load()
  else if (e.key === 't' || e.key === 'h') { state.part = e.key === 'h' ? 'html' : 'text'; render() }
  else return
  e.preventDefault()
})
document.addEventListener('click', (e) => {
  if (!state.menu || e.target.closest('.more')) return
  state.menu = state.asking = false
  render()
})

squadron.on((msg) => {
  if (msg.type === 'changed') { send('ready'); return }
  if (!mine(msg)) return
  if (msg.type === 'counts') {
    for (const m of state.mailers || []) if (msg.counts[m.id]) Object.assign(m, msg.counts[m.id])
    return render()
  }
  if (msg.type === 'mailers') {
    const keep = msg.mailers.find((m) => m.id === (state.mailer || msg.selected))
    const known = new Map((state.mailers || []).map((m) => [m.id, m]))
    state.mailers = msg.mailers.map((m) => ({ ...known.get(m.id), ...m }))
    if (keep && state.mailer === keep.id) { load(true); send('counts', { skip: keep.id }); return render() }
    const first = keep || state.mailers[0]
    if (first) pick(first.id)
    else { state.mailer = null; render() }
    return
  }
  if (msg.mailer !== state.mailer) return
  if (msg.type === 'attachment') {
    state.files.set(`${msg.id} ${msg.attachment}`, { error: msg.error, saved: !msg.error })
    return render()
  }
  if (msg.type !== 'detail' && !msg.open && number(msg) < listSeq) return
  const m = cur()
  if (msg.type === 'list') {
    state.loading = false
    const ids = msg.mails.map((x) => x.id)
    if (state.seen && !state.sent) for (const id of ids) if (!state.seen.has(id)) state.fresh.add(id)
    state.seen = new Set([...(state.seen || []), ...ids])
    const unread = msg.unread ?? msg.mails.filter((x) => !x.read).length
    Object.assign(state, { list: msg.mails, total: msg.total, all: msg.all, url: msg.url, error: '' })
    if (!state.sent) { state.unread = unread; Object.assign(m, { down: false, unread: m.readState ? unread : null, total: msg.all }) }
    const keep = state.list.some((x) => x.id === state.focus)
    const newest = state.list[0]
    if (newest && (!keep || (!state.pinned && newest.id !== state.focus))) show(newest.id, false)
    if (!newest) { state.focus = null; state.detail = null }
    tick()
  } else if (msg.type === 'detail') {
    if (msg.detail.mail.id === state.focus) state.detail = msg.detail
    const x = state.list && state.list.find((y) => y.id === msg.detail.mail.id)
    if (x && !x.read && m.readState) { x.read = true; state.unread = Math.max(0, state.unread - 1); m.unread = Math.max(0, (m.unread || 0) - 1) }
  } else if (msg.type === 'error' && msg.open) {
    state.openError = msg.message
  } else if (msg.type === 'error') {
    state.loading = false
    state.error = msg.message
    if (m) m.down = true
    tick()
  }
  render()
})

ui.speak(render, () => send('ready'))
