;(() => {
  const P = {
    search: '<circle cx="11" cy="11" r="7"/><path d="M20 20l-3.5-3.5"/>',
    refresh: '<path d="M20 11a8 8 0 1 0-2.3 5.7"/><path d="M20 4v7h-7"/>',
    more: '<circle cx="5" cy="12" r="1"/><circle cx="12" cy="12" r="1"/><circle cx="19" cy="12" r="1"/>',
    up: '<path d="M6 15l6-6 6 6"/>',
    down: '<path d="M6 9l6 6 6-6"/>',
    right: '<path d="M9 6l6 6-6 6"/>',
    back: '<path d="M15 6l-6 6 6 6"/>',
    clip: '<path d="M20 11.5l-8.2 8.2a5 5 0 0 1-7.1-7.1l8.5-8.5a3.4 3.4 0 0 1 4.8 4.8l-8.5 8.5a1.7 1.7 0 0 1-2.4-2.4l7.8-7.8"/>',
    save: '<path d="M12 4v11"/><path d="M7 10.5l5 5 5-5"/><path d="M4 20h16"/>',
    out: '<path d="M14 4h6v6"/><path d="M20 4l-9 9"/><path d="M18 14v5a1 1 0 0 1-1 1H5a1 1 0 0 1-1-1V7a1 1 0 0 1 1-1h5"/>',
    mail: '<rect x="3" y="5" width="18" height="14" rx="3"/><path d="M3.5 7l8.5 6 8.5-6"/>',
    alert: '<circle cx="12" cy="12" r="9"/><path d="M12 7v6"/><path d="M12 16.5v.5"/>',
    trash: '<path d="M4 7h16"/><path d="M9 7V4h6v3"/><path d="M6 7l1 13h10l1-13"/>',
    plus: '<path d="M12 5v14"/><path d="M5 12h14"/>',
    edit: '<path d="M4 20h4L19 9l-4-4L4 16z"/>',
    lock: '<rect x="5" y="11" width="14" height="9" rx="2"/><path d="M8 11V8a4 4 0 0 1 8 0v3"/>',
    plug: '<path d="M9 3v5"/><path d="M15 3v5"/><path d="M6 8h12v3a6 6 0 0 1-12 0z"/><path d="M12 17v4"/>',
    check: '<path d="M5 12l5 5 9-10"/>',
    x: '<path d="M6 6l12 12"/><path d="M18 6L6 18"/>',
    key: '<circle cx="8" cy="15" r="4"/><path d="M11 12l8-8"/><path d="M16 7l3 3"/>',
    off: '<circle cx="12" cy="12" r="9"/><path d="M6 18L18 6"/>',
  }

  const icon = (name, size = 14) => {
    const t = document.createElement('template')
    t.innerHTML = `<svg width="${size}" height="${size}" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round" aria-hidden="true">${P[name]}</svg>`
    return t.content.firstChild
  }

  const h = (tag, props = {}, ...children) => {
    const el = document.createElement(tag)
    for (const [k, v] of Object.entries(props)) {
      if (v === undefined || v === null || v === false) continue
      if (k.startsWith('on')) el.addEventListener(k.slice(2), v)
      else if (k in el && !k.startsWith('aria') && !k.startsWith('data')) el[k] = v
      else el.setAttribute(k, v)
    }
    el.append(...children.flat(Infinity).filter((c) => c !== null && c !== undefined && c !== false))
    return el
  }

  const guess = () => String(squadron.lang || (navigator.languages || [])[0] || navigator.language || 'en').toLowerCase().startsWith('fr') ? 'fr' : 'en'

  const brands = { mailpit: 'Mailpit', mailhog: 'MailHog', mailcatcher: 'MailCatcher', smtp4dev: 'smtp4dev', mailtrap: 'Mailtrap' }

  window.ui = {
    icon,
    h,
    brand: (kind) => brands[kind] || 'Mailpit',
    lang: guess(),
    texts(table) {
      return (key, ...args) => {
        const v = (table[ui.lang] || table.en)[key] ?? table.en[key]
        return typeof v === 'function' ? v(...args) : v
      }
    },
    speak(render, ready) {
      document.documentElement.lang = ui.lang
      render()
      squadron.language((lang) => {
        ui.lang = lang === 'fr' ? 'fr' : 'en'
        document.documentElement.lang = ui.lang
        render()
        ready()
      })
    },
    sender() {
      const me = Math.random().toString(36).slice(2)
      let seq = 0
      const send = (type, extra = {}) => { squadron.send({ ...extra, type, to: `${me}.${++seq}` }); return seq }
      const mine = (msg) => String(msg && msg.to).split('.')[0] === me
      const number = (msg) => +String(msg && msg.to).split('.')[1]
      return { send, mine, number }
    },
  }
})()
