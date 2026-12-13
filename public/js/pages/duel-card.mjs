import {h} from '../dom.mjs'
import {t} from '../i18n.mjs'
import {picture} from './duel-art.mjs'

// A card (src/cards.rs) shown: its face, its name, its words made of its
// rules. A plan has no color and no price yet: `at` a place it's a card,
// as `Plan::at` there, with the place's emotion in it.

export const COLORS = ['red', 'green', 'yellow', 'blue', 'orange', 'violet']
export const COLOR = {red: 'Красный', green: 'Зелёный', yellow: 'Жёлтый', blue: 'Синий', orange: 'Оранжевый', violet: 'Фиолетовый'}
/** What each is about. */
export const FEELING = {red: 'гнев', green: 'страх', yellow: 'радость', blue: 'печаль', orange: 'доверие', violet: 'отвращение'}
export const OPPOSITE = {red: 'green', green: 'red', yellow: 'blue', blue: 'yellow', orange: 'violet', violet: 'orange'}
/** A color as a rule says it: that of the card's place, its opposite, or a named one. */
export const HUE = {own: 'цвет места', opposite: 'цвет-антагонист', ...COLOR}
export const GENDERS = ['m', 'f', 'n', 'p']

let rules = null
/** What the server says of the game: the emotions, the strengths' last slots. */
export const learn = v => rules = v

export const strength = slot => rules.strengths.findIndex(last => slot <= last)
export const mood = (color, slot) => rules.moods[COLORS.indexOf(color)][strength(slot)]

/** "Сильный печальный кит"; a plan, nowhere yet, only "Кит". `short`: less the
 *  feeling, if there's a trait: the color says it. */
export function title(card, short = false) {
    if (!card.color) return t(card.name)
    const [nature, feeling] = [natures()[card.trait], mood(card.color, card.cost)].map(w => w && t(w.names[GENDERS.indexOf(card.gender)]))
    return [nature, !(short && nature) && feeling, t(card.name)].filter(Boolean).map((w, i) => i ? w.replace(/^./u, c => c.toLowerCase()) : w).join(' ')
}

/** What a beast is like whatever it feels (traits.json): the deck's player gives it. */
export const natures = () => rules.traits
/** As `Trait::fits`. */
export const suits = ({beast: b}, n) => !!b && !!natures()[n] && !['swift', 'pierce', 'splash'].some(k => natures()[n][k] && b[k])

/** What a trait gives and takes. */
export function nature(n) {
    const v = natures()[n]
    const part = (name, x) => x && `${t(name)} ${x > 0 ? '+' : '−'}${Math.abs(x)}%`
    const said = [
        v.swift && t('атакует сразу'), v.pierce && t('лишний урон уходит в сон'), v.splash && t('бьёт всех врагов'),
        v.restless && t('призрак выдерживает первый урон и остаётся'),
        v.armor && `${t('броня')} +${v.armor}`, part('здоровье', v.health), part('урон', v.attack),
    ].filter(Boolean)
    // First what it gives.
    return said.sort((a, b) => a.includes('−') - b.includes('−')).join(', ')
}

const hue = (h, own) => h === 'own' ? own : h === 'opposite' && own ? OPPOSITE[own] : h

const MOST = 99
const num = ({n, cost = 0} = {n: 0}, slot, least) => Math.min(MOST, Math.max(least, n + Math.trunc(cost * slot / 2)))

/** As `share` in src/cards.rs. */
const share = (n, part) => n + Math.sign(part) * Math.max(1, Math.trunc(Math.abs(n * part) / 100))

/** `n`: its trait there, if any. */
export function at(plan, color, slot, n) {
    const b = plan.beast
    const m = mood(color, slot)
    const v = b && natures()[n]
    const bear = (x, part, least) => part ? Math.min(MOST, Math.max(least, share(x, part))) : x
    const grown = r => ({
        ...r,
        ...(r.by && {by: {...r.by, cost: 0, n: num(r.by, slot, r.by.of || r.by.slain || ['might', 'supply', 'armor'].includes(r.do) ? -MOST : 0)}}),
        ...(r.if?.than && {if: {...r.if, than: {n: num(r.if.than, slot, 0)}}}),
    })
    const more = (x, n, least) => Math.min(MOST, Math.max(least, num(x, slot, -MOST) + (n ?? 0)))
    return {
        ...plan,
        color,
        cost: slot,
        trait: v ? n : null,
        beast: b && {
            ...b,
            ...(v && {swift: b.swift || v.swift, pierce: b.pierce || v.pierce, splash: b.splash || v.splash, restless: v.restless}),
            attack: bear(more(b.attack, m.attack, b.attack.of || b.attack.slain ? -MOST : 0), v?.attack, b.attack.of || b.attack.slain ? -MOST : 0), of: b.attack.of, per: b.attack.per ?? 1, slain: b.attack.slain ?? 0,
            health: bear(more(b.health, m.health, 1), v?.health, 1),
            armor: more(b.armor, m.armor + (v?.armor ?? 0), 0),
        },
        rules: [...plan.rules ?? [], ...b ? m.beast : m.signal].map(grown),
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

export const ON = {play: 'Появление', turn: 'Свой ход', strike: 'Удар', kill: 'Убийство', hurt: 'Ранение', death: 'Смерть', fade: 'Забвение', loss: 'Погиб другой', while: 'Пока на поле'}
export const DO = {hit: 'Урон', heal: 'Лечение', might: 'Сила', supply: 'Запас', draw: 'Взять карты', kill: 'Умерщвление', fade: 'Забвение', betray: 'Предательство', moon: 'Луна на эту линию',
    armor: 'Броня', guard: 'Защита сна', signal: 'Урон своих заклинаний',
}
/** What a "while in play" rule may do; the rest of these only it may. */
export const LASTS = ['might', 'armor', 'guard', 'signal']
export const may = (act, on) => on === 'while' ? LASTS.includes(act) : act === 'might' || !LASTS.includes(act)
/** Of these there may be more than one. */
export const MANY = {strongest: 'самые здоровые враги', weakest: 'самые слабые враги'}
export const TO = {
    own: 'своё существо', across: 'враг напротив', allies: 'все свои', foes: 'все враги', everyone: 'все существа',
    near: 'свои на соседних линиях', aside: 'враги на соседних линиях',
    strongest: 'самый здоровый враг', weakest: 'самый слабый враг', my_sleep: 'свой сон', foe_sleep: 'чужой сон',
}

/** An amount in words: its number, and what it has of a supply. */
export function much(by, sign, own) {
    const {n, of, per = 1, slain = 0} = by
    const base = by.cost ? formula(by) : sign && n >= 0 ? `+${n}` : `${n}`
    const more = [of && (per > 1 ? `${t(HUE[hue(of, own)])}/${per}` : t(HUE[hue(of, own)])), slain && t('{n} за каждого убитого', {n: slain})].filter(Boolean).join(' + ')
    if (!more) return base
    return n === 0 && !by.cost ? more : `${base} + ${more}`
}

function when({color, more, than, foe}, own) {
    return t(more ? 'если {a} больше, чем {b}' : 'если {a} меньше, чем {b}', {
        a: t(HUE[hue(color, own)]),
        b: foe ? t('у врага {color}', {color: t(HUE[hue(foe, own)])}) : formula(than ?? {n: 0}),
    })
}

/** Whom: so many of them, if it's not one. */
const whom = ({to, many = 1}) => many > 1 && MANY[to] ? `${t(MANY[to])}: ${many}` : t(TO[to])

function act(r, own) {
    const name = t(DO[r.do])
    if (r.do === 'moon') return name
    if (r.do === 'draw') return `${name}: ${much(r.by, false, own)}`
    if (r.do === 'betray') return `${name}: ${whom(r)}, ${t('бьют сон своего хозяина')}`
    if (r.do === 'kill') return `${name}: ${whom(r)}, ${t('если здоровья не больше {n}', {n: much(r.by, false, own)})}`
    if (r.do === 'fade') return `${name}: ${whom(r)}, ${t('только призраки')}`
    if (r.do === 'guard' || r.do === 'signal') return `${name}: ${much(r.by, true, own)}`
    if (r.do === 'supply') return `${r.foe ? t('Чужой запас') : t('Свой запас')} (${r.color ? t(HUE[hue(r.color, own)]) : t('каждый')}): ${much(r.by, true, own)}`
    return `${name} ${much(r.by, r.do === 'might' || r.do === 'armor', own)}: ${whom(r)}`
}

/** What a card does, a line each. */
export function words({beast: b, rules = [], color, trait: n}) {
    const v = color && natures()[n]
    return [
        v && `${t(v.names[0])}: ${nature(n)}`,
        b?.swift && !v?.swift && t('Атакует сразу'),
        !!b?.armor && t('Броня {n}', {n: typeof b.armor === 'object' ? formula(b.armor) : b.armor}),
        b?.pierce && !v?.pierce && t('Лишний урон уходит в сон'),
        b?.splash && !v?.splash && t('Сплэш: бьёт всех врагов'),
        b?.leech && t('Вампиризм: лечится на столько, сколько урона нанёс ударом'),
        (b?.of || b?.slain > 0) && t('Урон растёт: +{more}', {more: much({n: 0, of: b.of, per: b.per, slain: b.slain}, false, color)}),
        ...rules.map(r => `${b ? `${t(ON[r.on])} → ` : ''}${act(r, color)}${r.if ? `, ${when(r.if, color)}` : ''}`),
    ].filter(Boolean)
}

/** How hard a beast strikes, its owner's supplies being these. */
export const strikes = (attack, {of, per, slain = 0}, supply, own, killed = 0) =>
    Math.min(MOST, Math.max(0, attack + slain * killed + (of && supply ? Math.trunc(supply[COLORS.indexOf(hue(of, own))] / per) : 0)))

export const shield = (n, title) => h('b.duel-shield', {title}, n)

/** A card's face, or (afloat: as it is now) in a lane; its owner's supplies, if it's
 *  in a duel; what auras add to it there. */
export function face(card, afloat, supply, aura = {attack: 0, armor: 0}) {
    const b = card.beast
    const said = words(card)
    const el = h(`div.duel-card.${card.color}`, {title: [title(card), ...said].join('\n')})
    el.innerHTML = picture(card.art, card.color, card.name)
    el.card = card
    if (!afloat) el.append(h('b.duel-cost', {}, card.cost))
    if (b) {
        const now = {...afloat ?? b}
        if (afloat?.health <= 0) aura = {attack: 0, armor: -Infinity}
        now.attack += aura.attack
        const armor = Math.max(0, b.armor + aura.armor)
        if (afloat && armor) el.append(shield(armor, t('Броня {n}', {n: armor})))
        const tone = (n, of) => n < of ? 'hurt' : n > of ? 'grown' : ''
        if (afloat?.health <= 0) el.append(h('b.duel-stats', {title: t('Здоровье призрака')}, `${afloat.health}`.replace('-', '−')))
        else el.append(h('b.duel-stats', {}, h('span', {class: tone(now.attack + (b.slain ?? 0) * (afloat?.slain ?? 0), b.attack)}, strikes(now.attack, b, supply, card.color, afloat?.slain), b.of && !supply && '⁺'), '–', h('span', {class: tone(now.health, b.health)}, now.health)))
    }
    el.append(h('div.duel-name', {}, title(card, !!afloat)))
    if (!afloat) el.append(h('div.duel-words', {}, ...said.map(line => h('div', {}, line))))
    else if (afloat.health <= 0) el.classList.add('ghost')
    else if (afloat.fresh) el.classList.add('fresh')
    return el
}
