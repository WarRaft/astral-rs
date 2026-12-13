// The cards' pictures, drawn here as SVG: a sky by the color of its place, then the
// card's own figure over it. By the number `art` in cards.json.

const sky = {
    red: ['#3a0d16', '#b8384a', '#ffb3a0'],
    green: ['#0b2a1f', '#2f8a63', '#bdf0cf'],
    yellow: ['#4a3208', '#d6a52e', '#fff2b8'],
    blue: ['#0b1a3d', '#3465b0', '#b8d6ff'],
    orange: ['#43200a', '#d2752c', '#ffd9a8'],
    violet: ['#23103d', '#7a48b0', '#e2c6ff'],
}

const eye = (x, y, r = 3, c = '#fff3b0') => `<circle cx="${x}" cy="${y}" r="${r}" fill="${c}"/><circle cx="${x + r * .2}" cy="${y}" r="${r * .45}" fill="#120c14"/>`
const twice = s => `${s}<g transform="matrix(-1 0 0 1 120 0)">${s}</g>`
const rays = (x, y, n, a, b, c, w = 3) => Array.from({length: n}, (_, i) => {
    const r = i / n * Math.PI * 2, k = i % 2 ? b : (a + b) / 2
    return `<path d="M${x + Math.cos(r) * a} ${y + Math.sin(r) * a}L${x + Math.cos(r) * k} ${y + Math.sin(r) * k}" stroke="${c}" stroke-width="${w}" stroke-linecap="round"/>`
}).join('')
const waves = (y, c) => `<path d="M0 ${y}q15 -9 30 0t30 0t30 0t30 0V120H0z" fill="${c}"/>`

const figures = [
    // Fire
    () => rays(60, 60, 14, 12, 46, '#fff2bd') + '<path d="M60 26l8 25 26 9-26 9-8 25-8-25-26-9 26-9z" fill="#fffbe6"/>',
    () => twice('<path d="M58 56C40 18 10 22 12 46c1 16 24 22 46 16z" fill="#f4c25a"/><path d="M58 64C36 64 22 78 30 92c8 10 24-6 29-22z" fill="#c9772a"/><circle cx="32" cy="44" r="8" fill="#5b2b14"/><circle cx="32" cy="44" r="4" fill="#fff2bd"/><path d="M58 44Q50 26 40 22" stroke="#3a1c10" stroke-width="2.5" fill="none"/>')
        + '<ellipse cx="60" cy="63" rx="7" ry="22" fill="#3a1c10"/><path d="M53 84h14l3 18H50z" fill="#fff2bd"/>' + eye(57, 49, 2.5) + eye(64, 49, 2.5),
    () => '<path d="M60 60L120 18v62z" fill="#fff6cf" opacity=".75"/><ellipse cx="52" cy="60" rx="18" ry="38" fill="#b9e6ea" stroke="#5b2b14" stroke-width="5"/><path d="M46 34q-8 26 0 50M57 32q8 28 0 56" stroke="#fff" stroke-width="3" fill="none"/><path d="M34 102h36l6 12H28z" fill="#5b2b14"/>',
    () => twice('<path d="M52 44C42 34 40 22 44 10M43 28L28 20M42 34C30 36 24 30 20 34" stroke="#fffbe6" stroke-width="4.5" stroke-linecap="round" fill="none"/><path d="M50 52L32 46l8 13z" fill="#a8dbe0"/>')
        + '<path d="M60 40L78 54 72 82 60 96 48 82 42 54z" fill="#d6f3f2"/><path d="M60 40L78 54 60 66z" fill="#8cc6d4"/><path d="M60 66L72 82 60 96z" fill="#6ba9bd"/><path d="M42 54L60 66 48 82z" fill="#fff"/><path d="M34 120q6-26 26-24 20-2 26 24z" fill="#8cc6d4"/><path d="M54 88h12l-6 8z" fill="#3a1c10"/>' + eye(50, 63, 3) + eye(70, 63, 3),
    () => '<circle cx="60" cy="60" r="46" fill="#fff6cf" opacity=".4"/><circle cx="60" cy="60" r="30" fill="#fffbe6" opacity=".7"/>' + rays(60, 60, 28, 22, 72, '#fffbe6', 5) + '<circle cx="60" cy="60" r="18" fill="#fff"/>',
    () => rays(58, 60, 20, 40, 60, '#ffe9a8') + '<path d="M8 66C12 36 52 24 82 42c12 8 16 14 18 20 2-12 4-20 14-24 4 12 0 22-6 28 4 4 6 8 6 14-8 0-12-4-16-8C84 94 26 100 8 66z" fill="#e8892b"/><path d="M8 66c18 10 50 14 90 6C80 94 26 100 8 66z" fill="#ffe9a8"/><path d="M22 78q20 8 46 4M30 86q16 4 30 1" stroke="#c9772a" stroke-width="2" fill="none"/><path d="M50 78l8 20 12-20z" fill="#b85d1c"/>' + eye(28, 60, 4),
    // Water
    () => '<path d="M20 112Q50 60 104 18" stroke="#0a3a34" stroke-width="6" fill="none"/><path d="M50 72Q20 70 14 44q32 0 36 28zM68 50q30 12 42-8-22-18-42 8z" fill="#2f9c7a"/><path d="M62 62c16 20 14 36 0 36s-16-16 0-36z" fill="#d4fff6"/><circle cx="57" cy="84" r="4" fill="#fff"/>',
    () => twice('<path d="M36 70Q16 62 18 42" stroke="#b8452f" stroke-width="7" fill="none"/><path d="M18 46C2 36 8 16 22 16l-4 12 12-6c4 12-2 22-12 24z" fill="#e2664a"/><path d="M34 82L14 92M36 88L20 106" stroke="#b8452f" stroke-width="6" stroke-linecap="round"/><path d="M50 60V44" stroke="#b8452f" stroke-width="4"/>')
        + '<path d="M24 76q0-24 36-24t36 24q-8 24-36 24T24 76z" fill="#e2664a"/><path d="M60 64v22M49 75h22" stroke="#d4fff6" stroke-width="6" stroke-linecap="round"/>' + eye(50, 43, 5) + eye(70, 43, 5),
    () => waves(72, '#0e5a74') + '<path d="M4 92C10 40 50 16 92 34c14 8 14 26 0 28-10 0-12-10-6-14-24-4-36 20-22 44z" fill="#35b6b4"/><path d="M14 92C22 52 50 30 88 38M30 92C34 66 46 50 68 46" stroke="#d4fff6" stroke-width="4" fill="none"/>' + waves(96, '#a5f0e4'),
    () => '<path d="M14 120C14 60 34 30 60 30s46 30 46 90z" fill="#7d6658"/><path d="M36 58q24-16 48 0l4 20q-28 18-56 0z" fill="#b39a86"/>' + twice('<path d="M48 80q2 22-4 34-8-14-6-34z" fill="#fffbe6"/><path d="M36 70L16 66M36 76L18 80" stroke="#e6ddd0" stroke-width="2"/><path d="M40 46q8-6 14 0" stroke="#4a382e" stroke-width="4" fill="none"/>')
        + '<ellipse cx="60" cy="62" rx="9" ry="6" fill="#2c1e1a"/>' + eye(46, 52, 3) + eye(74, 52, 3),
    () => '<circle cx="84" cy="28" r="15" fill="#d4fff6"/><path d="M0 70q60-18 120 6v44H0z" fill="#c9a874"/><path d="M0 70q50 4 66 20t54 12v18H0z" fill="#a78350"/><path d="M0 66q70-14 120 8" stroke="#a5f0e4" stroke-width="5" fill="none"/><path d="M30 96l7-12 7 12 13 1-10 9 4 12-14-7-12 7 3-12-10-9z" fill="#e2664a"/>',
    () => Array.from({length: 7}, (_, i) => `<path d="M${30 + i * 10} 62q${i % 2 ? 14 : -14} 18 0 32t${i % 2 ? -6 : 6} 26" stroke="${i % 2 ? '#a5f0e4' : '#e58fc0'}" stroke-width="4" fill="none" opacity=".9"/>`).join('')
        + '<path d="M16 64C16 24 38 10 60 10s44 14 44 54q-11 10-22 0-11 10-22 0-11 10-22 0-11 10-22 0z" fill="#c45a9c"/><path d="M28 50C30 28 44 20 60 20" stroke="#ffd9f0" stroke-width="5" stroke-linecap="round" fill="none"/><path d="M40 12l6-10 8 7 6-9 6 9 8-7 6 10z" fill="#ffe9a8"/>' + eye(48, 48, 4) + eye(72, 48, 4),
    // Earth
    () => rays(62, 76, 26, 24, 52, '#c8ccd4', 5) + '<rect y="92" width="120" height="28" fill="#2a2023"/><path d="M14 88q12-30 46-32 38 0 44 36H26z" fill="#6c7280"/><path d="M14 88q12-24 30-22l4 26H24z" fill="#b98a68"/><circle cx="14" cy="87" r="4" fill="#120c14"/>' + eye(32, 78, 3),
    () => twice('<path d="M48 42C20 22 4 50 18 70c10 12 26 2 20-10-4-6-12-2-9 3" stroke="#f2b35e" stroke-width="10" fill="none" stroke-linecap="round"/>')
        + '<path d="M42 40h36l-4 44-14 18-14-18z" fill="#b3602f"/><path d="M42 40h36l-6 20H48z" fill="#e08b48"/><path d="M54 92h12M60 60v24" stroke="#4a2212" stroke-width="3"/>' + eye(50, 66, 3) + eye(70, 66, 3),
    () => '<g transform="rotate(24 60 60)"><circle cx="60" cy="18" r="9" fill="none" stroke="#c8ccd4" stroke-width="6"/><path d="M60 27v72M42 40h36" stroke="#9aa1ae" stroke-width="9"/><path d="M22 68q4 34 38 36 34-2 38-36l8 12M22 68l-8 12" stroke="#c8ccd4" stroke-width="9" fill="none"/></g><path d="M84 0L70 34M100 4L88 30" stroke="#f0a070" stroke-width="3"/>',
    () => twice('<path d="M36 62L12 48M34 78L10 80M38 94L18 110" stroke="#3b3f4a" stroke-width="6" stroke-linecap="round"/><path d="M59 48C36 48 28 66 30 84q6 24 29 26z" fill="#7d8594"/><circle cx="50" cy="60" r="2.5" fill="#f0a070"/><circle cx="38" cy="74" r="2.5" fill="#f0a070"/><circle cx="50" cy="98" r="2.5" fill="#f0a070"/><path d="M52 28Q36 22 40 6" stroke="#c8ccd4" stroke-width="5" fill="none"/>')
        + '<path d="M42 48q0-22 18-22t18 22z" fill="#4c5260"/><path d="M60 48v62" stroke="#2a2023" stroke-width="3"/>' + eye(52, 39, 3, '#ff9a5a') + eye(68, 39, 3, '#ff9a5a'),
    () => '<path d="M50 120V92M66 120V90" stroke="#c8ccd4" stroke-width="3"/><path d="M28 96C26 66 58 56 92 78 78 100 44 106 28 96z" fill="#8f97a6"/><path d="M50 82l58 6-40 14z" fill="#4c5260"/><path d="M36 84C10 60 60 54 44 28" stroke="#c8ccd4" stroke-width="9" fill="none"/><circle cx="44" cy="26" r="10" fill="#c8ccd4"/><path d="M50 20L114 30 98 34 102 44 50 32z" fill="#f0a070"/><path d="M36 18l-12-8 18 4z" fill="#e2664a"/>' + eye(46, 24, 3),
    () => '<rect y="100" width="120" height="20" fill="#2a2023"/><path d="M22 92h18v18H22zM74 92h18v18H74z" fill="#5f6b52"/><path d="M92 82q22-14 24 4 0 14-24 12z" fill="#7d8a68"/><path d="M10 94C12 58 34 48 56 48s42 14 44 46z" fill="#4c5260"/><path d="M14 80h82M34 54v40M56 48v46M78 54v40" stroke="#2a2023" stroke-width="3"/><path d="M36 50V22h8v7h7v-7h10v7h7v-7h8v28z" fill="#8f97a6"/><path d="M51 50V40q5-6 10 0v10z" fill="#ffcf7a"/>' + eye(106, 85, 3),
    // Air
    () => '<path d="M26 120q0-34 34-34t34 34z" fill="#2a2148"/><path d="M60 14c24 26 26 40 18 54-6 12-30 12-36 0-8-16 10-22 18-54z" fill="#8f6fe0"/><path d="M60 38c12 16 12 22 8 30-4 6-12 6-16 0-4-10 4-14 8-30z" fill="#e9dcff"/>' + eye(52, 98, 3, '#d9c8f5') + eye(68, 98, 3, '#d9c8f5'),
    () => '<path d="M76 92C112 92 116 48 96 34c6 24-10 34-26 38z" fill="#c9b8ee"/><path d="M20 118C22 84 44 70 66 72c20 6 24 30 20 46z" fill="#8d78bd"/><path d="M22 54L20 22 40 38h14L72 22 70 54 46 82z" fill="#b29fdd"/><path d="M22 54l24 8 24-8-24 28z" fill="#f3ecff"/><circle cx="46" cy="80" r="4" fill="#1b1533"/>' + eye(36, 53, 3.4) + eye(56, 53, 3.4),
    () => '<path d="M18 52h84v50H18z" fill="#4a3454"/><path d="M18 52q42-40 84 0z" fill="#6a4c74"/><path d="M18 68h84M36 40v62M84 40v62" stroke="#c9a25e" stroke-width="5"/><circle cx="60" cy="70" r="9" fill="#c9a25e"/><path d="M60 67v8" stroke="#1b1533" stroke-width="4"/><path d="M0 104q30-14 60 0t60 0v16H0z" fill="#d9c8f5" opacity=".7"/>',
    () => twice('<path d="M42 62C20 50 6 66 4 104q16-8 20-2 6-10 18-4z" fill="#4d3d78"/>') + '<path d="M32 62L30 24l14 10h32l14-10-2 38q4 46-28 52-32-6-28-52z" fill="#7a66ad"/><path d="M46 78q4 6 8 0 6 6 12 0 4 6 8 0M50 92q4 6 10 0 6 6 10 0" stroke="#d9c8f5" stroke-width="2.5" fill="none"/><circle cx="46" cy="52" r="13" fill="#e9dcff"/><circle cx="74" cy="52" r="13" fill="#e9dcff"/><path d="M55 60h10l-5 12z" fill="#e3a54a"/>' + eye(46, 52, 8, '#f5d76a') + eye(74, 52, 8, '#f5d76a'),
    () => [[22, 10, 34, '#6f9aa8'], [50, -12, 14, '#9f86d6'], [78, 12, 26, '#4f7f95']].map(([x, d, y, c]) => `<path d="M${x + 8} 120q${-d * 2} -24 0 -44T${x + 8} ${y + 10}" stroke="${c}" stroke-width="17" fill="none"/><path d="M${x - 4} ${y + 10}q2-18 18-16 16 4 14 16l-16 2 14 4q-12 12-24 6z" fill="${c}"/>${eye(x + 10, y + 4, 3)}`).join('') + '<path d="M0 108q30-12 60 0t60 0v12H0z" fill="#d9c8f5" opacity=".6"/>',
    () => '<circle cx="90" cy="24" r="12" fill="#e9dcff"/><path d="M4 92C10 60 30 40 58 40s50 22 58 52z" fill="#3c5a50"/><path d="M4 92q18-28 34-24t20-8 22 10 36 22z" fill="#5d8270"/><path d="M36 48l8-24 8 20zM56 42l9-28 9 30z" fill="#22392f"/><path d="M26 80q10 7 20 0M68 80q10 7 20 0" stroke="#f5d76a" stroke-width="4" fill="none" stroke-linecap="round"/><path d="M0 94q30-12 60 0t60 0v26H0z" fill="#b29fdd"/><path d="M0 106q30-10 60 0t60 0v14H0z" fill="#e9dcff" opacity=".7"/>',
]

/** The gradients the pictures share: once in the page. */
export const defs = () => `<svg width="0" height="0" style="position:absolute" aria-hidden="true"><defs>${Object.entries(sky).map(([k, [a, b, c]]) =>
    `<radialGradient id="duel-${k}" cx=".5" cy=".42" r=".8"><stop offset="0" stop-color="${c}" stop-opacity=".85"/><stop offset=".4" stop-color="${b}"/><stop offset="1" stop-color="${a}"/></radialGradient>`).join('')}
<radialGradient id="duel-shade" cx=".5" cy=".45" r=".75"><stop offset=".55" stop-opacity="0"/><stop offset="1" stop-opacity=".6"/></radialGradient></defs></svg>`

/** A card with no picture of its own: a sign made of its name, always the same. */
function sign(name) {
    let x = 2166136261
    for (const c of name) x = Math.imul(x ^ c.codePointAt(0), 16777619) >>> 0
    const next = n => {
        x = Math.imul(x ^ x >>> 15, 2246822519) + 1 >>> 0
        return (x >>> 8) % n
    }
    const arms = 3 + next(6), long = 30 + next(16), wide = 6 + next(14), bend = next(24) - 12
    const arm = Array.from({length: arms}, (_, i) => `<path transform="rotate(${i * 360 / arms} 60 60)" d="M60 60Q${60 - wide + bend} ${60 - long / 2} 60 ${60 - long}Q${60 + wide + bend} ${60 - long / 2} 60 60z"/>`).join('')
    return `<g fill="#fff" opacity=".85">${arm}</g><circle cx="60" cy="60" r="${6 + next(8)}" fill="#120c14"/><circle cx="60" cy="60" r="${46 + next(6)}" fill="none" stroke="#fff" stroke-width="${1 + next(4)}" opacity=".6"/>`
}

/** A card's picture: by its number, if it has one, else by its name. */
export const picture = (id, color, name = '') => `<svg class="duel-art" viewBox="0 0 120 120" preserveAspectRatio="xMidYMid slice" aria-hidden="true"><rect width="120" height="120" fill="url(#duel-${color})"/>${figures[id]?.() ?? sign(name)}<rect width="120" height="120" fill="url(#duel-shade)"/></svg>`
