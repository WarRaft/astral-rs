import {h} from '../dom.mjs'
import {t} from '../i18n.mjs'
import {COLORS, COLOR, GENDERS, ON, OPPOSITE, title} from './duel-card.mjs'

// All that happened in a duel, in words: what set it off a line, what came
// of it lines under that. Made of the server's events alone, from the
// first (`start`), so it's whole after a reload too; it keeps its own count
// of things to say what they were before.

const MINE = ['Ваш', 'Ваша', 'Ваше', 'Ваши']
const THEIRS = ['Вражеский', 'Вражеская', 'Вражеское', 'Вражеские']

const minus = n => `${n}`.replace('-', '−')
const change = (was, now) => `${minus(was)} → ${minus(now)} (${now > was ? '+' : ''}${minus(now - was)})`

/** A text with elements in its {places}. */
const fill = (text, values) => t(text).split(/\{(\w+)}/).map((part, i, all) => {
    if (i % 2 === 0) return part
    const v = values[part] ?? ''
    // A card's name begins with a capital only where the line does.
    if (v.card && (i > 1 || all[0])) v.textContent = v.textContent.replace(/^./u, c => c.toLowerCase())
    return v
})

export function chronicle(opposed) {
    const el = h('div.duel-log', {tabindex: 0, role: 'region', 'aria-label': t('Журнал')})
    let cards, seat, bot
    let sides, moon, auras
    let turn // the turn's lines go here
    let idle // what to say if nothing comes of the last cause

    const me = i => i === seat
    const who = i => me(i) ? t('Вы') : bot ? t('Машина') : t('Соперник')
    const sleeps = i => me(i) ? t('Ваш сон') : t('Сон соперника')
    const name = (i, id) => {
        const card = cards[id]
        const own = t((me(i) ? MINE : THEIRS)[GENDERS.indexOf(card.gender)])
        const b = h(`b.duel-said.${card.color}`, {}, `${own} ${title(card).toLowerCase()}`)
        b.card = card
        return b
    }
    const many = id => cards[id].gender === 'p'

    const line = (spec, text, values = {}) => {
        // Read back from above it's left there; at the end it follows.
        const last = el.scrollHeight - el.scrollTop - el.clientHeight < 24
        turn.append(h(spec, {}, ...fill(text, values)))
        if (last) el.scrollTop = el.scrollHeight
    }
    const cause = (...said) => {
        if (idle) then(idle)
        line('p', ...said)
    }
    const then = (...said) => {
        idle = ''
        line('p.then', ...said)
    }
    const heading = (i, n) => {
        if (idle) then(idle)
        turn = h('section')
        el.append(turn)
        line(`h4${me(i) ? '.me' : ''}`, 'Ход {n}: {who}', {n, who: who(i)})
    }

    const says = {
        start(e) {
            sides = e.supply.map(supply => ({sleep: e.sleep, supply, lanes: []}))
            moon = e.moon
            auras = null
            heading(e.side, 1)
            cause('Сон начинается. Луна на линии {n}', {n: moon + 1})
        },
        turn(e) {
            heading(e.side, e.turn)
            sides[e.side].supply = sides[e.side].supply.map(n => Math.min(n + 1, 99))
            cause('Каждый запас: +1')
        },
        draw(e) {
            then(me(e.side) ? 'Вы берёте карт: {n}' : '{who} берёт карт: {n}', {who: who(e.side), n: e.n})
        },
        play(e) {
            const card = cards[e.card]
            const side = sides[e.side]
            const n = COLORS.indexOf(card.color)
            const was = side.supply[n]
            side.supply = side.supply.with(n, was - card.cost)
            const values = {card: name(e.side, e.card), lane: e.lane + 1}
            if (card.beast) {
                side.lanes[e.lane] = {card: e.card, attack: card.beast.attack, health: card.beast.health}
                cause(many(e.card) ? '{card} появляются на линии {lane}: урон {a}, здоровье {b}' : '{card} появляется на линии {lane}: урон {a}, здоровье {b}',
                    {...values, a: card.beast.attack, b: card.beast.health})
            } else cause(e.lane === null ? 'Заклинание: {card}' : 'Заклинание: {card}, линия {lane}', values)
            then('Цена: {color} {n}', {color: t(COLOR[card.color]).toLowerCase(), n: change(was, was - card.cost)})
        },
        stock(e) {
            const n = COLORS.indexOf(e.color)
            const side = sides[e.side]
            const was = side.supply[n]
            side.supply = side.supply.with(n, Math.min(was + 2, 99))
            cause(me(e.side) ? 'Вы пополняете запас: {color} {n}' : '{who} пополняет запас: {color} {n}',
                {who: who(e.side), color: t(COLOR[e.color]).toLowerCase(), n: change(was, side.supply[n])})
        },
        fight(e) {
            const {card: id} = sides[e.side].lanes[e.lane]
            const across = sides[1 - e.side].lanes[e.lane]
            const alive = across?.health > 0
            const card = cards[id]
            const hard = [
                moon === e.lane && t('в лунном свете'),
                alive && OPPOSITE[card.color] === cards[across.card].color && t('по антагонисту ещё +{n}', {n: opposed}),
                card.beast.splash && t('по всем врагам'),
            ].filter(Boolean).join(', ')
            cause(many(id) ? '{card} бьют на {n}{hard}. Цель: {whom}' : '{card} бьёт на {n}{hard}. Цель: {whom}', {
                card: name(e.side, id), n: e.blow, hard: hard && ` (${hard})`,
                whom: alive ? name(1 - e.side, across.card) : sleeps(1 - e.side).toLowerCase(),
            })
            idle = 'Удар не проходит'
        },
        fire(e) {
            cause('{on}: {card}', {on: t(ON[e.on]), card: name(e.side, e.card)})
            idle = 'Ничего не меняется'
        },
        supply(e) {
            const side = sides[e.side]
            const news = COLORS.flatMap((color, n) => side.supply[n] === e.supply[n] ? [] : `${t(COLOR[color]).toLowerCase()} ${change(side.supply[n], e.supply[n])}`)
            side.supply = e.supply
            if (news.length) then('{whose}: {news}', {whose: me(e.side) ? t('Ваш запас') : t('Запас соперника'), news: news.join(', ')})
        },
        attack(e) {
            const beast = sides[e.side].lanes[e.lane]
            then('{card}: урон {n}', {card: name(e.side, beast.card), n: change(beast.attack, e.attack)})
            beast.attack = e.attack
        },
        health(e) {
            const beast = sides[e.side].lanes[e.lane]
            const p = many(beast.card)
            const [was, now] = [beast.health > 0, e.health > 0]
            then(was && !now ? p ? '{card} погибают и остаются призраком: здоровье {n}' : '{card} погибает и остаётся призраком: здоровье {n}'
                : !was && now ? p ? '{card} оживают: здоровье {n}' : '{card} оживает: здоровье {n}'
                    : '{card}: здоровье {n}', {card: name(e.side, beast.card), n: change(beast.health, e.health)})
            beast.health = e.health
        },
        betray(e) {
            const {card} = sides[e.side].lanes[e.lane]
            then(many(card) ? '{card} бьют своего хозяина на {n}' : '{card} бьёт своего хозяина на {n}', {card: name(e.side, card), n: e.blow})
        },
        slain(e) {
            then('{card}: убито {n}', {card: name(e.side, sides[e.side].lanes[e.lane].card), n: e.slain})
        },
        hold(e) {
            then('Призрак держится: {card}', {card: name(e.side, sides[e.side].lanes[e.lane].card)})
        },
        fade(e, next) {
            const {card} = sides[e.side].lanes[e.lane]
            sides[e.side].lanes[e.lane] = null
            // One stood upon goes before the newcomer's line, by itself.
            ;(next?.ev === 'play' ? cause : then)('Призрак уходит в забвение: {card}', {card: name(e.side, card)})
        },
        sleep(e) {
            const side = sides[e.side]
            then('{whose}: {n}', {whose: sleeps(e.side), n: change(side.sleep, e.sleep)})
            side.sleep = e.sleep
        },
        auras(e) {
            e.auras.forEach((now, i) => {
                const was = auras?.[i]
                sides[i].lanes.forEach((beast, lane) => {
                    if (!(beast?.health > 0)) return
                    for (const [what, text] of [['attack', '{card}: усиление урона {n}'], ['armor', '{card}: добавочная броня {n}']]) {
                        const before = was?.[what][lane] ?? 0
                        if (before !== now[what][lane]) then(text, {card: name(i, beast.card), n: change(before, now[what][lane])})
                    }
                })
                for (const [what, text] of [['guard', me(i) ? 'Защита вашего сна: {n}' : 'Защита сна соперника: {n}'], ['signal', me(i) ? 'Ваши заклинания: {n}' : 'Заклинания соперника: {n}']]) {
                    const before = was?.[what] ?? 0
                    if (before !== now[what]) then(text, {n: change(before, now[what])})
                }
            })
            auras = e.auras
        },
        moon(e) {
            moon = e.lane
            // By itself it moves between turns, by a card in the midst of one.
            ;(e.sweep ? cause : then)('Луна переходит на линию {n}', {n: moon + 1})
        },
        late(e) {
            cause(me(e.side) ? 'Ночь на исходе, ваш сон тает' : 'Ночь на исходе, сон соперника тает')
        },
        leave(e) {
            cause(me(e.side) ? 'Вы покидаете сон' : 'Соперник покидает сон')
        },
        over(e) {
            cause(me(e.winner) ? 'Соперник проснулся. Вы победили' : 'Вы проснулись. Победил соперник')
        },
    }

    return {
        el,
        /** From the first event again. */
        reset(view) {
            ({cards, seat, bot} = view)
            idle = ''
            el.replaceChildren()
        },
        add: (e, next) => says[e.ev]?.(e, next),
    }
}
