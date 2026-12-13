// The site's i18n.mjs stands here there: a text is its own key, in Russian.
export const t = (text, values = {}) => text.replace(/\{(\w+)}/g, (all, k) => values[k] ?? all)
