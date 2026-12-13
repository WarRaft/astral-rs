import {h} from '../dom.mjs'
import {t} from '../i18n.mjs'
import {SUITS, SUIT, ON, DO, TO, face} from './duel-card.mjs'

// The cards: the deck put together, one's own cards made. Kept in the
// browser: `own` the cards by a key, `deck` how many of each ("s3": the
// game's fourth; "o<key>": one's own). Nothing chosen: one of each.

const KEY = 'duel-cards'
const COPIES = 3

function load() {
    try {
        const v = JSON.parse(localStorage.getItem(KEY))
        if (v?.own) return v
    } catch { /* spoilt: from the beginning */ }
    return {own: {}, deck: null}
}

const keep = v => localStorage.setItem(KEY, JSON.stringify(v))
const counts = (v, rules) => v.deck ?? Object.fromEntries(rules.cards.map((_, i) => [`s${i}`, 1]))

/** The deck as the server takes it. */
export function deck(rules) {
    const v = load()
    return Object.entries(counts(v, rules)).flatMap(([key, n]) => {
        const entry = key[0] === 's' ? Number(key.slice(1)) : v.own[key.slice(1)]
        const known = key[0] === 's' ? entry < rules.cards.length : entry
        return known || known === 0 ? Array(n).fill(entry) : []
    })
}

export function cardsPage(stage, rules, leave) {
    const v = load()
    const [least, most] = rules.deck

    function list() {
        const chosen = counts(v, rules)
        const total = deck(rules).length
        const right = total >= least && total <= most
        const set = (key, n) => {
            v.deck = {...chosen, [key]: n}
            if (!n) delete v.deck[key]
            keep(v)
            list()
        }
        const item = (key, id, card, ...tools) => {
            const n = chosen[key] ?? 0
            return h(`div.duel-pick${n ? '' : '.out'}`, {},
                h('div.duel-shown', {}, face(id, card)),
                h('div.duel-many', {},
                    h('button', {type: 'button', disabled: n === 0, 'aria-label': t('Убрать из колоды'), onclick: () => set(key, n - 1)}, '−'),
                    h('b', {}, n),
                    h('button', {type: 'button', disabled: n >= COPIES, 'aria-label': t('Добавить в колоду'), onclick: () => set(key, n + 1)}, '+')),
                h('div.duel-tools', {}, ...tools))
        }
        const tool = (name, onclick) => h('button', {type: 'button', onclick}, name)
        const own = Object.entries(v.own)
        const top = stage.querySelector('.duel-cards') ? scrollY : 0
        stage.replaceChildren(h('div.duel-cards', {},
            h('div.duel-top', {},
                h('h2', {}, t('Карты и колода')),
                h('span', {class: right ? '' : 'hurt', role: 'status'}, t('В колоде: {n}, нужно от {least} до {most}', {n: total, least, most})),
                tool(t('Готово'), leave)),
            h('div.duel-buttons', {},
                h('button.main', {type: 'button', onclick: () => edit(null, blank())}, t('Создать карту')),
                tool(t('Убрать все'), () => { v.deck = {}; keep(v); list() }),
                tool(t('По одной каждой'), () => {
                    v.deck = {...counts({}, rules), ...Object.fromEntries(own.map(([k]) => [`o${k}`, 1]))}
                    keep(v)
                    list()
                })),
            own.length > 0 && h('h3', {}, t('Свои карты')),
            h('div.duel-picks', {}, ...own.map(([k, card]) => item(`o${k}`, null, card,
                tool(t('Изменить'), () => edit(k, structuredClone(card))),
                tool(t('Удалить'), e => {
                    // Asked in place: the second press does it.
                    if (!e.target.classList.contains('sure')) {
                        e.target.classList.add('sure')
                        e.target.textContent = t('Точно?')
                        return
                    }
                    v.deck = {...chosen}
                    delete v.deck[`o${k}`]
                    delete v.own[k]
                    keep(v)
                    list()
                })))),
            h('h3', {}, t('Карты игры')),
            h('div.duel-picks', {}, ...rules.cards.map((card, i) => item(`s${i}`, i, card,
                tool(t('Своя на основе'), () => edit(null, {...structuredClone(card), name: `${card.name} 2`})))))))
        scrollTo(0, top)
    }

    const blank = () => ({name: t('Новая карта'), suit: 'light', cost: 3, beast: {attack: 3, health: 8, armor: 0, swift: false, pierce: false}, rules: []})

    /** The editor; `key` null: a new one. */
    function edit(key, card) {
        card.rules ??= []
        if (card.beast) card.beast = {armor: 0, swift: false, pierce: false, ...card.beast}
        let beast = card.beast ?? blank().beast // kept while it's a signal
        const shown = h('div.duel-shown.big')
        const code = h('textarea', {rows: 5, spellcheck: 'false', 'aria-label': t('Карта как JSON')})
        const wrong = h('p.hurt', {role: 'alert'})
        const form = h('form', {onsubmit: e => {
            e.preventDefault()
            const bad = card.beast || card.rules.length ? '' : t('Заклинанию нужен хотя бы один навык')
            wrong.textContent = bad
            if (bad) return
            const k = key ?? Date.now().toString(36)
            v.own[k] = card
            // A new one goes into the deck, if there's room.
            if (!key && deck(rules).length < most) v.deck = {...counts(v, rules), [`o${k}`]: 1}
            keep(v)
            list()
        }})

        function show() {
            shown.replaceChildren(face(null, card))
            code.value = JSON.stringify(card)
        }
        const number = (o, k, min = 0, max = 99) => h('input', {
            type: 'number', min, max, required: true, value: o[k],
            oninput: e => {
                if (!e.target.validity.valid) return
                o[k] = e.target.valueAsNumber
                show()
            },
        })
        const select = (names, now, set, again) => h('select', {onchange: e => {
            set(e.target.value)
            if (again) draw()
            show()
        }}, ...Object.entries(names).map(([k, name]) => h('option', {value: k, selected: k === now}, t(name))))
        const tick = k => h('input', {type: 'checkbox', checked: card.beast[k], onchange: e => {
            card.beast[k] = e.target.checked
            show()
        }})
        const field = (name, el) => h('label', {}, h('span', {}, t(name)), el)

        function rule(r, i) {
            const beastly = card.beast
            const by = r.by
            const change = make => {
                const fresh = {on: r.on, do: make}
                if (make !== 'beam') fresh.by = {n: by?.n ?? 1, ...(by?.of && {of: by.of, per: by.per})}
                if (['hit', 'heal', 'draw'].includes(make)) fresh.by.n = Math.abs(fresh.by.n)
                if (['hit', 'heal', 'might'].includes(make)) fresh.to = r.to && !(make === 'might' && r.to.endsWith('lamp')) ? r.to : make === 'hit' ? 'across' : 'own'
                if (make === 'supply') Object.assign(fresh, {foe: false, suit: null})
                card.rules[i] = fresh
            }
            const to = r.do === 'might' ? Object.fromEntries(Object.entries(TO).filter(([k]) => !k.endsWith('lamp'))) : TO
            return h('fieldset', {},
                beastly && field('Когда', select(ON, r.on, x => r.on = x)),
                field('Что', select(DO, r.do, change, true)),
                r.to && field('Кому', select(to, r.to, x => r.to = x)),
                r.do === 'supply' && field('Чей', select({mine: 'свой', foe: 'чужой'}, r.foe ? 'foe' : 'mine', x => r.foe = x === 'foe')),
                r.do === 'supply' && field('Какой', select({'': 'каждый', ...SUIT}, r.suit ?? '', x => r.suit = x || null)),
                by && field('Сколько', number(by, 'n', ['might', 'supply'].includes(r.do) ? -99 : 0)),
                by && field('Плюс от запаса', select({'': 'нет', ...SUIT}, by.of ?? '', x => {
                    if (x) Object.assign(by, {of: x, per: by.per ?? 2})
                    else { delete by.of; delete by.per }
                }, true)),
                by?.of && field('По 1 за каждые', number(by, 'per', 1, 9)),
                h('button', {type: 'button', onclick: () => { card.rules.splice(i, 1); draw(); show() }}, t('Убрать навык')))
        }

        function draw() {
            const b = card.beast
            form.replaceChildren(
                h('div.duel-fields', {},
                    field('Имя', h('input', {value: card.name, maxlength: 40, required: true, pattern: '.*\\S.*', oninput: e => {
                        card.name = e.target.value
                        show()
                    }})),
                    field('Стихия', select(SUIT, card.suit, x => card.suit = x)),
                    field('Цена', number(card, 'cost')),
                    field('Вид', select({beast: 'существо', signal: 'заклинание'}, b ? 'beast' : 'signal', x => {
                        if (x === 'beast') card.beast = beast
                        else {
                            beast = card.beast
                            card.beast = null
                            for (const r of card.rules) r.on = 'play'
                        }
                    }, true)),
                    b && field('Урон', number(b, 'attack')),
                    b && field('Здоровье', number(b, 'health', 1)),
                    b && field('Броня', number(b, 'armor')),
                    b && field('Атакует сразу', tick('swift')),
                    b && field('Лишний урон в маяк', tick('pierce'))),
                h('h3', {}, t('Навыки')),
                ...card.rules.map(rule),
                card.rules.length < 6 && h('button', {type: 'button', onclick: () => {
                    card.rules.push({on: 'play', do: 'hit', to: 'across', by: {n: 1}})
                    draw()
                    show()
                }}, t('Добавить навык')),
                wrong,
                h('div.duel-buttons', {},
                    h('button.main', {}, t('Сохранить')),
                    h('button', {type: 'button', onclick: list}, t('Отменить'))))
        }

        stage.replaceChildren(h('div.duel-editor', {},
            h('div', {}, h('h2', {}, key ? t('Изменить карту') : t('Новая карта')), form),
            h('div.duel-side', {}, shown, field('Карта как JSON', code),
                h('button', {type: 'button', onclick: () => {
                    try {
                        const got = JSON.parse(code.value)
                        if (!got.name || !SUITS.includes(got.suit)) throw 0
                        edit(key, got)
                    } catch {
                        wrong.textContent = t('Это не карта')
                    }
                }}, t('Взять из JSON')))))
        draw()
        show()
        scrollTo(0, 0)
    }

    list()
}
