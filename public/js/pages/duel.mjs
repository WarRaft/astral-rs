import {h, api} from '../dom.mjs'
import {t} from '../i18n.mjs'
import {defs} from './duel-art.mjs'
import {SUITS, SUIT, OPPOSITE, ON, face, much, words} from './duel-card.mjs'
import {cardsPage, deck} from './duel-cards.mjs'

// «Два маяка»: the duel's page. The server has the rules: it says which
// moves there are and what happened; the page plays that back.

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
            enter(await api('duel', {method: 'POST', body: JSON.stringify({bot, deck: deck(rules)})}))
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
                h('button', {onclick: () => open(false)}, t('Играть вдвоём')),
                h('button', {onclick: () => cardsPage(stage, rules, start)}, t('Карты и колода'))),
            h('p.duel-dim', {}, t('В вашей колоде карт: {n}. Машина играет такой же.', {n: deck(rules).length})),
            h('ul', {},
                h('li', {}, t('За ход одно действие: сыграть карту или пополнить один запас на 2. Потом ваши существа атакуют.')),
                h('li', {}, t('Существо бьёт того, кто напротив. Если там пусто, бьёт маяк. Новое существо ждёт один ход.')),
                h('li', {}, t('Существо в луче бьёт на 2 сильнее, чьё бы оно ни было. Луч сдвигается, когда сходили оба.')),
                h('li', {}, t('Огонь против Воды, Воздух против Земли, Солнце против Луны: по противоположной стихии удар и заклинание сильнее на {n}.', {n: rules.opposed})),
                h('li', {}, t('Цену карты задаёт её слот в колоде. Чем он дальше, тем карта дороже и сильнее.')),
                h('li', {}, t('Цифры на существе: урон и здоровье. С {n}-го хода маяки начинают гаснуть сами.', {n: rules.late})))))
    }

    const id = new URLSearchParams(location.search).get('duel')
    if (!id) return start()
    const token = sessionStorage.getItem(`duel-${id}`)
    if (token) return table(stage, rules, id, token, start)
    try {
        enter(await api(`duel/${encodeURIComponent(id)}/join`, {method: 'POST', body: JSON.stringify({deck: deck(rules)})}))
    } catch (e) {
        say(e.message)
    }
}

function table(stage, rules, id, token, leave) {
    let cards = [] // the duel's, told with its first view
    const headers = {'X-Duel': token}
    let view = null // what's drawn
    let picked = null // a place in the hand
    let busy = true
    let failed = ''
    let about = null // the card told of under the table

    // A card under the pointer (or the keyboard's focus) is told of below.
    const tell = e => {
        const card = e.target.closest?.('.duel-card, .duel-held')
        const told = card && (card.card ?? card.querySelector('.duel-card')?.card)
        if (!told || told === about) return
        about = told
        el.querySelector('.duel-about')?.replaceWith(info())
    }
    const el = h('div.duel-table', {onpointerover: tell, onfocusin: tell})
    stage.replaceChildren(el)

    const ask = (path, options = {}) => api(`duel/${encodeURIComponent(id)}${path}?after=${view?.seen ?? 0}`, {...options, headers})

    function info() {
        if (!about) return h('div.duel-about', {}, h('p', {}, t('Наведите на карту, чтобы прочитать о ней.')))
        const b = about.beast
        return h(`div.duel-about.${about.suit}`, {},
            h('b', {}, t(about.name)),
            h('p', {}, [t(SUIT[about.suit]), t('цена {n}', {n: about.cost}),
                b ? t('урон {a}, здоровье {b}', {a: much({n: b.attack, of: b.of, per: b.per}), b: b.health}) : t('заклинание')].join(' · ')),
            ...words(about).map(line => h('p', {}, line)),
            h('p.duel-dim', {}, t('По стихии «{suit}» бьёт на {n} сильнее.', {suit: t(SUIT[OPPOSITE[about.suit]]), n: rules.opposed})))
    }

    function keeper(i) {
        const s = view.sides[i]
        const mine = i === view.seat
        const turn = !view.waiting && view.winner === null && view.side === i
        return h(`div.duel-keeper.${mine ? 'me' : 'foe'}${turn ? '.turn' : ''}`, {'data-keeper': i},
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
                return h('div.duel-berth', {'data-berth': `${i}-${lane}`}, a && face(cards[a.card], a, view.sides[i].supply))
            }
            return h(`button.duel-lane${view.beam === lane ? '.beam' : ''}${move ? '.aim' : ''}`,
                {type: 'button', 'aria-disabled': `${!move}`, tabindex: move ? 0 : -1, 'aria-label': t('Линия {n}', {n: lane + 1}), onclick: () => act(move)},
                berth(view.seat), berth(foe))
        })
        const hand = view.hand.map((n, i) => {
            const can = !busy && plays(i).length > 0
            const card = face(cards[n], null, view.sides[view.seat].supply)
            return h(`button.duel-held${picked === i ? '.picked' : ''}`, {
                type: 'button', 'aria-disabled': `${!can}`,
                onclick: () => {
                    if (!can) return
                    const at_once = plays(i).find(m => m.lane === null)
                    if (picked === i && at_once) return act(at_once)
                    picked = picked === i ? null : i
                    draw()
                },
            }, card)
        })
        el.replaceChildren(
            h('div.duel-board', {},
                keeper(view.seat),
                h('div.duel-hand', {}, ...hand),
                h('div.duel-sea', {}, ...lanes),
                keeper(foe)),
            h('div.duel-hint', {role: 'status'}, h('span', {}, hint()), h('span', {}, t('Ход {n}', {n: view.turn})),
                h('button', {type: 'button', onclick: leave}, view.winner === null ? t('Выйти') : t('Новая партия'))),
            info())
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
            side.supply = side.supply.map(n => Math.min(n + 1, 99))
            draw()
            await sleep(250)
        } else if (e.ev === 'play') {
            const card = cards[e.card]
            side.supply[SUITS.indexOf(card.suit)] -= card.cost
            if (card.beast) {
                side.lanes[e.lane] = {card: e.card, attack: card.beast.attack, health: card.beast.health, fresh: !card.beast.swift}
                draw()
                at(e.side, e.lane).classList.add('arrive')
                await sleep(500)
            } else {
                draw()
                el.querySelector('.duel-sea').append(h('div.duel-cast', {}, face(cards[e.card])))
                await sleep(1100)
                el.querySelector('.duel-cast')?.remove()
            }
        } else if (e.ev === 'stock') {
            side.supply[SUITS.indexOf(e.suit)] += 2
            draw()
            await sleep(350)
        } else if (e.ev === 'fight') {
            at(e.side, e.lane).classList.add(e.side === view.seat ? 'lunge-right' : 'lunge-left')
            await sleep(220)
        } else if (e.ev === 'fire') {
            const place = at(e.side, e.lane)
            place.append(h('span.duel-fired', {}, t(ON[e.on])))
            place.classList.add('fired')
            await sleep(380)
        } else if (e.ev === 'supply') {
            side.supply = e.supply
            draw()
            await sleep(250)
        } else if (e.ev === 'attack') {
            const beast = side.lanes[e.lane]
            const n = e.attack - beast.attack
            beast.attack = e.attack
            draw()
            pop(at(e.side, e.lane), n)
            await sleep(350)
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
        cards = next.cards ?? cards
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
