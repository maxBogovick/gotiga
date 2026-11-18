import type { WeaponKind } from '$lib/defence/types';

/** Общие градиенты значков. Лежат в одном скрытом `<svg>` в `WeaponGrid.svelte`, значки ссылаются на них по `id`. */
export const WEAPON_DEFS = `
<linearGradient id="wg-steel" x1="0" y1="0" x2="1" y2="1"><stop offset="0" stop-color="#f6f9fc"/><stop offset=".4" stop-color="#b3bfcb"/><stop offset=".75" stop-color="#65717d"/><stop offset="1" stop-color="#363e47"/></linearGradient>
<linearGradient id="wg-iron" x1="0" y1="0" x2="1" y2="1"><stop offset="0" stop-color="#9a9fa6"/><stop offset=".5" stop-color="#555a62"/><stop offset="1" stop-color="#25282d"/></linearGradient>
<linearGradient id="wg-wood" x1="0" y1="0" x2="1" y2="1"><stop offset="0" stop-color="#d79a52"/><stop offset=".5" stop-color="#96592b"/><stop offset="1" stop-color="#4b2a14"/></linearGradient>
<linearGradient id="wg-gold" x1="0" y1="0" x2="1" y2="1"><stop offset="0" stop-color="#fff2b0"/><stop offset=".45" stop-color="#e5ac38"/><stop offset="1" stop-color="#85571a"/></linearGradient>
<linearGradient id="wg-clay" x1="0" y1="0" x2="1" y2="1"><stop offset="0" stop-color="#e79a63"/><stop offset=".5" stop-color="#ad5b30"/><stop offset="1" stop-color="#5e2c17"/></linearGradient>
<linearGradient id="wg-red" x1="0" y1="0" x2="1" y2="1"><stop offset="0" stop-color="#ff8a78"/><stop offset=".5" stop-color="#d4322a"/><stop offset="1" stop-color="#7c1511"/></linearGradient>
<linearGradient id="wg-ice" x1="0" y1="0" x2="1" y2="1"><stop offset="0" stop-color="#effdff"/><stop offset=".45" stop-color="#7fd7f4"/><stop offset="1" stop-color="#2a76c6"/></linearGradient>
<linearGradient id="wg-bolt" x1="0" y1="0" x2="0" y2="1"><stop offset="0" stop-color="#ffffff"/><stop offset=".45" stop-color="#ffe86e"/><stop offset="1" stop-color="#8a9bff"/></linearGradient>
<linearGradient id="wg-fire" x1="0" y1="1" x2="0" y2="0"><stop offset="0" stop-color="#d4260f"/><stop offset=".5" stop-color="#ff8a1c"/><stop offset="1" stop-color="#ffe27a"/></linearGradient>
<linearGradient id="wg-fireH" x1="0" y1="0" x2="1" y2="0"><stop offset="0" stop-color="#fff4b4"/><stop offset=".3" stop-color="#ffbb30"/><stop offset=".7" stop-color="#ff5a1a"/><stop offset="1" stop-color="#b81a0a" stop-opacity=".85"/></linearGradient>
<linearGradient id="wg-beam" x1="0" y1="0" x2="0" y2="1"><stop offset="0" stop-color="#ff2a4a" stop-opacity="0"/><stop offset=".35" stop-color="#ff3a5a" stop-opacity=".85"/><stop offset=".5" stop-color="#ffd0d8"/><stop offset=".65" stop-color="#ff3a5a" stop-opacity=".85"/><stop offset="1" stop-color="#ff2a4a" stop-opacity="0"/></linearGradient>
<radialGradient id="wg-glowIce"><stop offset="0" stop-color="#8fe6ff" stop-opacity=".75"/><stop offset="1" stop-color="#8fe6ff" stop-opacity="0"/></radialGradient>
<radialGradient id="wg-glowBolt"><stop offset="0" stop-color="#9fb4ff" stop-opacity=".7"/><stop offset="1" stop-color="#9fb4ff" stop-opacity="0"/></radialGradient>
<radialGradient id="wg-glowFire"><stop offset="0" stop-color="#ffb030" stop-opacity=".8"/><stop offset="1" stop-color="#ff5a1a" stop-opacity="0"/></radialGradient>
<radialGradient id="wg-glowRed"><stop offset="0" stop-color="#ff4a5a" stop-opacity=".85"/><stop offset="1" stop-color="#ff4a5a" stop-opacity="0"/></radialGradient>
<radialGradient id="wg-lens" cx=".4" cy=".4" r=".7"><stop offset="0" stop-color="#ffffff"/><stop offset=".35" stop-color="#ff7a8a"/><stop offset="1" stop-color="#b3122e"/></radialGradient>
<radialGradient id="wg-ball" cx=".35" cy=".3" r=".8"><stop offset="0" stop-color="#b8bdc4"/><stop offset=".55" stop-color="#585d65"/><stop offset="1" stop-color="#1f2226"/></radialGradient>
`;

const O = 'stroke="#1c120c" stroke-width="1.6" stroke-linejoin="round" stroke-linecap="round"';
const star = (x: number, y: number, r: number, fill = '#fff') =>
  `<path d="M${x} ${y - r}L${x + r * 0.28} ${y - r * 0.28}L${x + r} ${y}L${x + r * 0.28} ${y + r * 0.28}L${x} ${y + r}L${x - r * 0.28} ${y + r * 0.28}L${x - r} ${y}L${x - r * 0.28} ${y - r * 0.28}Z" fill="${fill}"/>`;

/** Значки оружия на сетке 64×64: объёмные, со светом сверху слева. Рисует `WeaponGrid.svelte`. */
export const WEAPON_ICON: Record<WeaponKind, string> = {
  crossbow: `
<ellipse cx="32" cy="60.5" rx="13" ry="2" fill="#000" opacity=".28"/>
<g ${O}>
<path d="M30.6 8h2.8v38h-2.8z" fill="url(#wg-wood)"/>
<path d="M27.5 30h9l2.6 29q-6.6 3.6-13.2 0z" fill="url(#wg-wood)"/>
<path d="M5 21C14 8 50 8 59 21" fill="none" stroke-width="9"/>
</g>
<path d="M5 21C14 8 50 8 59 21" fill="none" stroke="url(#wg-wood)" stroke-width="6" stroke-linecap="round"/>
<path d="M8 19.5C16 10 48 10 56 19.5" fill="none" stroke="#ffd9a0" stroke-width="1.2" opacity=".55" stroke-linecap="round"/>
<path d="M6 21.5 32 45.5 58 21.5" fill="none" stroke="#1c120c" stroke-width="3.4" stroke-linejoin="round"/>
<path d="M6 21.5 32 45.5 58 21.5" fill="none" stroke="#f6ecd2" stroke-width="1.4" stroke-linejoin="round"/>
<rect x="25.5" y="26" width="13" height="6" rx="1.8" fill="url(#wg-steel)" ${O}/>
<path d="M32 1.2 36.6 12H27.4z" fill="url(#wg-steel)" ${O}/>
<path d="M30.8 38l-4 5.5 4-1.2zM33.2 38l4 5.5-4-1.2z" fill="#c65f3c" ${O} stroke-width="1"/>
<path d="M28.6 54h6.8" stroke="#ffd9a0" stroke-width="1" opacity=".5"/>
`,

  shotgun: `
<g transform="translate(1.5 3) scale(.92)"><ellipse cx="29" cy="58" rx="22" ry="2" fill="#000" opacity=".25"/>
<circle cx="52" cy="39" r="13" fill="url(#wg-glowFire)"/>
<g ${O}>
<path d="M2.5 41 15 34v11L9.5 55.5Q5 56 3 51z" fill="url(#wg-wood)"/>
<path d="M14 32.5h11V46H14z" fill="url(#wg-iron)"/>
<path d="M25 35h17v8H25z" fill="url(#wg-steel)"/>
<path d="M42 33.5 50.5 27v24L42 44.5z" fill="url(#wg-steel)"/>
<path d="M16.5 36h6v6h-6z" fill="url(#wg-gold)" stroke-width="1.2"/>
<path d="M28 34.4h2.4v9.2H28zM36 34.4h2.4v9.2H36z" fill="url(#wg-gold)" stroke-width="1.2"/>
</g>
<path d="M25.5 36.5h16" stroke="#fff" stroke-width=".9" opacity=".75"/>
<ellipse cx="50.5" cy="39" rx="2.6" ry="11.5" fill="#241812" stroke="#1c120c" stroke-width="1.2"/>
<g fill="url(#wg-gold)" stroke="#1c120c" stroke-width=".8" stroke-linejoin="round">
<path d="M0-3.6 1.8 0 0 3.6-1.8 0z" transform="translate(57 22) rotate(-35)"/>
<path d="M0-3.6 1.8 0 0 3.6-1.8 0z" transform="translate(61 30.5) rotate(-15)"/>
<path d="M0-3.6 1.8 0 0 3.6-1.8 0z" transform="translate(62.2 39) rotate(0)"/>
<path d="M0-3.6 1.8 0 0 3.6-1.8 0z" transform="translate(61 47.5) rotate(15)"/>
<path d="M0-3.6 1.8 0 0 3.6-1.8 0z" transform="translate(57 56) rotate(35)"/>
</g>
</g>
`,

  boomerang: `
<path d="M4 41C14 41 22 47 24 59" fill="none" stroke="#bfe9f7" stroke-width="1.8" stroke-linecap="round" stroke-dasharray="1 4" opacity=".7"/>
<path d="M2 33C12 33 17 36 20 40" fill="none" stroke="#bfe9f7" stroke-width="1.4" stroke-linecap="round" stroke-dasharray="1 4" opacity=".55"/>
<g ${O}>
<path d="M9 12C33 7 57 24 53.5 56H39C41 39 29 29 9 31z" fill="url(#wg-wood)"/>
<path d="M9 12 13.6 11.4v19.8L9 31z" fill="url(#wg-gold)"/>
<path d="M39 56h14.5v-5.2H39.8z" fill="url(#wg-gold)"/>
</g>
<path d="M14 16C34 12.5 50 26 47.4 51" fill="none" stroke="#ffd9a0" stroke-width="1.4" opacity=".6" stroke-linecap="round"/>
<path d="M18 14.5 17.2 29.6M24.5 15.4 24 29.8M31 18.4 31.5 31M37.6 23 40.5 36" fill="none" stroke="#3b200f" stroke-width="1.3" opacity=".6" stroke-linecap="round"/>
<path d="M14 34C27 34.5 35 41 36.6 51" fill="none" stroke="#2c1608" stroke-width="1.2" opacity=".45" stroke-linecap="round"/>
`,

  iceStaff: `
<circle cx="42" cy="18" r="20" fill="url(#wg-glowIce)"/>
<g ${O}>
<path d="M8 57.5 34 31.5 38 35.5 12 61.5z" fill="url(#wg-wood)"/>
<path d="M18.1 46.8 22.7 51.4M25.9 39 30.5 43.6" stroke-width="5.6" fill="none"/>
</g>
<path d="M18.1 46.8 22.7 51.4M25.9 39 30.5 43.6" stroke="url(#wg-steel)" stroke-width="3.2" fill="none" stroke-linecap="round"/>
<path d="M42 2.5 51 12 47 28 40 32 34 26 33 12z" fill="url(#wg-ice)" ${O}/>
<path d="M42 2.5 33 12 34 26 40 32 42 12z" fill="#fff" opacity=".38"/>
<path d="M42 12 51 12 47 28 40 32z" fill="#143f86" opacity=".32"/>
<path d="M42 2.5V12M33 12H51M42 12 40 32" stroke="#1c4f9a" stroke-width=".8" opacity=".55" fill="none"/>
<path d="M33.5 30 36 27.5l4.6 4.6-2.5 2.5z" fill="url(#wg-steel)" ${O}/>
<path d="M33.4 30.2C30 26 32 19 35 17M40.6 32.2C46 32 50 28 51 22" fill="none" stroke="#1c120c" stroke-width="3.6" stroke-linecap="round"/>
<path d="M33.4 30.2C30 26 32 19 35 17M40.6 32.2C46 32 50 28 51 22" fill="none" stroke="url(#wg-steel)" stroke-width="1.8" stroke-linecap="round"/>
${star(57, 7, 4.5)}${star(24, 14, 3.2, '#d8f6ff')}${star(55, 33, 2.6, '#d8f6ff')}${star(13, 28, 2.2, '#d8f6ff')}
`,

  chainLightning: `
<circle cx="32" cy="32" r="31" fill="url(#wg-glowBolt)"/>
<g fill="none" stroke-linecap="round" stroke-linejoin="round">
<path d="M37 27 49 20 45 12 57 7M25 40 14 46 18 53 7 58" stroke="#6f8cff" stroke-width="5" opacity=".45"/>
<path d="M37 27 49 20 45 12 57 7M25 40 14 46 18 53 7 58" stroke="#dbe8ff" stroke-width="2"/>
</g>
<path d="M39 1.5 15 34.5h13.5L21 62.5 51 25.5H36z" fill="url(#wg-bolt)" stroke="#33267a" stroke-width="1.6" stroke-linejoin="round"/>
<path d="M37 6 20.5 31h11" fill="none" stroke="#fff" stroke-width="1.4" opacity=".8" stroke-linecap="round"/>
<g fill="#fff" stroke="#4a63d6" stroke-width="1.6"><circle cx="57" cy="7" r="2.6"/><circle cx="7" cy="58" r="2.6"/><circle cx="49" cy="20" r="2"/><circle cx="14" cy="46" r="2"/></g>
`,

  firePots: `
<ellipse cx="32" cy="60.5" rx="18" ry="2.2" fill="#000" opacity=".28"/>
<circle cx="32" cy="16" r="22" fill="url(#wg-glowFire)"/>
<g ${O}>
<path d="M21 29C8 33 5.5 55 32 59.5 58.5 55 56 33 43 29z" fill="url(#wg-clay)"/>
<ellipse cx="32" cy="29" rx="11.5" ry="4" fill="#8a4524"/>
</g>
<ellipse cx="32" cy="29.4" rx="8.6" ry="2.6" fill="#2b1208"/>
<path d="M27 28.6Q32 19 37 28.6z" fill="#d9c093" ${O} stroke-width="1.3"/>
<path d="M10.5 40Q32 47.5 53.5 40" fill="none" stroke="#1c120c" stroke-width="4"/>
<path d="M10.5 40Q32 47.5 53.5 40" fill="none" stroke="#ecd6a4" stroke-width="2"/>
<ellipse cx="21.5" cy="44" rx="3.2" ry="6.5" fill="#fff" opacity=".22" transform="rotate(18 21.5 44)"/>
<path d="M20 50l4-3-2.5-4M44 49l-4 2.2" fill="none" stroke="#ff9a1f" stroke-width="1.3" stroke-linecap="round" opacity=".9"/>
<path d="M32 1C35 7 41 10 40 17.5 39.4 22 36 24.4 32 24.4 28 24.4 24.6 22 24 17.5 23.4 13.5 27 12 28 6.5 30 8.5 31 5.5 32 1z" fill="url(#wg-fire)" stroke="#8a1c08" stroke-width="1.2" stroke-linejoin="round"/>
<path d="M32 11C34 14 37 16 36 19.6 35.5 21.8 34 23 32 23 30 23 28.5 21.8 28 19.6 27.5 17 30 16 32 11z" fill="#ffee9a"/>
<g fill="#ffd060"><circle cx="43" cy="9" r="1.2"/><circle cx="21" cy="12" r="1"/><circle cx="47" cy="17" r=".9"/></g>
`,

  laser: `
<rect x="26" y="20" width="32" height="24" fill="url(#wg-beam)"/>
<circle cx="56.5" cy="32" r="9" fill="url(#wg-glowRed)"/>
<rect x="28" y="30" width="29" height="4" rx="2" fill="#fff"/>
${star(56.5, 32, 7.5)}${star(56.5, 32, 4.4, '#ff8a9a')}
<g ${O}>
<rect x="2.5" y="21" width="18" height="22" rx="3" fill="url(#wg-gold)"/>
<circle cx="25" cy="32" r="10" fill="url(#wg-iron)"/>
</g>
<path d="M7 25v14M11 25v14M15 25v14" stroke="#4a2f0d" stroke-width="1.4" opacity=".7"/>
<circle cx="25" cy="32" r="6.6" fill="url(#wg-lens)" stroke="#1c120c" stroke-width="1.2"/>
<circle cx="22.6" cy="29.6" r="1.8" fill="#fff" opacity=".9"/>
<path d="M5 22.5h12" stroke="#fff6c8" stroke-width="1" opacity=".7"/>
`,

  mines: `
<ellipse cx="32" cy="57" rx="22" ry="3" fill="#000" opacity=".3"/>
<circle cx="32" cy="34" r="22" fill="url(#wg-glowRed)" opacity=".35"/>
<g fill="url(#wg-iron)" stroke="#1c120c" stroke-width="1.5" stroke-linejoin="round">
<path d="M-3.4-14 0-26 3.4-14z" transform="translate(32 34)"/>
<path d="M-3.4-14 0-26 3.4-14z" transform="translate(32 34) rotate(45)"/>
<path d="M-3.4-14 0-26 3.4-14z" transform="translate(32 34) rotate(90)"/>
<path d="M-3.4-14 0-26 3.4-14z" transform="translate(32 34) rotate(135)"/>
<path d="M-3.4-14 0-26 3.4-14z" transform="translate(32 34) rotate(225)"/>
<path d="M-3.4-14 0-26 3.4-14z" transform="translate(32 34) rotate(270)"/>
<path d="M-3.4-14 0-26 3.4-14z" transform="translate(32 34) rotate(315)"/>
<path d="M-3.4-14 0-26 3.4-14z" transform="translate(32 34) rotate(180)"/>
</g>
<circle cx="32" cy="34" r="16.5" fill="url(#wg-ball)" stroke="#1c120c" stroke-width="1.6"/>
<path d="M20.5 26.5A14 14 0 0 1 32 20" fill="none" stroke="#fff" stroke-width="1.8" opacity=".55" stroke-linecap="round"/>
<circle cx="32" cy="34" r="10.5" fill="none" stroke="url(#wg-gold)" stroke-width="2.2"/>
<circle cx="32" cy="34" r="5.4" fill="url(#wg-gold)" stroke="#1c120c" stroke-width="1.2"/>
<circle cx="32" cy="34" r="2.7" fill="#ff3b2a"/>
<circle cx="31.2" cy="33.2" r=".9" fill="#fff"/>
`,

  flamethrower: `
<path d="M36 28.5C44 22 52 15 61 8 58 19 63 25.5 61 32.5 63 40 58 45 60 56 52 50 44 43 36 36.5z" fill="url(#wg-fireH)" stroke="#8a1c08" stroke-width="1.2" stroke-linejoin="round"/>
<path d="M37 31C45 27 52 23 57 20 56 26 58 29 57 32.5 58 37 55 40 56 45 50 41 43 37.5 37 35z" fill="#fff4b4" opacity=".85"/>
<g fill="#ffd060"><circle cx="48" cy="12" r="1.2"/><circle cx="53" cy="49" r="1.2"/><circle cx="46" cy="52" r="1"/></g>
<g ${O}>
<path d="M4 25h17q2 0 2 2v27q0 2-2 2H4q-2 0-2-2V27q0-2 2-2z" fill="url(#wg-red)"/>
<path d="M8.5 19.5h8v5.5h-8z" fill="url(#wg-steel)"/>
<path d="M21 39C27 39 22 33 27 33" fill="none" stroke-width="4.4"/>
<path d="M25 29h11v8H25z" fill="url(#wg-steel)"/>
<path d="M34 26.5h4.6v13H34z" fill="url(#wg-gold)"/>
</g>
<path d="M21 39C27 39 22 33 27 33" fill="none" stroke="#6a4a2c" stroke-width="2"/>
<path d="M2.5 31h20M2.5 47h20" stroke="url(#wg-gold)" stroke-width="3.2"/>
<path d="M6 28v24" stroke="#fff" stroke-width="1.8" opacity=".35" stroke-linecap="round"/>
<path d="M25.5 30.5h10" stroke="#fff" stroke-width=".9" opacity=".8"/>
`,

  ram: `
<ellipse cx="32" cy="59" rx="28" ry="2.2" fill="#000" opacity=".27"/>
<g ${O}>
<rect x="2.5" y="38" width="40" height="17" rx="4" fill="url(#wg-wood)"/>
<path d="M11 37.2h4.4v19H11zM27 37.2h4.4v19H27z" fill="url(#wg-iron)" stroke-width="1.3"/>
<path d="M40 36.500h9c8 0 12.500 4.500 12 10S57 57.500 49 57.500h-9z" fill="url(#wg-iron)"/>
<path d="M45 37C37 29 41 16 52 15.500 61 15 64 25 59.500 32.500 58.500 27.500 54 24.500 50 27 47 29.500 48 34.500 52 37z" fill="url(#wg-steel)"/>
</g>
<path d="M44 21.500C47 18 52 18 55 20.500" fill="none" stroke="#fff" stroke-width="1.400" opacity=".7" stroke-linecap="round"/>
<path d="M47 30C48 26.500 52 25 55 26.500" fill="none" stroke="#3b4550" stroke-width="1" opacity=".5" stroke-linecap="round"/>
<path d="M7 41.500h31M7 46h31M7 50.500h31" stroke="#3b200f" stroke-width="1" opacity=".35"/>
<path d="M6 40.200h34" stroke="#ffd9a0" stroke-width="1.200" opacity=".5"/>
<path d="M42 38.700h9" stroke="#fff" stroke-width="1" opacity=".4"/>
<circle cx="52.500" cy="43.500" r="2.700" fill="#f0b030" stroke="#1c120c" stroke-width="1.200"/>
<circle cx="53" cy="43.500" r="1" fill="#1c120c"/>
<path d="M57 52l2.600-.6" stroke="#1c120c" stroke-width="1.700" stroke-linecap="round"/>
<path d="M60 13.500l2.500-3M62.500 19l1.500-1.500" stroke="#fff" stroke-width="1.700" stroke-linecap="round" opacity=".85"/>
`,

  magnet: `
<ellipse cx="32" cy="58" rx="17" ry="2.2" fill="#000" opacity=".27"/>
<path d="M16 10v24c0 10 6 18 16 18s16-8 16-18V10" fill="none" stroke="#1c120c" stroke-width="16" stroke-linejoin="round"/>
<path d="M16 10v24c0 10 6 18 16 18s16-8 16-18V10" fill="none" stroke="url(#wg-red)" stroke-width="12" stroke-linejoin="round"/>
<path d="M12.600 12v22c0 11.500 7.500 21 19.400 21" fill="none" stroke="#ffc2b8" stroke-width="1.800" opacity=".6" stroke-linecap="round"/>
<g ${O}>
<rect x="9.500" y="7" width="13" height="14" rx="1.500" fill="url(#wg-steel)"/>
<rect x="41.500" y="7" width="13" height="14" rx="1.500" fill="url(#wg-steel)"/>
</g>
<path d="M11 9h3M43 9h3" stroke="#fff" stroke-width="1.800" stroke-linecap="round"/>
<path d="M25 13Q32 21 39 13M25 19Q32 27 39 19" fill="none" stroke="#ffe27a" stroke-width="1.600" stroke-linecap="round" stroke-dasharray="1.500 3.500"/>
${star(32, 8, 3.600, '#fff2a8')}${star(32, 29, 2.600, '#fff2a8')}
`,
};
