import {h} from '../dom.mjs'
import {t} from '../i18n.mjs'
import {SUITS, SUIT, OPPOSITE, GROWS, ON, DO, TO, at, face, much, words} from './duel-card.mjs'

// The cards: the deck put together, one's own cards made. Kept in the
// browser: `own` the plans by a key, `deck` what's in each slot
// ("fire-3": "s0", the game's first, or "o<key>", one's own); none: the
// game's deck.

const KEY = 'duel-deck'

function load() {
    try {
        const v = JSON.parse(localStorage.getItem(KEY))
        if (v?.own) return v
    } catch { /* spoilt: from the beginning */ }
    return {own: before(), deck: null}
}

/** One's cards made before there were slots: their numbers as they were. */
function before() {
    try {
        const suits = {light: 'fire', tide: 'water', iron: 'earth', fog: 'air'}
        const {own} = JSON.parse(localStorage.getItem('duel-cards'))
        return Object.fromEntries(Object.entries(own).map(([k, {cost, beast: b, rules = [], ...card}]) => [k, {
            ...card,
            suit: suits[card.suit],
            beast: b && {...b, attack: {n: b.attack}, health: {n: b.health}, armor: {n: b.armor ?? 0}},
            rules: rules.map(r => ({
                ...r,
                ...(r.suit && {suit: suits[r.suit]}),
                ...(r.by?.of && {by: {...r.by, of: suits[r.by.of]}}),
            })),
        }]))
    } catch {
        return {}
    }
}

const keep = v => localStorage.setItem(KEY, JSON.stringify(v))
const ours = rules => Object.fromEntries(rules.cards.map((c, i) => [`${c.suit}-${c.slot}`, `s${i}`]))

function plan(v, rules, key) {
    const n = Number(key.slice(1))
    if (key[0] === 'o') return v.own[key.slice(1)]
    return rules.cards[n] && {...rules.cards[n], art: n}
}

/** What's in the slots, less what's no more (or of another element now). */
const slots = (v, rules) => Object.fromEntries(Object.entries(v.deck ?? ours(rules))
    .filter(([place, key]) => plan(v, rules, key)?.suit === place.split('-')[0]))

/** The deck as the server takes it. */
export function deck(rules) {
    const v = load()
    return Object.entries(slots(v, rules)).map(([place, key]) => ({
        slot: Number(place.split('-')[1]),
        card: key[0] === 's' ? Number(key.slice(1)) : v.own[key.slice(1)],
    }))
}

export function cardsPage(stage, rules, leave) {
    const v = load()
    const [least, most] = rules.deck
    let suit = SUITS[0]
    let picked = null // a card's key
    let from = null // the slot it's picked from
    let wrong = ''

    const tool = (name, onclick) => h('button', {type: 'button', onclick}, name)

    function set(next) {
        v.deck = next
        picked = from = null
        wrong = ''
        keep(v)
        list()
    }

    function list() {
        const now = slots(v, rules)
        const total = Object.keys(now).length
        const right = total >= least && total <= most
        const used = key => Object.values(now).filter(k => k === key).length
        const pick = (key, place = null) => {
            [picked, from] = picked === key && from === place ? [null, null] : [key, place]
            wrong = ''
            list()
        }

        /** The picked card into a slot; from a slot, the two change places. */
        const put = place => {
            if (!from && now[place] !== picked && used(picked) >= rules.copies) {
                wrong = t('Одна карта занимает не больше {n} слотов.', {n: rules.copies})
                return list()
            }
            const next = {...now}
            if (from) {
                if (next[place]) next[from] = next[place]
                else delete next[from]
            }
            next[place] = picked
            set(next)
        }

        const slot = n => {
            const place = `${suit}-${n}`
            const key = now[place]
            const ghost = !key && picked
            const shown = key ?? picked
            return h(`button.duel-slot${ghost ? '.ghost' : ''}${from === place ? '.picked' : ''}`, {
                type: 'button', disabled: !shown, 'aria-label': t('Слот {n}', {n}),
                onclick: () => picked && from !== place ? put(place) : pick(key, place),
            }, shown ? face(at(plan(v, rules, shown), n)) : h('i', {}, n))
        }

        const all = [
            ...Object.entries(v.own).map(([k, c]) => [`o${k}`, c]),
            ...rules.cards.map((c, i) => [`s${i}`, {...c, art: i}]),
        ].filter(([, c]) => c.suit === suit)
        const item = ([key, card]) => {
            const n = used(key)
            return h('div', {},
                h(`button.duel-plan${picked === key && !from ? '.picked' : ''}`, {type: 'button', onclick: () => pick(key)},
                    face(at(card, card.slot ?? 4))),
                h('div.duel-used', {}, n ? t('в слотах: {n}', {n}) : t('не в колоде')))
        }

        const card = picked && plan(v, rules, picked)
        const about = !card ? h('div.duel-about', {}, h('p', {}, t('Выберите карту, потом слот. Слот задаёт цену и силу карты.')))
            : h(`div.duel-about.${suit}`, {},
                h('b', {}, t(card.name)),
                ...lines(card).map(line => h('p', {}, line)),
                h('div.duel-buttons', {},
                    from && tool(t('Убрать из слота'), () => {
                        const next = {...now}
                        delete next[from]
                        set(next)
                    }),
                    picked[0] === 'o' && tool(t('Изменить'), () => edit(picked.slice(1), structuredClone(card))),
                    tool(t('Своя на основе'), () => {
                        const {slot: _, art: __, ...copy} = structuredClone(card)
                        edit(null, {...copy, name: `${card.name} 2`.slice(0, 40)})
                    }),
                    picked[0] === 'o' && tool(t('Удалить'), e => {
                        // Asked in place: the second press does it.
                        if (!e.target.classList.contains('sure')) {
                            e.target.classList.add('sure')
                            e.target.textContent = t('Точно?')
                            return
                        }
                        delete v.own[picked.slice(1)]
                        set(slots(v, rules))
                    })))

        const top = stage.querySelector('.duel-cards') ? scrollY : 0
        stage.replaceChildren(h('div.duel-cards', {},
            h('div.duel-top', {},
                h('h2', {}, t('Карты и колода')),
                h('span', {class: right ? '' : 'hurt', role: 'status'}, t('В колоде: {n}, нужно от {least} до {most}', {n: total, least, most})),
                tool(t('Готово'), leave)),
            h('div.duel-tabs', {}, ...SUITS.map(s => h(`button.${s}`, {
                type: 'button', 'aria-pressed': `${s === suit}`,
                onclick: () => {
                    suit = s
                    picked = from = null
                    wrong = ''
                    list()
                },
            }, `${t(SUIT[s])} · ${Object.keys(now).filter(p => p.startsWith(s)).length}`))),
            h('p.duel-dim', {}, t('Антагонист: {suit}. По нему удары и заклинания сильнее на {n}.', {suit: t(SUIT[OPPOSITE[suit]]), n: rules.opposed})),
            h('div.duel-slots', {}, ...Array.from({length: rules.slots}, (_, i) => slot(i + 1))),
            h('p.hurt', {role: 'alert'}, wrong),
            about,
            h('div.duel-buttons', {},
                h('button.main', {type: 'button', onclick: () => edit(null, blank())}, t('Создать карту')),
                tool(t('Очистить слоты стихии'), () => set(Object.fromEntries(Object.entries(now).filter(([p]) => !p.startsWith(suit))))),
                tool(t('Колода игры'), () => set(null))),
            h('div.duel-picks', {}, ...all.map(item))))
        scrollTo(0, top)
    }

    /** A plan's words: its formulas, not a slot's numbers. */
    function lines(card) {
        const b = card.beast
        return [b ? `${t('Урон')}: ${much(b.attack)} · ${t('Здоровье')}: ${much(b.health)}` : t('Заклинание'),
            ...words({...card, beast: b && {...b, of: null, armor: b.armor?.n || b.armor?.cost ? b.armor : null}})]
    }

    const blank = () => ({name: t('Новая карта'), suit, beast: {attack: {n: 1, cost: 1}, health: {n: 2, cost: 3}, armor: {n: 0}, swift: false, pierce: false, splash: false}, rules: []})

    /** The editor; `key` null: a new one. */
    function edit(key, card) {
        delete card.art
        card.rules ??= []
        if (card.beast) card.beast = {swift: false, pierce: false, splash: false, ...card.beast, armor: card.beast.armor ?? {n: 0}}
        let beast = card.beast ?? blank().beast // kept while it's a signal
        const slot = {n: 4} // the one it's shown in
        const shown = h('div.duel-shown.big')
        const said = h('ul.duel-formula')
        const code = h('textarea', {rows: 6, spellcheck: 'false', 'aria-label': t('Карта как JSON')})
        const bad = h('p.hurt', {role: 'alert'})
        const form = h('form', {onsubmit: e => {
            e.preventDefault()
            bad.textContent = card.beast || card.rules.length ? '' : t('Заклинанию нужен хотя бы один навык')
            if (bad.textContent) return
            const k = key ?? Date.now().toString(36)
            const now = slots(v, rules)
            v.own[k] = card
            if (key) v.deck = now
            keep(v)
            suit = card.suit
            // Ready to be put in a slot.
            picked = `o${k}`
            from = null
            list()
        }})

        function show() {
            shown.replaceChildren(face(at(card, slot.n)))
            said.replaceChildren(...lines(card).map(line => h('li', {}, line)))
            code.value = JSON.stringify(card)
        }
        const number = (o, k, min, max) => h('input', {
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
        }}, ...Object.entries(names).map(([k, name]) => h('option', {value: k, selected: k === `${now}`}, t(name))))
        const tick = k => h('input', {type: 'checkbox', checked: card.beast[k], onchange: e => {
            card.beast[k] = e.target.checked
            show()
        }})
        const field = (name, el) => h('label', {}, h('span', {}, t(name)), el)
        /** A number: its constant, and how it grows with the price. */
        const grown = (name, o) => [
            field(`${t(name)}: C`, number(o, 'n', -99, 99)),
            field('+ от цены', select(GROWS, o.cost ?? 0, x => {
                if (Number(x)) o.cost = Number(x)
                else delete o.cost
            })),
        ]

        /** A number's part of a supply. */
        const fed = by => [
            field('+ от запаса', select({'': 'нет', ...SUIT}, by.of ?? '', x => {
                if (x) Object.assign(by, {of: x, per: by.per ?? 2})
                else { delete by.of; delete by.per }
            }, true)),
            by.of && field('По 1 за каждые', number(by, 'per', 1, 9)),
        ]

        /** "If my supply is more or less than a number, or than the enemy's". */
        function condition(r) {
            const w = r.if
            const pick = field('Если мой запас', select({'': 'без условия', ...SUIT}, w?.suit ?? '', x => {
                if (!x) delete r.if
                else if (w) w.suit = x
                else r.if = {suit: x, more: true, foe: OPPOSITE[x]}
            }, true))
            if (!w) return [pick]
            return [pick,
                field('Сравнить', select({more: 'больше', less: 'меньше'}, w.more ? 'more' : 'less', x => w.more = x === 'more')),
                field('Чем', select({'': 'число', ...Object.fromEntries(SUITS.map(s => [s, `${t('у врага')}: ${t(SUIT[s])}`]))}, w.foe ?? '', x => {
                    if (x) { w.foe = x; delete w.than }
                    else { delete w.foe; w.than = {n: 3} }
                }, true)),
                ...(w.foe ? [] : grown('Число', w.than ??= {n: 3}))]
        }

        function rule(r, i) {
            const by = r.by
            const change = make => {
                const fresh = {on: r.on, do: make, ...(r.if && {if: r.if})}
                if (make !== 'beam') fresh.by = by ?? {n: 1}
                if (['hit', 'heal', 'might'].includes(make)) fresh.to = r.to && !(make === 'might' && r.to.endsWith('lamp')) ? r.to : make === 'hit' ? 'across' : 'own'
                if (make === 'supply') Object.assign(fresh, {foe: false, suit: null})
                card.rules[i] = fresh
            }
            const to = r.do === 'might' ? Object.fromEntries(Object.entries(TO).filter(([k]) => !k.endsWith('lamp'))) : TO
            return h('fieldset', {},
                card.beast && field('Когда', select(ON, r.on, x => r.on = x)),
                field('Что', select(DO, r.do, change, true)),
                r.to && field('Кому', select(to, r.to, x => r.to = x)),
                r.do === 'supply' && field('Чей', select({mine: 'свой', foe: 'чужой'}, r.foe ? 'foe' : 'mine', x => r.foe = x === 'foe')),
                r.do === 'supply' && field('Какой', select({'': 'каждый', ...SUIT}, r.suit ?? '', x => r.suit = x || null)),
                ...(by ? grown('Сколько', by) : []),
                ...(by ? fed(by) : []),
                ...condition(r),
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
                    field('Вид', select({beast: 'существо', signal: 'заклинание'}, b ? 'beast' : 'signal', x => {
                        if (x === 'beast') card.beast = beast
                        else {
                            beast = card.beast
                            card.beast = null
                            for (const r of card.rules) r.on = 'play'
                        }
                    }, true))),
                b && h('div.duel-fields', {}, ...grown('Урон', b.attack), ...fed(b.attack), ...grown('Здоровье', b.health), ...grown('Броня', b.armor),
                    field('Атакует сразу', tick('swift')), field('Лишний урон в маяк', tick('pierce')), field('Сплэш', tick('splash'))),
                h('h3', {}, t('Навыки')),
                ...card.rules.map(rule),
                card.rules.length < 6 && h('button', {type: 'button', onclick: () => {
                    card.rules.push({on: 'play', do: 'hit', to: 'across', by: {n: 1, cost: 1}})
                    draw()
                    show()
                }}, t('Добавить навык')),
                bad,
                h('div.duel-buttons', {},
                    h('button.main', {}, t('Сохранить')),
                    h('button', {type: 'button', onclick: list}, t('Отменить'))))
        }

        const range = h('input', {type: 'range', min: 1, max: rules.slots, value: slot.n, oninput: e => {
            slot.n = e.target.valueAsNumber
            show()
        }})
        stage.replaceChildren(h('div.duel-editor', {},
            h('div', {}, h('h2', {}, key ? t('Изменить карту') : t('Новая карта')), form),
            h('div.duel-side', {}, shown, field('Как она в слоте от 1 до 12', range), said, field('Карта как JSON', code),
                h('button', {type: 'button', onclick: () => {
                    try {
                        const got = JSON.parse(code.value)
                        if (!got.name || !SUITS.includes(got.suit)) throw 0
                        at(got, 1)
                        delete got.slot
                        edit(key, got)
                    } catch {
                        bad.textContent = t('Это не карта')
                    }
                }}, t('Взять из JSON')))))
        draw()
        show()
        scrollTo(0, 0)
    }

    list()
}
