import {h} from '../dom.mjs'
import {t} from '../i18n.mjs'
import {COLORS, COLOR, FEELING, OPPOSITE, HUE, GROWS, GENDERS, MANY, ON, DO, TO, at, may, face, mood, much, nature, natures, suits, title, words} from './duel-card.mjs'

// The cards: the deck put together, one's own cards made. Kept in the
// browser: `own` the plans by a key, `deck` what's in each place
// ("red-3": "s0", the game's first, or "o<key>", one's own; "s0.2" with the
// trait 2); none: the game's deck.

const KEY = 'dream-deck'

function load() {
    try {
        const v = JSON.parse(localStorage.getItem(KEY))
        if (v?.own) return v
    } catch { /* spoilt: from the beginning */ }
    return {own: before(), deck: null}
}

/** One's cards made when they had an element: the emotions' colors in its place. */
function before() {
    const colors = {fire: 'red', water: 'green', air: 'orange', earth: 'violet', sun: 'yellow', moon: 'blue'}
    const targets = {my_lamp: 'my_sleep', foe_lamp: 'foe_sleep'}
    try {
        const {own} = JSON.parse(localStorage.getItem('duel-deck'))
        return Object.fromEntries(Object.entries(own).map(([k, {suit, beast, rules = [], name}]) => {
            const hue = s => s === suit ? 'own' : colors[s] === OPPOSITE[colors[suit]] ? 'opposite' : colors[s]
            const fed = by => by.of ? {...by, of: hue(by.of)} : by
            return [k, {
                name, gender: 'm',
                beast: beast && {...beast, attack: fed(beast.attack)},
                rules: rules.map(({suit: s, ...r}) => ({
                    ...r,
                    ...(r.do === 'beam' && {do: 'moon'}),
                    ...(r.do === 'supply' && {color: s ? hue(s) : null}),
                    ...(targets[r.to] && {to: targets[r.to]}),
                    ...(r.by && {by: fed(r.by)}),
                    ...(r.if && {if: {
                        color: hue(r.if.suit), more: r.if.more,
                        ...(r.if.foe ? {foe: hue(r.if.foe)} : {than: r.if.than}),
                    }}),
                })),
            }]
        }))
    } catch {
        return {}
    }
}

const keep = v => localStorage.setItem(KEY, JSON.stringify(v))
const ours = rules => Object.fromEntries(rules.cards.flatMap((c, i) => c.place ? [[`${c.place.color}-${c.place.slot}`, bear(`s${i}`, c.trait)]] : []))

/** A key taken apart: the card's own, its trait's number or undefined. */
const bare = key => key.split('.')[0]
const trait = key => key.includes('.') ? Number(key.split('.')[1]) : undefined
const bear = (key, n) => bare(key) + (n === undefined || n === null ? '' : `.${n}`)

function plan(v, rules, key) {
    key = bare(key)
    return key[0] === 'o' ? v.own[key.slice(1)] : rules.cards[Number(key.slice(1))]
}

/** What's in the places, less what's no more: cards, and traits of cards changed since. */
const slots = (v, rules) => Object.fromEntries(Object.entries(v.deck ?? ours(rules)).flatMap(([place, key]) => {
    const card = plan(v, rules, key)
    return card ? [[place, suits(card, trait(key)) ? key : bare(key)]] : []
}))

/** The deck as the server takes it. */
export function deck(rules) {
    const v = load()
    return Object.entries(slots(v, rules)).map(([place, key]) => ({
        color: place.split('-')[0],
        slot: Number(place.split('-')[1]),
        card: key[0] === 's' ? Number(bare(key).slice(1)) : plan(v, rules, key),
        trait: trait(key),
    }))
}

export function cardsPage(stage, rules, leave) {
    const v = load()
    const [least, most] = rules.deck
    let color = COLORS[0]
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

    /** The pair of colors a card is in twice, if any: it may be once in one of the two. */
    function twice(deck) {
        const seen = new Set()
        for (const [place, whole] of Object.entries(deck)) {
            const key = bare(whole)
            const c = place.split('-')[0]
            for (const one of [c, OPPOSITE[c]]) {
                if (seen.has(`${one} ${key}`)) {
                    return t('«{name}» уже есть в паре {a} — {b}. На пару цветов карта одна.', {
                        name: t(plan(v, rules, key).name), a: t(COLOR[c]), b: t(COLOR[OPPOSITE[c]]),
                    })
                }
            }
            seen.add(`${c} ${key}`)
        }
        return ''
    }

    function list() {
        const now = slots(v, rules)
        const total = Object.keys(now).length
        const spoilt = twice(now)
        const right = total >= least && total <= most && !spoilt
        const used = key => Object.values(now).filter(k => bare(k) === key).length
        const pick = (key, place = null) => {
            [picked, from] = picked === key && from === place ? [null, null] : [key, place]
            wrong = ''
            list()
        }

        /** The picked card into a slot; from a slot, the two change places. */
        const placed = place => {
            const next = {...now}
            if (from) {
                if (next[place]) next[from] = next[place]
                else delete next[from]
            }
            next[place] = picked
            return next
        }
        const put = place => {
            const next = placed(place)
            wrong = twice(next)
            // A deck spoilt already may still be mended step by step.
            if (wrong && !spoilt) return list()
            set(next)
        }

        const slot = n => {
            const place = `${color}-${n}`
            const key = now[place]
            const ghost = !key && picked && !twice(placed(place))
            const shown = key ?? (ghost ? picked : null)
            return h(`button.duel-slot${ghost ? '.ghost' : ''}${from === place ? '.picked' : ''}`, {
                type: 'button', disabled: !shown, 'aria-label': t('Место {n}', {n}),
                onclick: () => picked && from !== place ? put(place) : pick(key, place),
            }, shown ? face(at(plan(v, rules, shown), color, n, trait(shown))) : h('i', {}, n))
        }

        const all = [
            ...Object.entries(v.own).map(([k, c]) => [`o${k}`, c]),
            ...rules.cards.map((c, i) => [`s${i}`, c]),
        ]
        /** A card of no place yet: its own name; its numbers of the fourth slot. */
        const plain = card => {
            const el = face(at(card, color, 4))
            el.querySelector('.duel-name').textContent = t(card.name)
            el.querySelector('.duel-cost').remove()
            return el
        }
        const item = ([key, card]) => {
            const n = used(key)
            return h('div', {},
                h(`button.duel-plan${picked === key && !from ? '.picked' : ''}`, {type: 'button', onclick: () => pick(key)},
                    plain(card)),
                h('div.duel-used', {}, n ? t('мест: {n} из 3', {n}) : t('не в колоде')))
        }

        const card = picked && plan(v, rules, picked)
        /** The traits for the beast picked in its place: one of another beast's comes over from it. */
        const traits = () => {
            const has = trait(picked)
            const given = Object.entries(now).filter(([, k]) => trait(k) !== undefined)
            const give = n => {
                const next = {...now}
                for (const [p, k] of given) if (trait(k) === n) next[p] = bare(k)
                const place = from
                next[place] = bear(picked, n === has ? undefined : n)
                set(next)
                pick(next[place], place)
            }
            return h('div.duel-traits', {},
                h('p', {}, t('Черта. В колоде их {n} из {most}, все разные.', {n: given.length, most: rules.natures})),
                ...natures().map((one, n) => {
                    const at = given.find(([p, k]) => p !== from && trait(k) === n)
                    const full = given.length >= rules.natures && has === undefined && !at
                    const fits = suits(card, n)
                    return h('button', {type: 'button', 'aria-pressed': `${has === n}`, disabled: !fits || full, onclick: () => give(n)},
                        h('b', {}, t(one.names[GENDERS.indexOf(card.gender)])), h('span', {}, nature(n)),
                        h('small', {}, !fits ? t('уже умеет') : at ? t('сейчас: {name}. Перейдёт сюда', {name: t(plan(v, rules, at[1]).name)}) : full ? t('все {n} розданы', {n: rules.natures}) : ''))
                }))
        }
        const about = !card ? h('div.duel-about', {}, h('p', {}, t('Выберите карту, потом место. Цвет даёт ей чувство, номер — цену и силу. Выберите существо на его месте, чтобы дать ему черту. Одну карту можно поставить трижды: по разу на пару цветов-антагонистов.')))
            : h(`div.duel-about.${color}`, {},
                h('b', {}, from ? title(at(card, from.split('-')[0], Number(from.split('-')[1]), trait(picked))) : t(card.name)),
                ...lines(card).map(line => h('p', {}, line)),
                from && card.beast && traits(),
                ...(from ? [] : Object.entries(now)).filter(([p, k]) => bare(k) === picked && [color, OPPOSITE[color]].includes(p.split('-')[0])).map(([p]) =>
                    h('p.duel-dim', {}, t('Уже стоит: {color}, место {n}. На пару цветов-антагонистов карта одна.', {color: t(COLOR[p.split('-')[0]]), n: p.split('-')[1]}))),
                h('div.duel-buttons', {},
                    from && tool(t('Убрать с места'), () => {
                        const next = {...now}
                        delete next[from]
                        set(next)
                    }),
                    picked[0] === 'o' && tool(t('Изменить'), () => edit(bare(picked).slice(1), structuredClone(card))),
                    tool(t('Своя на основе'), () => {
                        const {place: _, art: __, trait: ___, ...copy} = structuredClone(card)
                        edit(null, {...copy, name: `${card.name} 2`.slice(0, 40)})
                    }),
                    picked[0] === 'o' && tool(t('Удалить'), e => {
                        // Asked in place: the second press does it.
                        if (!e.target.classList.contains('sure')) {
                            e.target.classList.add('sure')
                            e.target.textContent = t('Точно?')
                            return
                        }
                        delete v.own[bare(picked).slice(1)]
                        set(slots(v, rules))
                    })))

        const top = stage.querySelector('.duel-cards') ? scrollY : 0
        stage.replaceChildren(h('div.duel-cards', {},
            h('div.duel-top', {},
                h('h2', {}, t('Карты и колода')),
                h('span', {class: right ? '' : 'hurt', role: 'status'}, t('В колоде: {n} из {most}', {n: total, most})),
                tool(t('Готово'), leave)),
            h('div.duel-tabs', {}, ...COLORS.map(s => h(`button.${s}`, {
                type: 'button', 'aria-pressed': `${s === color}`,
                onclick: () => {
                    color = s
                    // The card picked stays: it may go to any color.
                    wrong = ''
                    list()
                },
            }, `${t(COLOR[s])} · ${Object.keys(now).filter(p => p.startsWith(s)).length}`))),
            h('p.duel-dim', {}, t('Чувство: {feeling}. Антагонист: {color}, {foe}. По нему удары и заклинания сильнее на {n}.', {
                feeling: t(FEELING[color]), color: t(COLOR[OPPOSITE[color]]), foe: t(FEELING[OPPOSITE[color]]), n: rules.opposed,
            })),
            h(`div.duel-strengths.${color}`, {}, ...rules.strengths.map((last, i) => {
                const first = (rules.strengths[i - 1] ?? 0) + 1
                const m = mood(color, last)
                const adds = [
                    m.attack && `${t('урон')} +${m.attack}`, m.health && `${t('здоровье')} +${m.health}`, m.armor && `${t('броня')} +${m.armor}`,
                    ...words({beast: {}, rules: m.beast, color}),
                ].filter(Boolean)
                return h('div.duel-strength', {style: `--many: ${last - first + 1}`},
                    h('p', {}, h('b', {}, t(m.names[0])), ` ${first}–${last}. ${adds.join('; ')}`),
                    ...Array.from({length: last - first + 1}, (_, k) => slot(first + k)))
            })),
            h('p.hurt', {role: 'alert'}, wrong || spoilt),
            about,
            h('div.duel-buttons', {},
                h('button.main', {type: 'button', onclick: () => edit(null, blank())}, t('Создать карту')),
                tool(t('Очистить цвет'), () => set(Object.fromEntries(Object.entries(now).filter(([p]) => !p.startsWith(color))))),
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

    const blank = () => ({name: t('Новая карта'), gender: 'f', beast: {attack: {n: 1, cost: 1}, health: {n: 2, cost: 3}, armor: {n: 0}, swift: false, pierce: false, splash: false, leech: false}, rules: []})

    /** The editor; `key` null: a new one. */
    function edit(key, card) {
        delete card.art
        card.gender ??= 'm'
        card.rules ??= []
        if (card.beast) card.beast = {swift: false, pierce: false, splash: false, leech: false, ...card.beast, armor: card.beast.armor ?? {n: 0}}
        let beast = card.beast ?? blank().beast // kept while it's a signal
        const slot = {n: 4, color} // the place it's shown in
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
            color = slot.color
            // Ready to be put in a place.
            picked = `o${k}`
            from = null
            list()
        }})

        function show() {
            shown.replaceChildren(face(at(card, slot.color, slot.n)))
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
            field('+ от запаса', select({'': 'нет', ...HUE}, by.of ?? '', x => {
                if (x) Object.assign(by, {of: x, per: by.per ?? 2})
                else { delete by.of; delete by.per }
            }, true)),
            by.of && field('По 1 за каждые', number(by, 'per', 1, 9)),
            field('+ за убитого', select(Object.fromEntries(Array.from({length: 10}, (_, n) => [n, n ? `${n}` : 'нет'])), by.slain ?? 0, x => {
                if (Number(x)) by.slain = Number(x)
                else delete by.slain
            })),
        ]

        /** "If my supply is more or less than a number, or than the enemy's". */
        function condition(r) {
            const w = r.if
            const pick = field('Если мой запас', select({'': 'без условия', ...HUE}, w?.color ?? '', x => {
                if (!x) delete r.if
                else if (w) w.color = x
                else r.if = {color: x, more: true, foe: x === 'own' ? 'opposite' : x === 'opposite' ? 'own' : OPPOSITE[x]}
            }, true))
            if (!w) return [pick]
            return [pick,
                field('Сравнить', select({more: 'больше', less: 'меньше'}, w.more ? 'more' : 'less', x => w.more = x === 'more')),
                field('Чем', select({'': 'число', ...Object.fromEntries(Object.entries(HUE).map(([s, name]) => [s, `${t('у врага')}: ${t(name)}`]))}, w.foe ?? '', x => {
                    if (x) { w.foe = x; delete w.than }
                    else { delete w.foe; w.than = {n: 3} }
                }, true)),
                ...(w.foe ? [] : grown('Число', w.than ??= {n: 3}))]
        }

        /** Whom an act may be done to: only a hit and a heal reach the sleep, and the healthiest is never a ghost. */
        const aims = act => Object.fromEntries(Object.entries(TO).filter(([k]) =>
            (act === 'hit' || act === 'heal' || !k.endsWith('sleep')) && (act !== 'fade' || !k.endsWith('est'))))

        function rule(r, i) {
            const by = r.by
            const change = make => {
                const fresh = {on: r.on, do: make, ...(r.if && {if: r.if})}
                if (!['moon', 'fade', 'betray'].includes(make)) fresh.by = by ?? {n: 1}
                if (['hit', 'heal', 'might', 'armor', 'kill', 'fade', 'betray'].includes(make)) fresh.to = r.to in aims(make) ? r.to : make === 'might' || make === 'armor' || make === 'heal' ? 'own' : 'across'
                if (r.many && fresh.to in MANY) fresh.many = r.many
                if (make === 'supply') Object.assign(fresh, {foe: false, color: null})
                card.rules[i] = fresh
            }
            const to = aims(r.do)
            return h('fieldset', {},
                card.beast && field('Когда', select(ON, r.on, x => {
                    r.on = x
                    if (!may(r.do, x)) change('might')
                }, true)),
                field('Что', select(Object.fromEntries(Object.entries(DO).filter(([k]) => may(k, r.on))), r.do, change, true)),
                r.to && field('Кому', select(to, r.to, x => {
                    r.to = x
                    if (!(x in MANY)) delete r.many
                }, true)),
                r.to in MANY && field('Сколько их', select({1: '1', 2: '2', 3: '3', 4: '4', 5: '5', 6: '6'}, r.many ?? 1, x => {
                    if (x === '1') delete r.many
                    else r.many = Number(x)
                })),
                r.do === 'supply' && field('Чей', select({mine: 'свой', foe: 'чужой'}, r.foe ? 'foe' : 'mine', x => r.foe = x === 'foe')),
                r.do === 'supply' && field('Какой', select({'': 'каждый', ...HUE}, r.color ?? '', x => r.color = x || null)),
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
                    field('Род', select({m: 'он', f: 'она', n: 'оно', p: 'они'}, card.gender, x => card.gender = x)),
                    field('Вид', select({beast: 'существо', signal: 'заклинание'}, b ? 'beast' : 'signal', x => {
                        if (x === 'beast') card.beast = beast
                        else {
                            beast = card.beast
                            card.beast = null
                            card.rules = card.rules.filter(r => may(r.do, 'play'))
                            for (const r of card.rules) r.on = 'play'
                        }
                    }, true))),
                b ? h('div.duel-fields', {}, ...grown('Урон', b.attack), ...fed(b.attack), ...grown('Здоровье', b.health), ...grown('Броня', b.armor),
                    field('Атакует сразу', tick('swift')), field('Лишний урон в сон', tick('pierce')), field('Сплэш', tick('splash')), field('Вампиризм', tick('leech'))) : '',
                h('h3', {}, t('Навыки')),
                ...card.rules.map(rule),
                card.rules.length >= 6 ? '' : h('button', {type: 'button', onclick: () => {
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
            h('div.duel-side', {}, shown, field('Какой она будет: цвет', select(COLOR, slot.color, x => slot.color = x)), field('и место от 1 до 12', range), said, field('Карта как JSON', code),
                h('button', {type: 'button', onclick: () => {
                    try {
                        const got = JSON.parse(code.value)
                        if (!got.name) throw 0
                        at(got, 'red', 1)
                        delete got.place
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
