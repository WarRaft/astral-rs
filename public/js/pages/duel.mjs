import {h, api} from '../dom.mjs'
import {t} from '../i18n.mjs'
import {defs, picture} from './duel-art.mjs'

// «Два маяка»: the duel's page. The server has the rules: it says which
// moves there are and what happened; the page plays that back.

const SUITS = ['light', 'tide', 'iron', 'fog']
const SUIT = {light: 'Свет', tide: 'Прилив', iron: 'Железо', fog: 'Туман'}

const PLAY = {
    hit_lane: 'Наносит {n} урона существу напротив.',
    hit_fleet: 'Наносит {n} урона всем существам врага.',
    hit_lamp: 'Маяк врага теряет {n}.',
    heal_lamp: 'Ваш маяк получает {n}.',
    heal_fleet: 'Лечит ваших существ на {n}.',
    drain: 'Враг теряет по {n} каждого запаса.',
    draw: 'Возьмите карт: {n}.',
    beam: 'Луч поворачивается на выбранную линию.',
}

function words(card) {
    const say = ops => ops.map(o => t(PLAY[o.op], {n: o.n}))
    const b = card.beast
    return [
        b?.swift && t('Атакует сразу.'),
        b?.armor && t('Броня {n}.', {n: b.armor}),
        b?.pierce && t('Лишний урон уходит в маяк.'),
        ...say(card.play),
        card.each.length && t('Каждый ваш ход:') + ' ' + say(card.each).join(' '),
    ].filter(Boolean).join(' ')
}

const sleep = ms => new Promise(r => setTimeout(r, ms))

export async function duel(main) {
    document.title = t('Два маяка')
    const root = h('div.duel')
    main.replaceChildren(root)
    root.insertAdjacentHTML('beforeend', defs())
    const stage = h('div')
    root.append(stage)
    const say = text => stage.replaceChildren(h('div.duel-intro', {}, h('p', {}, text), h('button', {onclick: () => start()}, t('К началу'))))

    let rules
    try {
        rules = await api('duel/cards')
    } catch (e) {
        return say(e.message)
    }

    const address = id => {
        const url = new URL(location.href)
        if (id) url.searchParams.set('duel', id)
        else url.searchParams.delete('duel')
        return url
    }
    const enter = ({id, token}) => {
        // The tab's: two tabs of one browser are two players.
        sessionStorage.setItem(`duel-${id}`, token)
        history.replaceState(history.state, '', address(id))
        table(stage, rules, id, token, start)
    }
    const open = async bot => {
        try {
            enter(await api('duel', {method: 'POST', body: JSON.stringify({bot})}))
        } catch (e) {
            say(e.message)
        }
    }

    function start() {
        history.replaceState(history.state, '', address())
        stage.replaceChildren(h('div.duel-intro', {},
            h('h1', {}, t('Два маяка')),
            h('p', {}, t('Два смотрителя делят один пролив. Погасите чужой маяк раньше, чем погаснет ваш.')),
            h('div.duel-buttons', {},
                h('button.main', {onclick: () => open(true)}, t('Играть с машиной')),
                h('button', {onclick: () => open(false)}, t('Играть вдвоём'))),
            h('ul', {},
                h('li', {}, t('За ход одно действие: сыграть карту или пополнить один запас на 2. Потом ваши существа атакуют.')),
                h('li', {}, t('Существо бьёт того, кто напротив. Если там пусто, бьёт маяк. Новое существо ждёт один ход.')),
                h('li', {}, t('Существо в луче бьёт на 2 сильнее, чьё бы оно ни было. Луч сдвигается, когда сходили оба.')),
                h('li', {}, t('Цифры на существе: урон и здоровье. С {n}-го хода маяки начинают гаснуть сами.', {n: rules.late})))))
    }

    const id = new URLSearchParams(location.search).get('duel')
    if (!id) return start()
    const token = sessionStorage.getItem(`duel-${id}`)
    if (token) return table(stage, rules, id, token, start)
    try {
        enter(await api(`duel/${encodeURIComponent(id)}/join`, {method: 'POST'}))
    } catch (e) {
        say(e.message)
    }
}

function table(stage, rules, id, token, leave) {
    const {cards} = rules
    const headers = {'X-Duel': token}
    let view = null // what's drawn
    let picked = null // a place in the hand
    let busy = true
    let failed = ''

    const el = h('div.duel-table')
    stage.replaceChildren(el)

    const ask = (path, options = {}) => api(`duel/${encodeURIComponent(id)}${path}?after=${view?.seen ?? 0}`, {...options, headers})

    /** A card's face, in the hand or (afloat: its health now) in a lane. */
    function face(n, afloat) {
        const card = cards[n]
        const b = card.beast
        const el = h(`div.duel-card.${card.suit}`, {title: `${t(card.name)}. ${words(card)}`})
        el.innerHTML = picture(n, card.suit)
        if (!afloat) el.append(h('b.duel-cost', {}, card.cost))
        if (b) el.append(h('b.duel-stats', {}, `${b.attack}–`, h('span', {class: afloat && afloat.health < b.health ? 'hurt' : ''}, afloat?.health ?? b.health)))
        el.append(h('div.duel-name', {}, t(card.name)))
        if (!afloat) el.append(h('div.duel-words', {}, words(card)))
        else if (afloat.fresh) el.classList.add('fresh')
        return el
    }

    function keeper(i) {
        const s = view.sides[i]
        const mine = i === view.seat
        const turn = !view.waiting && view.winner === null && view.side === i
        return h(`div.duel-keeper${turn ? '.turn' : ''}`, {'data-keeper': i},
            h('span.duel-who', {}, mine ? t('Вы') : view.bot ? t('Машина') : t('Соперник')),
            h('span.duel-flame', {title: t('Огонь маяка')},
                h('i', {style: `width:${s.flame / rules.flame * 100}%`}), h('b', {}, s.flame)),
            h('span.duel-supplies', {}, ...SUITS.map((suit, n) => {
                const move = mine && !busy && view.moves.find(m => m.do === 'stock' && m.suit === suit)
                return h(`button.duel-supply.${suit}`, {
                    type: 'button', disabled: !move, title: move ? t('Пополнить на 2 вместо карты') : t(SUIT[suit]),
                    onclick: () => act(move),
                }, `${t(SUIT[suit])} `, h('b', {}, s.supply[n]), move && h('small', {}, '+2'))
            })),
            !mine && h('span.duel-count', {}, t('Карт: {n}', {n: s.cards})))
    }

    function hint() {
        if (failed) return failed
        if (view.winner !== null) return view.winner === view.seat ? t('Пролив ваш. Чужой маяк погас.') : t('Ваш маяк погас.')
        if (view.side !== view.seat) return t('Ход соперника…')
        if (busy) return '…'
        if (picked === null) return t('Выберите карту или пополните запас.')
        return plays(picked)[0]?.lane === null ? t('Нажмите на карту ещё раз, чтобы сыграть.') : t('Выберите линию.')
    }

    const plays = i => view.moves.filter(m => m.do === 'play' && m.hand === i)

    function draw() {
        if (view.waiting) {
            el.replaceChildren(h('div.duel-intro', {},
                h('h1', {}, t('Ждём соперника')),
                h('p', {}, t('Откройте эту ссылку во втором окне или передайте её тому, с кем играете:')),
                h('input', {readonly: true, value: location.href, onfocus: e => e.target.select()}),
                h('div.duel-buttons', {}, h('button', {onclick: leave}, t('Отменить')))))
            return
        }
        const foe = 1 - view.seat
        const aims = busy || picked === null ? [] : plays(picked).filter(m => m.lane !== null)
        const lanes = [0, 1, 2, 3].map(lane => {
            const move = aims.find(m => m.lane === lane)
            const berth = i => {
                const a = view.sides[i].lanes[lane]
                return h('div.duel-berth', {'data-berth': `${i}-${lane}`}, a && face(a.card, a))
            }
            return h(`button.duel-lane${view.beam === lane ? '.beam' : ''}${move ? '.aim' : ''}`,
                {type: 'button', disabled: !move, 'aria-label': t('Линия {n}', {n: lane + 1}), onclick: () => act(move)},
                berth(foe), berth(view.seat))
        })
        const hand = view.hand.map((n, i) => {
            const can = !busy && plays(i).length > 0
            const card = face(n)
            return h(`button.duel-held${picked === i ? '.picked' : ''}`, {
                type: 'button', disabled: !can,
                onclick: () => {
                    const at_once = plays(i).find(m => m.lane === null)
                    if (picked === i && at_once) return act(at_once)
                    picked = picked === i ? null : i
                    draw()
                },
            }, card)
        })
        el.replaceChildren(
            keeper(foe),
            h('div.duel-sea', {}, ...lanes),
            keeper(view.seat),
            h('div.duel-hint', {role: 'status'}, h('span', {}, hint()), h('span', {}, t('Ход {n}', {n: view.turn})),
                h('button', {type: 'button', onclick: leave}, view.winner === null ? t('Выйти') : t('Новая партия'))),
            h('div.duel-hand', {}, ...hand))
    }

    const at = (side, lane) => el.querySelector(`[data-berth="${side}-${lane}"]`)

    /** A number flying off a place: what it lost or got. */
    function pop(place, n) {
        if (!place || !n) return
        const tag = h(`span.duel-pop${n > 0 ? '.good' : ''}`, {}, n > 0 ? `+${n}` : n)
        place.append(tag)
        place.classList.add(n > 0 ? 'mended' : 'struck')
    }

    /** One event put into the view and shown. */
    async function play(e) {
        const side = view.sides[e.side]
        if (e.ev === 'turn') {
            Object.assign(view, {side: e.side, turn: e.turn})
            side.supply = side.supply.map(n => n + 1)
            draw()
            await sleep(250)
        } else if (e.ev === 'play') {
            const card = cards[e.card]
            side.supply[SUITS.indexOf(card.suit)] -= card.cost
            if (card.beast) {
                side.lanes[e.lane] = {card: e.card, health: card.beast.health, fresh: !card.beast.swift}
                draw()
                at(e.side, e.lane).classList.add('arrive')
                await sleep(500)
            } else {
                draw()
                el.querySelector('.duel-sea').append(h('div.duel-cast', {}, face(e.card)))
                await sleep(1100)
                el.querySelector('.duel-cast')?.remove()
            }
        } else if (e.ev === 'stock') {
            side.supply[SUITS.indexOf(e.suit)] += 2
            draw()
            await sleep(350)
        } else if (e.ev === 'fight') {
            at(e.side, e.lane).classList.add(e.side === view.seat ? 'lunge-up' : 'lunge-down')
            await sleep(220)
        } else if (e.ev === 'health') {
            const beast = side.lanes[e.lane]
            const n = e.health - beast.health
            beast.health = e.health
            draw()
            pop(at(e.side, e.lane), n)
            if (e.health <= 0) at(e.side, e.lane).classList.add('sink')
            await sleep(480)
            if (e.health <= 0) side.lanes[e.lane] = null
            draw()
        } else if (e.ev === 'flame') {
            const n = e.flame - side.flame
            side.flame = e.flame
            draw()
            pop(el.querySelector(`[data-keeper="${e.side}"]`), n)
            await sleep(480)
        } else if (e.ev === 'beam') {
            view.beam = e.lane
            draw()
            await sleep(300)
        }
    }

    /** What the server says now: the news played, then the view as it is. */
    async function take(next) {
        // Just come (or back after a reload), or the other just has: nothing to play back.
        if (view && !view.waiting) {
            busy = true
            for (const e of next.events) {
                if (!el.isConnected) return
                await play(e)
            }
        }
        view = next
        busy = false
        draw()
    }

    async function act(move) {
        if (busy || !move) return
        busy = true
        failed = ''
        if (move.do === 'play') view.hand = view.hand.filter((_, i) => i !== move.hand)
        picked = null
        try {
            await take(await ask('/move', {method: 'POST', body: JSON.stringify(move)}))
        } catch (e) {
            failed = e.message
            // As it is there, whatever came of the move.
            view = null
            await ask('').then(take, () => {})
        }
    }

    /** Alone against the machine nothing comes by itself; a player's move does. */
    async function watch() {
        while (el.isConnected) {
            const mine = view && !view.waiting && view.side === view.seat
            if (!view || (!mine && !busy && view.winner === null)) {
                try {
                    const next = await ask('')
                    if (!view || next.seen !== view.seen || next.waiting !== view.waiting) await take(next)
                    if (failed) {
                        failed = ''
                        draw()
                    }
                } catch (e) {
                    if (e.status) {
                        stage.replaceChildren(h('div.duel-intro', {}, h('p', {}, e.message), h('button', {onclick: leave}, t('К началу'))))
                        return
                    }
                    // The net gone: asked again.
                    failed = t('Нет связи, пробую снова…')
                    if (view) draw()
                }
            }
            await sleep(1000)
        }
    }
    watch()
}
