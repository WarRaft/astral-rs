import {h} from '../dom.mjs'
import {t} from '../i18n.mjs'
import {picture} from './duel-art.mjs'

// A card (src/cards.rs) shown: its face, and its words made of its rules.
// A plan has no price yet: `at` a slot it's a card, as `Plan::at` there.

export const SUITS = ['fire', 'water', 'air', 'earth', 'sun', 'moon']
export const SUIT = {fire: 'Огонь', water: 'Вода', air: 'Воздух', earth: 'Земля', sun: 'Солнце', moon: 'Луна'}
/** Aristotle's: fire is hot and dry, water cold and wet, air hot and wet, earth cold and dry; the alchemists' sun and moon. */
export const OPPOSITE = {fire: 'water', water: 'fire', air: 'earth', earth: 'air', sun: 'moon', moon: 'sun'}

const MOST = 99
const num = ({n, cost = 0} = {n: 0}, slot, least) => Math.min(MOST, Math.max(least, n + Math.trunc(cost * slot / 2)))

export function at(plan, slot) {
    const b = plan.beast
    return {
        ...plan,
        cost: slot,
        beast: b && {...b, attack: num(b.attack, slot, b.attack.of ? -MOST : 0), of: b.attack.of, per: b.attack.per ?? 1, health: num(b.health, slot, 1), armor: num(b.armor, slot, 0)},
        rules: (plan.rules ?? []).map(r => r.if?.than ? {...r, if: {...r.if, than: {n: num(r.if.than, slot, 0)}}} : r).map(r => r.by
            ? {...r, by: {...r.by, cost: 0, n: num(r.by, slot, r.by.of || r.do === 'might' || r.do === 'supply' ? -MOST : 0)}}
            : r),
    }
}

const HALVES = {1: '½ цены', 2: 'цена', 3: '1½ цены', 4: '2 цены', 5: '2½ цены', 6: '3 цены'}
export const GROWS = {0: 'нет', ...HALVES, '-1': '−½ цены', '-2': '−цена'}

/** A plan's number in words: "C + price". */
export function formula({n, cost = 0}) {
    if (!cost) return `${n}`
    const grown = t(HALVES[Math.abs(cost)] ?? `${Math.abs(cost) / 2}`)
    const signed = cost < 0 ? `−${grown}` : grown
    return n === 0 ? signed : cost < 0 ? `${n} − ${grown}` : `${grown} ${n < 0 ? '−' : '+'} ${Math.abs(n)}`
}

export const ON = {play: 'Влёт', turn: 'Свой ход', strike: 'Удар', kill: 'Убийство', hurt: 'Ранение', death: 'Смерть'}
export const DO = {hit: 'Урон', heal: 'Лечение', might: 'Сила', supply: 'Запас', draw: 'Взять карты', beam: 'Луч на эту линию'}
export const TO = {
    own: 'своё существо', across: 'враг напротив', allies: 'все свои', foes: 'все враги', everyone: 'все существа',
    strongest: 'самый здоровый враг', weakest: 'самый слабый враг', my_lamp: 'свой маяк', foe_lamp: 'чужой маяк',
}

/** An amount in words: its number, and what it has of a supply. */
export function much(by, sign) {
    const {n, of, per = 1} = by
    const base = by.cost ? formula(by) : sign && n >= 0 ? `+${n}` : `${n}`
    if (!of) return base
    const more = per > 1 ? `${t(SUIT[of])}/${per}` : t(SUIT[of])
    return n === 0 && !by.cost ? more : `${base} + ${more}`
}

function when({suit, more, than, foe}) {
    return `${t('если')} ${t(SUIT[suit])} ${more ? '>' : '<'} ${foe ? t('чужой запас: {suit}', {suit: t(SUIT[foe])}) : formula(than ?? {n: 0})}`
}

function act(r) {
    const name = t(DO[r.do])
    if (r.do === 'beam') return name
    if (r.do === 'draw') return `${name}: ${much(r.by)}`
    if (r.do === 'supply') return `${r.foe ? t('Чужой запас') : t('Свой запас')} (${r.suit ? t(SUIT[r.suit]) : t('каждый')}): ${much(r.by, true)}`
    return `${name} ${much(r.by, r.do === 'might')}: ${t(TO[r.to])}`
}

/** What a card does, a line each. */
export function words({beast: b, rules = []}) {
    return [
        b?.swift && t('Атакует сразу'),
        !!b?.armor && t('Броня {n}', {n: typeof b.armor === 'object' ? formula(b.armor) : b.armor}),
        b?.pierce && t('Лишний урон уходит в маяк'),
        b?.splash && t('Сплэш: бьёт всех врагов'),
        b?.of && t('Урон растёт: +{more}', {more: much({n: 0, of: b.of, per: b.per})}),
        ...rules.map(r => `${b ? `${t(ON[r.on])} → ` : ''}${act(r)}${r.if ? `, ${when(r.if)}` : ''}`),
    ].filter(Boolean)
}

/** How hard a beast strikes, its owner's supplies being these. */
export const strikes = (attack, {of, per}, supply) =>
    Math.min(MOST, Math.max(0, attack + (of && supply ? Math.trunc(supply[SUITS.indexOf(of)] / per) : 0)))

/** A card's face, or (afloat: as it is now) in a lane; its owner's supplies, if it's in a duel. */
export function face(card, afloat, supply) {
    const b = card.beast
    const said = words(card)
    const el = h(`div.duel-card.${card.suit}`, {title: [card.name, ...said].join('\n')})
    el.innerHTML = picture(card.art, card.suit, card.name)
    el.card = card
    if (!afloat) el.append(h('b.duel-cost', {}, card.cost))
    if (b) {
        const now = afloat ?? b
        const tone = (n, of) => n < of ? 'hurt' : n > of ? 'grown' : ''
        el.append(h('b.duel-stats', {}, h('span', {class: tone(now.attack, b.attack)}, strikes(now.attack, b, supply), b.of && !supply && '⁺'), '–', h('span', {class: tone(now.health, b.health)}, now.health)))
    }
    el.append(h('div.duel-name', {}, t(card.name)))
    if (!afloat) el.append(h('div.duel-words', {}, ...said.map(line => h('div', {}, line))))
    else if (afloat.fresh) el.classList.add('fresh')
    return el
}
