// The site's dom.mjs, as much of it as the game takes (there the site's own).

/** An element: `div.a.b`, its attributes, its children (strings as text). */
export function h(spec, attrs = {}, ...children) {
    const [tag, ...classes] = spec.split('.')
    const el = document.createElement(tag || 'div')
    if (classes.length) el.className = classes.join(' ')
    for (const [k, v] of Object.entries(attrs)) {
        if (v === undefined || v === null || v === false) continue
        if (k.startsWith('on')) el.addEventListener(k.slice(2), v)
        else el.setAttribute(k, v === true ? '' : v)
    }
    for (const c of children) if (c || c === 0) el.append(c)
    return el
}

/** JSON from the API; throws its error's text. */
export async function api(path, options = {}) {
    const r = await fetch(`/api/${path}`, options)
    const v = await r.json().catch(() => null)
    if (!r.ok) throw Object.assign(new Error(v?.error ?? r.statusText), {status: r.status, body: v})
    return v
}
