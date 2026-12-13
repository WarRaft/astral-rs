import {h, api} from '../dom.mjs'
import {t} from '../i18n.mjs'
import {defs} from './duel-art.mjs'
import {COLORS, COLOR, FEELING, OPPOSITE, ON, face, learn, much, shield, title, words} from './duel-card.mjs'
import {cardsPage, deck} from './duel-cards.mjs'
import {chronicle} from './duel-log.mjs'

// «Чужой сон»: the duel's page. The server has the rules: it says which
// moves there are and what happened; the page plays that back.

const wait = ms => new Promise(r => setTimeout(r, ms))

export async function duel(main) {
    document.title = t('Чужой сон')
    const root = h('div.duel')
    main.replaceChildren(root)
    root.insertAdjacentHTML('beforeend', defs())
    const stage = h('div')
    root.append(stage)
    const say = text => stage.replaceChildren(h('div.duel-intro', {}, h('p', {}, text), h('button', {onclick: () => start()}, t('К началу'))))

    let rules
    try {
        learn(rules = await api('duel/cards'))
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
    const open = async against => {
        try {
            enter(await api('duel', {method: 'POST', body: JSON.stringify({...against, deck: deck(rules)})}))
        } catch (e) {
            say(e.message)
        }
    }

    function start() {
        history.replaceState(history.state, '', address())
        stage.replaceChildren(h('div.duel-intro', {},
            h('h1', {}, t('Чужой сон')),
            h('p', {}, t('Двое видят один сон. Существа в нём сотканы из чувств. Кто проснётся первым, тот проиграл.')),
            h('div.duel-buttons', {},
                h('button.main', {onclick: () => open({bot: true})}, t('Играть с машиной')),
                h('button', {onclick: () => open({any: true})}, t('Случайный соперник')),
                h('button', {onclick: () => open({})}, t('Играть с другом')),
                h('button', {onclick: () => cardsPage(stage, rules, start)}, t('Карты и колода'))),
            h('p.duel-dim', {}, t('В вашей колоде карт: {n}. Машина играет такой же. С другом и с машиной можно играть любыми своими картами, со случайным соперником — только картами игры, и на ход там минута.', {n: deck(rules).length})),
            h('ul', {},
                h('li', {}, t('За ход одно действие: сыграть карту или пополнить один запас на 2. Потом ваши существа атакуют.')),
                h('li', {}, t('Существо бьёт того, кто напротив. Если там пусто, бьёт по сну врага. Новое существо ждёт один ход.')),
                h('li', {}, t('Существо в лунном свете бьёт на 2 сильнее, чьё бы оно ни было. Луна сдвигается, когда сходили оба.')),
                h('li', {}, t('Гнев против страха, радость против печали, доверие против отвращения: по цвету-антагонисту удар и заклинание сильнее на {n}.', {n: rules.opposed})),
                h('li', {}, t('Погибшее существо остаётся призраком с отрицательным здоровьем. Призрак не дерётся и не закрывает сон. Вылечите его выше нуля, и он оживёт. Любой урон по его месту или новое существо на нём отправят призрака в забвение.')),
                h('li', {}, t('«Пока на поле» действует, пока существо живо. Одинаковые усиления складываются. Щит с цифрой — броня: каждый удар слабее на столько.')),
                h('li', {}, t('Место в колоде решает, какой будет карта: цвет даёт ей чувство, номер — цену и силу. Одна и та же Сова бывает Скучной и Ужасной.')),
                h('li', {}, t('Существу в колоде можно дать черту: Сильная скучная сова. Черта что-то прибавляет и что-то отнимает. Черт в колоде до {n}, все разные.', {n: rules.natures})),
                h('li', {}, t('Цифры на существе: урон и здоровье. С {n}-го хода сон тает сам.', {n: rules.late})))))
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
    let until = null // when the move's time is up, if it has any
    let sure = 0 // till when a second press of «Выйти» gives the duel up

    // A card under the pointer (or the keyboard's focus) is told of below.
    const tell = e => {
        const card = e.target.closest?.('.duel-card, .duel-held, .duel-said')
        const told = card && (card.card ?? card.querySelector('.duel-card')?.card)
        if (!told || told === about) return
        about = told
        el.querySelector('.duel-about')?.replaceWith(info())
    }
    const log = chronicle(rules.opposed)
    const el = h('div.duel-table', {onpointerover: tell, onfocusin: tell})
    stage.replaceChildren(el)

    const ask = (path, options = {}) => api(`duel/${encodeURIComponent(id)}${path}?after=${view?.seen ?? 0}`, {...options, headers})

    /** Out of a stranger's duel is out for good: it's lost, so it's asked twice. */
    function quit() {
        if (!view?.any || view.winner !== null) return leave()
        if (!view.waiting && Date.now() > sure) {
            sure = Date.now() + 4000
            draw()
            setTimeout(() => el.isConnected && !busy && view && draw(), 4100)
            return
        }
        // Not waited for: if it doesn't get there, the time runs out instead.
        ask('/leave', {method: 'POST'}).catch(() => {})
        leave()
    }

    function info() {
        if (!about) return h('div.duel-about', {}, h('p', {}, t('Наведите на карту, чтобы прочитать о ней.')))
        const b = about.beast
        return h(`div.duel-about.${about.color}`, {},
            h('b', {}, title(about)),
            h('p', {}, [`${t(COLOR[about.color])}, ${t(FEELING[about.color])}`, t('цена {n}', {n: about.cost}),
                b ? t('урон {a}, здоровье {b}', {a: much({n: b.attack, of: b.of, per: b.per, slain: b.slain}, false, about.color), b: b.health}) : t('заклинание')].join(' · ')),
            ...words(about).map(line => h('p', {}, line)),
            h('p.duel-dim', {}, t('По цвету «{color}» бьёт на {n} сильнее.', {color: t(COLOR[OPPOSITE[about.color]]), n: rules.opposed})))
    }

    function keeper(i) {
        const s = view.sides[i]
        const mine = i === view.seat
        const turn = !view.waiting && view.winner === null && view.side === i
        return h(`div.duel-keeper.${mine ? 'me' : 'foe'}${turn ? '.turn' : ''}`, {'data-keeper': i},
            h('span.duel-who', {}, mine ? t('Вы') : view.bot ? t('Машина') : t('Соперник')),
            h('span.duel-sleep', {title: t('Глубина сна')},
                h('i', {style: `width:${s.sleep / rules.sleep * 100}%`}), h('b', {}, s.sleep), view.auras[i].guard > 0 && shield(view.auras[i].guard, t('Защита сна: каждый удар слабее на {n}', {n: view.auras[i].guard}))),
            h('span.duel-supplies', {}, ...COLORS.map((color, n) => {
                const move = mine && !busy && view.moves.find(m => m.do === 'stock' && m.color === color)
                return h(`button.duel-supply.${color}`, {
                    type: 'button', disabled: !move, title: move ? t('Пополнить на 2 вместо карты') : t(COLOR[color]),
                    onclick: () => act(move),
                }, `${t(COLOR[color])} `, h('b', {}, s.supply[n]), move && h('small', {}, '+2'))
            })),
            view.auras[i].signal > 0 && h('span.duel-count', {}, t('Заклинания: +{n}', {n: view.auras[i].signal})),
            !mine && h('span.duel-count', {}, t('Карт: {n}', {n: s.cards})))
    }

    const left = () => until && view.winner === null ? Math.max(0, Math.ceil((until - Date.now()) / 1000)) : null
    function clock() {
        const n = left()
        return h(`span.duel-clock${n !== null && n <= 10 && view.side === view.seat ? '.hurt' : ''}`, {}, n === null ? '' : t('{n} с', {n}))
    }

    function hint() {
        if (failed) return failed
        if (view.winner !== null) return view.winner === view.seat ? t('Соперник проснулся. Сон теперь ваш.') : t('Вы проснулись.')
        if (view.side !== view.seat) return t('Ход соперника…')
        if (!busy && picked === null && view.missed[view.seat]) {
            return t('Время вышло, за вас сходила машина. Пропусков подряд: {n} из {most}, потом вы проснётесь.', {n: view.missed[view.seat], most: view.misses})
        }
        if (busy) return '…'
        if (picked === null) return t('Выберите карту или пополните запас.')
        return plays(picked)[0]?.lane === null ? t('Нажмите на карту ещё раз, чтобы сыграть.') : t('Выберите линию.')
    }

    const plays = i => view.moves.filter(m => m.do === 'play' && m.hand === i)

    function draw() {
        if (view.waiting && view.any) {
            el.replaceChildren(h('div.duel-intro', {},
                h('h1', {}, t('Ищем соперника')),
                h('p', {}, t('Игра начнётся, как только кто-нибудь ещё захочет сыграть. Не закрывайте вкладку.')),
                h('div.duel-buttons', {}, h('button', {onclick: quit}, t('Отменить')))))
            return
        }
        if (view.waiting) {
            el.replaceChildren(h('div.duel-intro', {},
                h('h1', {}, t('Ждём соперника')),
                h('p', {}, t('Откройте эту ссылку во втором окне или передайте её тому, с кем играете:')),
                h('input', {readonly: true, value: location.href, onfocus: e => e.target.select()}),
                h('div.duel-buttons', {}, h('button', {onclick: leave}, t('Отменить')))))
            return
        }
        const foe = 1 - view.seat
        const giving = Date.now() < sure
        const aims = busy || picked === null ? [] : plays(picked).filter(m => m.lane !== null)
        const lanes = view.sides[0].lanes.map((_, lane) => {
            const move = aims.find(m => m.lane === lane)
            const berth = i => {
                const a = view.sides[i].lanes[lane]
                return h('div.duel-berth', {'data-berth': `${i}-${lane}`}, a && face(cards[a.card], a, view.sides[i].supply, {attack: view.auras[i].attack[lane], armor: view.auras[i].armor[lane]}))
            }
            return h(`button.duel-lane${view.moon === lane ? '.moon' : ''}${move ? '.aim' : ''}`,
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
        const read = log.el.scrollTop // out of the page for a moment, it'd be back at its beginning
        el.replaceChildren(
            h('div.duel-board', {},
                keeper(view.seat),
                h('div.duel-mid', {}, h('div.duel-hand', {}, ...hand), log.el),
                h('div.duel-sea', {}, ...lanes),
                keeper(foe)),
            h('div.duel-hint', {role: 'status'}, h('span', {}, hint()), clock(), h('span', {}, t('Ход {n}', {n: view.turn})),
                h(`button${giving ? '.hurt' : ''}`, {type: 'button', onclick: quit}, view.winner !== null ? t('Новая партия') : giving ? t('Сдаться?') : t('Выйти'))),
            info())
        log.el.scrollTop = read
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
            await wait(250)
        } else if (e.ev === 'play') {
            const card = cards[e.card]
            side.cards--
            side.supply[COLORS.indexOf(card.color)] -= card.cost
            if (card.beast) {
                side.lanes[e.lane] = {card: e.card, attack: card.beast.attack, health: card.beast.health, fresh: !card.beast.swift, slain: 0}
                draw()
                at(e.side, e.lane).classList.add('arrive')
                await wait(500)
            } else {
                draw()
                el.querySelector('.duel-sea').append(h('div.duel-cast', {}, face(cards[e.card])))
                await wait(1100)
                el.querySelector('.duel-cast')?.remove()
            }
        } else if (e.ev === 'draw') {
            side.cards += e.n
            draw()
        } else if (e.ev === 'stock') {
            side.supply[COLORS.indexOf(e.color)] += 2
            draw()
            await wait(350)
        } else if (e.ev === 'fight') {
            at(e.side, e.lane).classList.add(e.side === view.seat ? 'lunge-right' : 'lunge-left')
            await wait(220)
        } else if (e.ev === 'fire') {
            const place = at(e.side, e.lane)
            place.append(h('span.duel-fired', {}, t(ON[e.on])))
            place.classList.add('fired')
            await wait(380)
        } else if (e.ev === 'supply') {
            side.supply = e.supply
            draw()
            await wait(250)
        } else if (e.ev === 'attack') {
            const beast = side.lanes[e.lane]
            const n = e.attack - beast.attack
            beast.attack = e.attack
            draw()
            pop(at(e.side, e.lane), n)
            await wait(350)
        } else if (e.ev === 'health') {
            const beast = side.lanes[e.lane]
            const n = e.health - beast.health
            const back = beast.health <= 0 && e.health > 0
            if (back) beast.fresh = !cards[beast.card].beast.swift
            beast.health = e.health
            draw()
            pop(at(e.side, e.lane), n)
            if (back) at(e.side, e.lane).classList.add('arrive')
            await wait(480)
        } else if (e.ev === 'betray') {
            // Towards its own keeper.
            at(e.side, e.lane).classList.add(e.side === view.seat ? 'lunge-left' : 'lunge-right')
            await wait(220)
        } else if (e.ev === 'slain') {
            side.lanes[e.lane].slain = e.slain
            draw()
        } else if (e.ev === 'hold') {
            const place = at(e.side, e.lane)
            place.append(h('span.duel-fired', {}, t('Держится')))
            place.classList.add('struck')
            await wait(480)
        } else if (e.ev === 'fade') {
            at(e.side, e.lane).classList.add('sink')
            await wait(480)
            side.lanes[e.lane] = null
            draw()
        } else if (e.ev === 'sleep') {
            const n = e.sleep - side.sleep
            side.sleep = e.sleep
            draw()
            pop(el.querySelector(`[data-keeper="${e.side}"]`), n)
            await wait(480)
        } else if (e.ev === 'auras') {
            const before = view.auras
            view.auras = e.auras
            draw()
            e.auras.forEach((now, i) => now.attack.forEach((n, lane) => view.sides[i].lanes[lane] && pop(at(i, lane), n - before[i].attack[lane])))
            await wait(300)
        } else if (e.ev === 'moon') {
            view.moon = e.lane
            draw()
            await wait(300)
        }
    }

    /** What the server says now: the news played, then the view as it is. */
    async function take(next) {
        cards = next.cards ?? cards
        if (next.cards) log.reset(next) // all from the beginning
        until = next.left === null ? null : Date.now() + next.left * 1000
        // Just come (or back after a reload), or the other just has: nothing to play back.
        if (view && !view.waiting) {
            busy = true
            picked = null
            for (const [i, e] of next.events.entries()) {
                if (!el.isConnected) return
                log.add(e, next.events[i + 1])
                await play(e)
            }
        } else next.events.forEach((e, i) => log.add(e, next.events[i + 1]))
        const first = !view || view.waiting
        view = next
        busy = false
        draw()
        if (first) log.el.scrollTop = log.el.scrollHeight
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

    /** The other's move comes by itself; in one's own turn only a stranger's
     *  leaving or the time running out may. */
    async function watch() {
        while (el.isConnected) {
            el.querySelector('.duel-clock')?.replaceWith(clock())
            const mine = view && !view.waiting && !view.any && view.side === view.seat
            if (!view || (!mine && !busy && view.winner === null)) {
                try {
                    const next = await ask('')
                    // Meanwhile a move of one's own may have been made: its answer says more.
                    if (!view || (!busy && (next.seen > view.seen || next.waiting !== view.waiting))) await take(next)
                    if (failed) {
                        failed = ''
                        draw()
                    }
                } catch (e) {
                    if (!el.isConnected) return
                    if (e.status) {
                        stage.replaceChildren(h('div.duel-intro', {}, h('p', {}, e.message), h('button', {onclick: leave}, t('К началу'))))
                        return
                    }
                    // The net gone: asked again.
                    failed = t('Нет связи, пробую снова…')
                    if (view) draw()
                }
            }
            await wait(1000)
        }
    }
    watch()
}
