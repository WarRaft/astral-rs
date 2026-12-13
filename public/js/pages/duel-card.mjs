import {h} from '../dom.mjs'
import {t} from '../i18n.mjs'
import {picture} from './duel-art.mjs'

// A card (src/cards.rs) shown: its face, and its words made of its rules.

export const SUITS = ['light', 'tide', 'iron', 'fog']
export const SUIT = {light: 'Свет', tide: 'Прилив', iron: 'Железо', fog: 'Туман'}

export const ON = {play: 'Влёт', turn: 'Свой ход', strike: 'Удар', kill: 'Убийство', hurt: 'Ранение', death: 'Смерть'}
export const DO = {hit: 'Урон', heal: 'Лечение', might: 'Сила', supply: 'Запас', draw: 'Взять карты', beam: 'Луч на эту линию'}
export const TO = {
    own: 'своё существо', across: 'враг напротив', allies: 'все свои', foes: 'все враги', everyone: 'все существа',
    strongest: 'самый здоровый враг', weakest: 'самый слабый враг', my_lamp: 'свой маяк', foe_lamp: 'чужой маяк',
}

function much({n, of, per = 1}, sign) {
    const base = sign && n >= 0 ? `+${n}` : `${n}`
    if (!of) return base
    const more = per > 1 ? `${t(SUIT[of])}/${per}` : t(SUIT[of])
    return n === 0 ? more : `${base} + ${more}`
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
        b?.armor && t('Броня {n}', {n: b.armor}),
        b?.pierce && t('Лишний урон уходит в маяк'),
        ...rules.map(r => b ? `${t(ON[r.on])} → ${act(r)}` : act(r)),
    ].filter(Boolean)
}

/** A card's face, or (afloat: as it is now) in a lane. */
export function face(id, card, afloat) {
    const b = card.beast
    const said = words(card)
    const el = h(`div.duel-card.${card.suit}`, {title: [card.name, ...said].join('\n')})
    el.innerHTML = picture(id, card.suit, card.name)
    el.card = card
    if (!afloat) el.append(h('b.duel-cost', {}, card.cost))
    if (b) {
        const now = afloat ?? b
        const tone = (n, of) => n < of ? 'hurt' : n > of ? 'grown' : ''
        el.append(h('b.duel-stats', {}, h('span', {class: tone(now.attack, b.attack)}, now.attack), '–', h('span', {class: tone(now.health, b.health)}, now.health)))
    }
    el.append(h('div.duel-name', {}, t(card.name)))
    if (!afloat) el.append(h('div.duel-words', {}, ...said.map(line => h('div', {}, line))))
    else if (afloat.fresh) el.classList.add('fresh')
    return el
}
