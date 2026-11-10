// Подписи чисел баланса «Обороны работы» для формы в админке (§ 32).
// Путь числа — ключ (`boss.beamLife`). Обязательны en и ru; остальные языки
// берут en, как и весь словарь (`FALLBACK`). Файл собран по таблице чисел
// `defence-core/src/balance.rs`: новое число — новая строка здесь.

export type BalanceText = { en: string; ru: string };

export const BALANCE_LABELS: Record<string, BalanceText> = {
 "pests.mouseHp": {
  "en": "Mouse: health in the first wave (grows later)",
  "ru": "Здоровье мыши в первой волне (дальше растёт)"
 },
 "pests.mouseArmor": {
  "en": "Mouse: armour: taken off every hit",
  "ru": "Броня мыши: вычитается из каждого удара"
 },
 "pests.mouseSpeed": {
  "en": "Mouse: speed, cells per step",
  "ru": "Скорость мыши: клеток за шаг"
 },
 "pests.mouseHit": {
  "en": "Mouse: damage per hit",
  "ru": "Урон мыши за удар"
 },
 "pests.mousePeriod": {
  "en": "Mouse: steps between hits",
  "ru": "Шагов между ударами мыши"
 },
 "pests.mouseRange": {
  "en": "Mouse: hit range",
  "ru": "Дальность удара мыши"
 },
 "pests.mouseRadius": {
  "en": "Mouse: size (radius)",
  "ru": "Размер мыши: радиус, по нему вредители не встают друг на друга"
 },
 "pests.mouseKnockback": {
  "en": "Mouse: knockback of a card it hits",
  "ru": "На сколько мыши отбрасывает карту при ударе"
 },
 "pests.mothHp": {
  "en": "Moth: health in the first wave (grows later)",
  "ru": "Здоровье моли в первой волне (дальше растёт)"
 },
 "pests.mothArmor": {
  "en": "Moth: armour: taken off every hit",
  "ru": "Броня моли: вычитается из каждого удара"
 },
 "pests.mothSpeed": {
  "en": "Moth: speed, cells per step",
  "ru": "Скорость моли: клеток за шаг"
 },
 "pests.mothHit": {
  "en": "Moth: damage per hit",
  "ru": "Урон моли за удар"
 },
 "pests.mothPeriod": {
  "en": "Moth: steps between hits",
  "ru": "Шагов между ударами моли"
 },
 "pests.mothRange": {
  "en": "Moth: hit range",
  "ru": "Дальность удара моли"
 },
 "pests.mothRadius": {
  "en": "Moth: size (radius)",
  "ru": "Размер моли: радиус, по нему вредители не встают друг на друга"
 },
 "pests.dampHp": {
  "en": "Damp: health in the first wave (grows later)",
  "ru": "Здоровье сырости в первой волне (дальше растёт)"
 },
 "pests.dampArmor": {
  "en": "Damp: armour: taken off every hit",
  "ru": "Броня сырости: вычитается из каждого удара"
 },
 "pests.dampSpeed": {
  "en": "Damp: speed, cells per step",
  "ru": "Скорость сырости: клеток за шаг"
 },
 "pests.dampHit": {
  "en": "Damp: damage per hit",
  "ru": "Урон сырости за удар"
 },
 "pests.dampPeriod": {
  "en": "Damp: steps between hits",
  "ru": "Шагов между ударами сырости"
 },
 "pests.dampRange": {
  "en": "Damp: hit range",
  "ru": "Дальность удара сырости"
 },
 "pests.dampRadius": {
  "en": "Damp: size (radius)",
  "ru": "Размер сырости: радиус, по нему вредители не встают друг на друга"
 },
 "pests.sunbeamSpeed": {
  "en": "Sunbeam: speed, cells per step",
  "ru": "Скорость луча солнца: клеток за шаг"
 },
 "pests.sunbeamHit": {
  "en": "Sunbeam: damage per hit",
  "ru": "Урон луча солнца за удар"
 },
 "pests.sunbeamPeriod": {
  "en": "Sunbeam: steps between hits",
  "ru": "Шагов между ударами луча солнца"
 },
 "pests.sunbeamRange": {
  "en": "Sunbeam: hit range",
  "ru": "Дальность удара луча солнца"
 },
 "pests.catHp": {
  "en": "Cat: health in the first wave (grows later)",
  "ru": "Здоровье кота в первой волне (дальше растёт)"
 },
 "pests.catArmor": {
  "en": "Cat: armour: taken off every hit",
  "ru": "Броня кота: вычитается из каждого удара"
 },
 "pests.catSpeed": {
  "en": "Cat: speed, cells per step",
  "ru": "Скорость кота: клеток за шаг"
 },
 "pests.catHit": {
  "en": "Cat: damage per hit",
  "ru": "Урон кота за удар"
 },
 "pests.catPeriod": {
  "en": "Cat: steps between hits",
  "ru": "Шагов между ударами кота"
 },
 "pests.catRange": {
  "en": "Cat: hit range",
  "ru": "Дальность удара кота"
 },
 "pests.catRadius": {
  "en": "Cat: size (radius)",
  "ru": "Размер кота: радиус, по нему вредители не встают друг на друга"
 },
 "pests.catKnockback": {
  "en": "Cat: knockback of a card it hits",
  "ru": "На сколько кота отбрасывает карту при ударе"
 },
 "pests.sunBossHp": {
  "en": "Sun boss: health in the first wave (grows later)",
  "ru": "Здоровье солнечного босса в первой волне (дальше растёт)"
 },
 "pests.sunBossArmor": {
  "en": "Sun boss: armour: taken off every hit",
  "ru": "Броня солнечного босса: вычитается из каждого удара"
 },
 "pests.fireBeamSpeed": {
  "en": "Boss beam: speed, cells per step",
  "ru": "Скорость луча босса: клеток за шаг"
 },
 "pests.fireBeamHit": {
  "en": "Boss beam: damage per hit",
  "ru": "Урон луча босса за удар"
 },
 "pests.fireBeamPeriod": {
  "en": "Boss beam: steps between hits",
  "ru": "Шагов между ударами луча босса"
 },
 "pests.fireBeamRange": {
  "en": "Boss beam: hit range",
  "ru": "Дальность удара луча босса"
 },
 "pests.vsMothCloth": {
  "en": "Moth damage to cloth, %",
  "ru": "Урон моли по ткани, %"
 },
 "pests.vsMouseWood": {
  "en": "Mouse damage to wood, %",
  "ru": "Урон мыши по дереву, %"
 },
 "pests.vsCatCeramic": {
  "en": "Cat damage to ceramic, %",
  "ru": "Урон кота по керамике, %"
 },
 "pests.vsDampWoodMetal": {
  "en": "Damp damage to wood and metal, %",
  "ru": "Урон сырости по дереву и металлу, %"
 },
 "pests.vsDampCloth": {
  "en": "Damp damage to cloth, %",
  "ru": "Урон сырости по ткани, %"
 },
 "pests.vsBeamResin": {
  "en": "Beam damage to resin, %",
  "ru": "Урон лучей по смоле, %"
 },
 "pests.vsBeamCloth": {
  "en": "Beam damage to cloth, %",
  "ru": "Урон лучей по ткани, %"
 },
 "pests.puddleRadius": {
  "en": "Wet patch radius",
  "ru": "Радиус мокрого пятна"
 },
 "pests.puddleSteps": {
  "en": "How long a wet patch lies",
  "ru": "Сколько шагов лежит мокрое пятно"
 },
 "pests.puddlesMax": {
  "en": "Most wet patches in the room",
  "ru": "Больше стольких пятен в комнате не бывает"
 },
 "pests.dripEvery": {
  "en": "How often damp drops a patch",
  "ru": "Через сколько шагов сырость роняет пятно"
 },
 "pests.puddleHurtEvery": {
  "en": "How often a patch hurts a card standing in it",
  "ru": "Как часто пятно ранит карту, что в нём стоит"
 },
 "pests.puddleHurt": {
  "en": "Patch damage to a card",
  "ru": "Урон пятна карте"
 },
 "pests.puddleWorkEvery": {
  "en": "How often a patch near the work spoils it",
  "ru": "Как часто пятно у работы её портит"
 },
 "pests.puddleWorkReach": {
  "en": "How close to the work a patch spoils it",
  "ru": "Как близко к работе пятно её портит"
 },
 "pests.puddleWorkHurt": {
  "en": "Patch damage to the work",
  "ru": "Урон пятна работе"
 },
 "pests.saltHurt": {
  "en": "Damage to damp standing on dry salt",
  "ru": "Урон сырости, стоящей на соли"
 },
 "pests.saltHurtEvery": {
  "en": "How often dry salt hurts damp",
  "ru": "Как часто сухая соль ранит сырость"
 },
 "pests.sunbeamLife": {
  "en": "How long a sunbeam shines if not stopped",
  "ru": "Сколько шагов светит луч солнца, если его не остановили"
 },
 "pests.sunbeamOut": {
  "en": "Steps a card must stand on the line to put a sunbeam out",
  "ru": "Сколько шагов карта должна стоять на линии, чтобы луч солнца погас"
 },
 "pests.sunbeamBlock": {
  "en": "Width of the line where a card stops a sunbeam",
  "ru": "Ширина линии, на которой карта гасит луч солнца"
 },
 "pests.entrySpread": {
  "en": "Spread of the entry point along a side",
  "ru": "Разброс места выхода вредителя вдоль стороны комнаты"
 },
 "pests.slowedPercent": {
  "en": "Speed of a slowed pest, % of normal",
  "ru": "Скорость замедленного вредителя, % от обычной"
 },
 "pests.minSpeedPercent": {
  "en": "Cat speed never falls below this (bell), %",
  "ru": "Ниже этого скорость кота не падает от колокольчика, %"
 },
 "boss.intro": {
  "en": "Steps from the boss appearing to the first beam",
  "ru": "Шагов от выхода босса до первого луча"
 },
 "boss.period1": {
  "en": "Steps between beams, phase 1",
  "ru": "Шагов между лучами в первой фазе"
 },
 "boss.period2": {
  "en": "Steps between beams, phase 2",
  "ru": "Шагов между лучами во второй фазе"
 },
 "boss.period3": {
  "en": "Steps between beams, phase 3",
  "ru": "Шагов между лучами в третьей фазе"
 },
 "boss.queue": {
  "en": "How many next beams are shown in advance",
  "ru": "Сколько ближайших лучей видно заранее"
 },
 "boss.lastPhaseBeams": {
  "en": "Beams at once in the last phase (after wave 1)",
  "ru": "Сколько лучей сразу в последней фазе (после первой волны)"
 },
 "boss.firstWaveSpeed": {
  "en": "Beam speed in the first wave, %",
  "ru": "Скорость лучей в первой волне, %"
 },
 "boss.beamSpeed": {
  "en": "Boss beam speed in other waves, %",
  "ru": "Скорость лучей босса в остальных волнах, %"
 },
 "boss.beamLife": {
  "en": "How long a boss beam shines if not reflected",
  "ru": "Сколько шагов светит луч босса, если его не отразили"
 },
 "boss.reflectEvery": {
  "en": "How often a reflected beam hits the boss",
  "ru": "Как часто отражённый луч бьёт босса"
 },
 "boss.reflectHit": {
  "en": "Boss damage per reflection",
  "ru": "Урон боссу от одного отражения"
 },
 "boss.summonEvery": {
  "en": "How often the boss calls pests",
  "ru": "Как часто босс вызывает вредителей"
 },
 "boss.summonCap": {
  "en": "The boss calls no pests above this many",
  "ru": "Больше стольких вредителей босс не вызывает"
 },
 "boss.summonMice": {
  "en": "Mice called at a time",
  "ru": "Сколько мышей он вызывает за раз"
 },
 "boss.summonMoths": {
  "en": "Moths called at a time (last phase)",
  "ru": "Сколько молей он вызывает за раз в последней фазе"
 },
 "boss.burnEvery": {
  "en": "How often a burning work loses health",
  "ru": "Как часто горящая работа теряет здоровье"
 },
 "boss.burnHit": {
  "en": "Burn damage per fire level",
  "ru": "Урон горящей работе за уровень огня"
 },
 "boss.fireMax": {
  "en": "Highest fire level",
  "ru": "Высший уровень огня"
 },
 "boss.quenchSteps": {
  "en": "Steps to put out one fire level",
  "ru": "Шагов тушения на одну ступень огня"
 },
 "boss.quenchReach": {
  "en": "How close to the work a card puts the fire out",
  "ru": "Как близко к работе карта тушит"
 },
 "boss.quenchAim": {
  "en": "How close to the work the mouse must be to put it out",
  "ru": "Как близко к работе должна быть мышь при тушении"
 },
 "boss.saltReach": {
  "en": "How close to the work dry salt puts the fire out",
  "ru": "Как близко к работе сухая соль гасит огонь"
 },
 "boss.paceSolo": {
  "en": "Beam pauses and speed, squad of 1, % (more is easier)",
  "ru": "Паузы между лучами и их время у отряда из 1 карты, % (больше — легче)"
 },
 "boss.pacePair": {
  "en": "The same, squad of 2, %",
  "ru": "То же у отряда из 2 карт, %"
 },
 "boss.paceTrio": {
  "en": "The same, squad of 3, %",
  "ru": "То же у отряда из 3 карт, %"
 },
 "boss.hpShareSolo": {
  "en": "Boss health, squad of 1, % of full",
  "ru": "Здоровье босса у отряда из 1 карты, % от полного"
 },
 "boss.hpSharePair": {
  "en": "Boss health, squad of 2, %",
  "ru": "Здоровье босса у отряда из 2 карт, %"
 },
 "boss.hpShareTrio": {
  "en": "Boss health, squad of 3, %",
  "ru": "Здоровье босса у отряда из 3 карт, %"
 },
 "growth.wave": {
  "en": "Pest health growth per wave, %",
  "ru": "Прирост здоровья вредителей за каждую волну, %"
 },
 "growth.level": {
  "en": "Pest health growth per squad defence level above 1, %",
  "ru": "Прирост здоровья за каждый уровень обороны отряда выше первого, %"
 },
 "hard.hpPercent": {
  "en": "Pest health, %",
  "ru": "Здоровье вредителей, %"
 },
 "hard.countPercent": {
  "en": "Pest group size, %",
  "ru": "Размер групп вредителей, %"
 },
 "hard.speedPercent": {
  "en": "Pest speed, %",
  "ru": "Скорость вредителей, %"
 },
 "hard.beamSpeedPercent": {
  "en": "Beam speed, %",
  "ru": "Скорость лучей, %"
 },
 "hard.beamRatePercent": {
  "en": "Boss beam frequency, % (more is more often)",
  "ru": "Частота лучей босса, % (больше — чаще)"
 },
 "hard.firePercent": {
  "en": "Fire damage, %",
  "ru": "Урон от огня, %"
 },
 "hard.pricePercent": {
  "en": "Shop and service prices, %",
  "ru": "Цены «Магазина» и услуг, %"
 },
 "economy.killDustMouse": {
  "en": "Dust per kill: mouse",
  "ru": "Пыль за побитого вредителя: мышь"
 },
 "economy.killDustMoth": {
  "en": "Dust per kill: moth",
  "ru": "Пыль за побитого вредителя: моль"
 },
 "economy.killDustDamp": {
  "en": "Dust per kill: damp",
  "ru": "Пыль за побитого вредителя: сырость"
 },
 "economy.killDustSunbeam": {
  "en": "Dust per kill: sunbeam",
  "ru": "Пыль за побитого вредителя: луч солнца"
 },
 "economy.killDustCat": {
  "en": "Dust per kill: cat",
  "ru": "Пыль за побитого вредителя: кота"
 },
 "economy.killDustSunBoss": {
  "en": "Dust per kill: boss",
  "ru": "Пыль за побитого вредителя: босса"
 },
 "economy.killDustFireBeam": {
  "en": "Dust per kill: boss beam",
  "ru": "Пыль за побитого вредителя: луч босса"
 },
 "economy.waveDustBase": {
  "en": "Dust for a won wave: base",
  "ru": "Пыль за выигранную волну: основа"
 },
 "economy.waveDustStep": {
  "en": "Dust for a won wave: added per wave number",
  "ru": "Пыль за выигранную волну: прибавка за номер волны"
 },
 "economy.offerSize": {
  "en": "Items the shop offers after a wave",
  "ru": "Сколько предметов предлагает «Магазин» после волны"
 },
 "economy.stackMax": {
  "en": "Times one item can be bought per game",
  "ru": "Сколько раз один предмет можно купить за партию"
 },
 "economy.healPrice": {
  "en": "Price: heal the squad",
  "ru": "Цена лечения отряда"
 },
 "economy.repairPrice": {
  "en": "Price: first repair of the work",
  "ru": "Цена первой починки работы"
 },
 "economy.repairStep": {
  "en": "Each next repair costs more by",
  "ru": "На сколько каждая следующая починка дороже"
 },
 "economy.repairAmount": {
  "en": "Work health a repair restores",
  "ru": "Сколько здоровья работы возвращает починка"
 },
 "economy.replacePrice": {
  "en": "Price: replace a helper",
  "ru": "Цена замены помощника"
 },
 "economy.priceArmorAll": {
  "en": "Price: Armour for all",
  "ru": "Цена предмета «Броня всем»"
 },
 "economy.priceHealthAll": {
  "en": "Price: Health for all",
  "ru": "Цена предмета «Здоровье всем»"
 },
 "economy.priceDamageAll": {
  "en": "Price: Damage for all",
  "ru": "Цена предмета «Урон всем»"
 },
 "economy.priceHelperReach": {
  "en": "Price: Helper reach",
  "ru": "Цена предмета «Дальность помощников»"
 },
 "economy.priceHelperArmor": {
  "en": "Price: Helper armour",
  "ru": "Цена предмета «Броня помощников»"
 },
 "economy.priceHeroSpeed": {
  "en": "Price: Hero speed",
  "ru": "Цена предмета «Скорость героя»"
 },
 "economy.priceHeroHealth": {
  "en": "Price: Hero health",
  "ru": "Цена предмета «Здоровье героя»"
 },
 "economy.priceWorkShield": {
  "en": "Price: Work shield",
  "ru": "Цена предмета «Защита работы»"
 },
 "economy.priceWorkArmor": {
  "en": "Price: Work armour",
  "ru": "Цена предмета «Броня работы»"
 },
 "economy.priceStillGuard": {
  "en": "Price: Still guard",
  "ru": "Цена предмета «Стойка»"
 },
 "economy.priceShieldLonger": {
  "en": "Price: Longer shield",
  "ru": "Цена предмета «Щит дольше»"
 },
 "economy.priceHealMore": {
  "en": "Price: Stronger heal",
  "ru": "Цена предмета «Лечение сильнее»"
 },
 "economy.priceAreaWider": {
  "en": "Price: Wider area strike",
  "ru": "Цена предмета «Удар по площади шире»"
 },
 "economy.priceSlowLonger": {
  "en": "Price: Longer slow",
  "ru": "Цена предмета «Замедление дольше»"
 },
 "economy.priceQuicker": {
  "en": "Price: Quick abilities",
  "ru": "Цена предмета «Быстрые способности»"
 },
 "economy.priceExtraLand": {
  "en": "Price: Extra land",
  "ru": "Цена предмета «Лишняя земля»"
 },
 "economy.priceMothNet": {
  "en": "Price: Against moths",
  "ru": "Цена предмета «Против моли»"
 },
 "economy.priceMouseBane": {
  "en": "Price: Against mice",
  "ru": "Цена предмета «Против мышей»"
 },
 "economy.priceSponge": {
  "en": "Price: Against damp",
  "ru": "Цена предмета «Против сырости»"
 },
 "economy.priceCurtain": {
  "en": "Price: Curtain",
  "ru": "Цена предмета «Занавеска»"
 },
 "economy.priceCatBell": {
  "en": "Price: Cat bell",
  "ru": "Цена предмета «Колокольчик для кота»"
 },
 "economy.priceThorns": {
  "en": "Price: Thorns",
  "ru": "Цена предмета «Шипы»"
 },
 "economy.priceDustMagnet": {
  "en": "Price: More dust",
  "ru": "Цена предмета «Больше пыли»"
 },
 "economy.pricePierce": {
  "en": "Price: Piercing shot",
  "ru": "Цена предмета «Пробивающий выстрел»"
 },
 "items.armorAll": {
  "en": "Armour for all: to every card’s armour",
  "ru": "К броне всех карт"
 },
 "items.healthAll": {
  "en": "Health for all: to every card’s health",
  "ru": "К здоровью всех карт"
 },
 "items.damageAll": {
  "en": "Damage for all: to every card’s damage",
  "ru": "К урону всех карт"
 },
 "items.helperReach": {
  "en": "Helper reach: to helper hit radius",
  "ru": "К радиусу удара помощников"
 },
 "items.helperArmor": {
  "en": "Helper armour: to helper armour",
  "ru": "К броне помощников"
 },
 "items.heroSpeed": {
  "en": "Hero speed: to hero speed",
  "ru": "К скорости героя"
 },
 "items.heroHealth": {
  "en": "Hero health: to hero health",
  "ru": "К здоровью героя"
 },
 "items.workShield": {
  "en": "Work shield: steps the work takes no damage at the start of a wave",
  "ru": "Сколько шагов в начале волны работа не получает урона"
 },
 "items.workArmor": {
  "en": "Work armour: to the work’s armour",
  "ru": "К броне работы"
 },
 "items.stillGuard": {
  "en": "Still guard: to the armour of a standing card",
  "ru": "К броне стоящей карты"
 },
 "items.shieldLonger": {
  "en": "Longer shield: steps longer shield",
  "ru": "На сколько шагов дольше держится щит"
 },
 "items.healMore": {
  "en": "Stronger heal: percent stronger heal",
  "ru": "На сколько процентов сильнее лечение"
 },
 "items.areaWider": {
  "en": "Wider area strike: wider area strike and throw",
  "ru": "На сколько шире удар по площади и бросок"
 },
 "items.slowLonger": {
  "en": "Longer slow: steps longer slow",
  "ru": "На сколько шагов дольше замедление"
 },
 "items.quickerPercent": {
  "en": "Quick abilities: percent faster cooldown per item",
  "ru": "На сколько процентов быстрее перезарядка за предмет"
 },
 "items.extraLand": {
  "en": "Extra land: lands added by “Extra land”",
  "ru": "Сколько земель добавляет «Лишняя земля»"
 },
 "items.mothNet": {
  "en": "Against moths: percent more damage to moths",
  "ru": "Прибавка урона по моли, %"
 },
 "items.mouseBane": {
  "en": "Against mice: percent more damage to mice",
  "ru": "Прибавка урона по мышам, %"
 },
 "items.sponge": {
  "en": "Against damp: percent more damage to damp",
  "ru": "Прибавка урона по сырости, %"
 },
 "items.curtain": {
  "en": "Curtain: times slower sunbeam (divisor grows by this)",
  "ru": "Во сколько раз медленнее луч солнца (делитель растёт на это число)"
 },
 "items.catBell": {
  "en": "Cat bell: percent slower cat",
  "ru": "На сколько процентов медленнее кот"
 },
 "items.thorns": {
  "en": "Thorns: damage to a pest that hit a card",
  "ru": "Урон вредителю, ударившему карту"
 },
 "items.dustMagnet": {
  "en": "More dust: dust per pest killed",
  "ru": "Пыль за каждого побитого вредителя"
 },
 "items.pierce": {
  "en": "Piercing shot: pests a shot passes through",
  "ru": "Сколько вредителей пробивает выстрел"
 },
 "heroes.healthPerPoint": {
  "en": "Battle health per card health point",
  "ru": "Здоровья в бою за единицу здоровья карты"
 },
 "heroes.hitBase": {
  "en": "Basic hit damage: base",
  "ru": "Урон обычного удара: основа"
 },
 "heroes.hitPerPower": {
  "en": "Basic hit damage per card power point",
  "ru": "Урон обычного удара за единицу силы карты"
 },
 "heroes.meleeRadius": {
  "en": "Melee card hit radius",
  "ru": "Радиус удара ближней карты"
 },
 "heroes.rangedRadiusBase": {
  "en": "Ranged card hit radius: base",
  "ru": "Радиус удара дальней карты: основа"
 },
 "heroes.rangedRadiusPerReach": {
  "en": "Ranged card hit radius per reach point",
  "ru": "Радиус удара дальней карты за единицу дальности"
 },
 "heroes.meleePeriod": {
  "en": "Steps between melee card hits",
  "ru": "Шагов между ударами ближней карты"
 },
 "heroes.rangedPeriod": {
  "en": "Steps between ranged card hits",
  "ru": "Шагов между ударами дальней карты"
 },
 "heroes.speedBase": {
  "en": "Card speed: base",
  "ru": "Скорость карты: основа"
 },
 "heroes.speedPerStep": {
  "en": "Speed added per card step point",
  "ru": "Прибавка скорости за единицу шага карты"
 },
 "heroes.speedMax": {
  "en": "Card speed never exceeds",
  "ru": "Выше этого скорость карты не бывает"
 },
 "heroes.armorFactor": {
  "en": "Battle armour per card armour point",
  "ru": "Брони в бою за единицу брони карты"
 },
 "heroes.spellDefenceFactor": {
  "en": "Battle spell defence per card point",
  "ru": "Защиты от чар в бою за единицу карты"
 },
 "heroes.levelGrowth": {
  "en": "Health and damage growth per defence level above 1, %",
  "ru": "Прирост здоровья и удара за уровень обороны выше первого, %"
 },
 "heroes.stillSteps": {
  "en": "Steps a card stands to get still-guard armour",
  "ru": "Сколько шагов карта стоит, чтобы получить броню стойки"
 },
 "heroes.stillArmor": {
  "en": "Still-guard armour",
  "ru": "Броня стойки"
 },
 "heroes.revivePercent": {
  "en": "Health a fallen card returns with next wave, %",
  "ru": "С какой долей здоровья павшая карта встаёт к следующей волне, %"
 },
 "abilities.cooldownShot": {
  "en": "Cooldown: Shot",
  "ru": "Перезарядка: Выстрела"
 },
 "abilities.cooldownDash": {
  "en": "Cooldown: Dash",
  "ru": "Перезарядка: Рывка"
 },
 "abilities.cooldownArea": {
  "en": "Cooldown: Area strike",
  "ru": "Перезарядка: Удара по площади"
 },
 "abilities.cooldownThrow": {
  "en": "Cooldown: Throw",
  "ru": "Перезарядка: Броска"
 },
 "abilities.cooldownSlow": {
  "en": "Cooldown: Slow",
  "ru": "Перезарядка: Замедления"
 },
 "abilities.cooldownShield": {
  "en": "Cooldown: Shield",
  "ru": "Перезарядка: Щита"
 },
 "abilities.cooldownHeal": {
  "en": "Cooldown: Heal",
  "ru": "Перезарядка: Лечения"
 },
 "abilities.shotSpeed": {
  "en": "Shot speed",
  "ru": "Скорость выстрела"
 },
 "abilities.shotLife": {
  "en": "Steps a shot flies",
  "ru": "Сколько шагов летит выстрел"
 },
 "abilities.shotDamage": {
  "en": "Shot damage, % of a basic hit",
  "ru": "Урон выстрела, % от обычного удара"
 },
 "abilities.shotHitRadius": {
  "en": "Shot width: distance at which it hits",
  "ru": "Ширина выстрела: на каком расстоянии он попадает"
 },
 "abilities.throwRadius": {
  "en": "Throw blast radius",
  "ru": "Радиус взрыва броска"
 },
 "abilities.throwStep": {
  "en": "Throw speed per step",
  "ru": "Скорость броска, на шаге"
 },
 "abilities.throwMaxSteps": {
  "en": "A throw flies no longer than this many steps",
  "ru": "Дольше стольки шагов бросок не летит"
 },
 "abilities.throwDamage": {
  "en": "Throw damage, % of a basic hit",
  "ru": "Урон броска, % от обычного удара"
 },
 "abilities.areaRadius": {
  "en": "Area strike radius",
  "ru": "Радиус удара по площади"
 },
 "abilities.areaDamage": {
  "en": "Area strike damage, % of a basic hit",
  "ru": "Урон удара по площади, % от обычного удара"
 },
 "abilities.dashLength": {
  "en": "Dash length",
  "ru": "Длина рывка"
 },
 "abilities.dashRadius": {
  "en": "Dash strike radius",
  "ru": "Радиус удара в конце рывка"
 },
 "abilities.dashDamage": {
  "en": "Dash damage, % of a basic hit",
  "ru": "Урон рывка, % от обычного удара"
 },
 "abilities.shieldRadius": {
  "en": "Shield radius",
  "ru": "Радиус щита"
 },
 "abilities.shieldDivisor": {
  "en": "Shield equals 1/N of the card health",
  "ru": "Щит равен 1/N здоровья карты"
 },
 "abilities.shieldSteps": {
  "en": "Steps a shield holds",
  "ru": "Сколько шагов держится щит"
 },
 "abilities.healRadius": {
  "en": "Heal radius",
  "ru": "Радиус лечения"
 },
 "abilities.healDivisor": {
  "en": "Heal restores 1/N of the card health",
  "ru": "Лечение возвращает 1/N здоровья карты"
 },
 "abilities.slowRadius": {
  "en": "Slow radius",
  "ru": "Радиус замедления"
 },
 "abilities.slowSteps": {
  "en": "Steps a slow lasts",
  "ru": "Сколько шагов длится замедление"
 },
 "lands.lampHp": {
  "en": "Lamp durability",
  "ru": "Прочность лампы"
 },
 "lands.lampPull": {
  "en": "Distance from which a lamp draws moths",
  "ru": "С какого расстояния лампа тянет моль"
 },
 "lands.trapUses": {
  "en": "Times a mousetrap fires",
  "ru": "Сколько раз срабатывает мышеловка"
 },
 "lands.trapHit": {
  "en": "Mousetrap damage",
  "ru": "Урон мышеловки"
 },
 "lands.trapReset": {
  "en": "Steps until a mousetrap is ready again",
  "ru": "Через сколько шагов мышеловка снова готова"
 },
 "lands.landsMax": {
  "en": "Most lands in the room",
  "ru": "Больше стольких земель в комнате не бывает"
 },
 "lands.saltReach": {
  "en": "How far dry salt stops damp dropping patches",
  "ru": "Как далеко сухая соль не даёт сырости ронять пятна"
 },
 "lands.tapePercent": {
  "en": "Pest speed on sticky tape, %",
  "ru": "Скорость вредителя на липкой ленте, %"
 },
 "lands.rugArmor": {
  "en": "Card armour on the rug",
  "ru": "Броня карты на коврике"
 },
 "lands.rugHeal": {
  "en": "Rug healing",
  "ru": "Лечение карты на коврике"
 },
 "lands.rugHealEvery": {
  "en": "How often the rug heals",
  "ru": "Как часто коврик лечит"
 },
 "lands.picksStart": {
  "en": "Lands you may place before the first wave",
  "ru": "Сколько земель можно поставить до первой волны"
 },
 "lands.picksMax": {
  "en": "Most lands kept in store",
  "ru": "Больше стольких земель в запасе не копится"
 },
 "lands.picksPerWave": {
  "en": "Lands added to the store after a wave",
  "ru": "Земель в запас после волны"
 },
 "lands.picksBossBonus": {
  "en": "Extra lands after a wave with a boss or a cat",
  "ru": "Ещё земель после волны с боссом или котом"
 },
 "rewards.offerSize": {
  "en": "Rewards to choose from",
  "ru": "Сколько наград на выбор"
 },
 "rewards.repair": {
  "en": "Reward “Repair the work”: health",
  "ru": "Награда «Починка работы»: здоровья"
 },
 "rewards.damage": {
  "en": "Reward “Damage”: to all cards’ damage",
  "ru": "Награда «Урон»: к урону всех карт"
 },
 "rewards.armor": {
  "en": "Reward “Armour”: to all cards’ armour",
  "ru": "Награда «Броня»: к броне всех карт"
 },
 "rewards.health": {
  "en": "Reward “Health”: to all cards’ health",
  "ru": "Награда «Здоровье»: к здоровью всех карт"
 },
 "rewards.reach": {
  "en": "Reward “Reach”: to the hit radius",
  "ru": "Награда «Дальность»: к радиусу удара"
 },
 "rewards.speed": {
  "en": "Reward “Speed”: to speed",
  "ru": "Награда «Скорость»: к скорости"
 },
 "rewards.quickCut": {
  "en": "Reward “Quick abilities”: percent faster",
  "ru": "Награда «Быстрые способности»: на сколько процентов быстрее"
 },
 "rewards.quickMax": {
  "en": "Times “Quick abilities” can be taken",
  "ru": "Сколько раз можно взять «Быстрые способности»"
 },
 "rewards.minCut": {
  "en": "Cooldown is never shorter than this share, %",
  "ru": "Перезарядка не короче этой доли, %"
 },
 "rewards.treeHit": {
  "en": "Tree step “Damage”: to damage",
  "ru": "Ступень «Урон»: к урону"
 },
 "rewards.treeHealth": {
  "en": "Tree step “Health”: to health",
  "ru": "Ступень «Здоровье»: к здоровью"
 },
 "rewards.treeArmor": {
  "en": "Tree step “Armour”: to armour",
  "ru": "Ступень «Броня»: к броне"
 },
 "rewards.treeReach": {
  "en": "Tree step “Reach”: to the hit radius",
  "ru": "Ступень «Дальность»: к радиусу удара"
 },
 "rewards.treeSpeed": {
  "en": "Tree step “Speed”: to speed",
  "ru": "Ступень «Скорость»: к скорости"
 },
 "rewards.treeStillGuard": {
  "en": "Tree step “Still guard”: to standing armour",
  "ru": "Ступень «Стойка»: к броне стоя"
 },
 "rewards.treeFaster": {
  "en": "Tree step “Faster”: percent faster ability",
  "ru": "Ступень «Быстрее»: на сколько процентов быстрее способность"
 },
 "rewards.treeStronger": {
  "en": "Tree step “Stronger”: percent stronger ability",
  "ru": "Ступень «Сильнее»: на сколько процентов сильнее способность"
 },
 "rewards.boostMax": {
  "en": "Times the general boost can be taken per game",
  "ru": "Сколько раз за партию можно взять общее усиление"
 },
 "rewards.boostPercent": {
  "en": "Health and damage added by a general boost, %",
  "ru": "Прибавка здоровья и удара за общее усиление, %"
 },
 "rewards.stepLevel1": {
  "en": "Defence level that opens tree step 1",
  "ru": "С какого уровня обороны открыта 1-я ступень"
 },
 "rewards.stepLevel2": {
  "en": "Defence level that opens tree step 2",
  "ru": "С какого уровня обороны открыта 2-я ступень"
 },
 "rewards.stepLevel3": {
  "en": "Defence level that opens tree step 3",
  "ru": "С какого уровня обороны открыта 3-я ступень"
 },
 "rewards.stepLevel4": {
  "en": "Defence level that opens tree step 4",
  "ru": "С какого уровня обороны открыта 4-я ступень"
 }
};

/** Подгруппа числа внутри группы (заголовок в форме); пусто — без заголовка. */
export const BALANCE_SUB: Record<string, string> = {
 "pests.mouseHp": "mouse",
 "pests.mouseArmor": "mouse",
 "pests.mouseSpeed": "mouse",
 "pests.mouseHit": "mouse",
 "pests.mousePeriod": "mouse",
 "pests.mouseRange": "mouse",
 "pests.mouseRadius": "mouse",
 "pests.mouseKnockback": "mouse",
 "pests.mothHp": "moth",
 "pests.mothArmor": "moth",
 "pests.mothSpeed": "moth",
 "pests.mothHit": "moth",
 "pests.mothPeriod": "moth",
 "pests.mothRange": "moth",
 "pests.mothRadius": "moth",
 "pests.dampHp": "damp",
 "pests.dampArmor": "damp",
 "pests.dampSpeed": "damp",
 "pests.dampHit": "damp",
 "pests.dampPeriod": "damp",
 "pests.dampRange": "damp",
 "pests.dampRadius": "damp",
 "pests.sunbeamSpeed": "sunbeam",
 "pests.sunbeamHit": "sunbeam",
 "pests.sunbeamPeriod": "sunbeam",
 "pests.sunbeamRange": "sunbeam",
 "pests.catHp": "cat",
 "pests.catArmor": "cat",
 "pests.catSpeed": "cat",
 "pests.catHit": "cat",
 "pests.catPeriod": "cat",
 "pests.catRange": "cat",
 "pests.catRadius": "cat",
 "pests.catKnockback": "cat",
 "pests.sunBossHp": "sunBoss",
 "pests.sunBossArmor": "sunBoss",
 "pests.fireBeamSpeed": "fireBeam",
 "pests.fireBeamHit": "fireBeam",
 "pests.fireBeamPeriod": "fireBeam",
 "pests.fireBeamRange": "fireBeam",
 "pests.vsMothCloth": "vs",
 "pests.vsMouseWood": "vs",
 "pests.vsCatCeramic": "vs",
 "pests.vsDampWoodMetal": "vs",
 "pests.vsDampCloth": "vs",
 "pests.vsBeamResin": "vs",
 "pests.vsBeamCloth": "vs",
 "pests.puddleRadius": "puddles",
 "pests.puddleSteps": "puddles",
 "pests.puddlesMax": "puddles",
 "pests.dripEvery": "puddles",
 "pests.puddleHurtEvery": "puddles",
 "pests.puddleHurt": "puddles",
 "pests.puddleWorkEvery": "puddles",
 "pests.puddleWorkReach": "puddles",
 "pests.puddleWorkHurt": "puddles",
 "pests.saltHurt": "puddles",
 "pests.saltHurtEvery": "puddles",
 "pests.sunbeamLife": "sunbeamLine",
 "pests.sunbeamOut": "sunbeamLine",
 "pests.sunbeamBlock": "sunbeamLine",
 "pests.entrySpread": "other",
 "pests.slowedPercent": "other",
 "pests.minSpeedPercent": "other",
 "boss.intro": "beams",
 "boss.period1": "beams",
 "boss.period2": "beams",
 "boss.period3": "beams",
 "boss.queue": "beams",
 "boss.lastPhaseBeams": "beams",
 "boss.firstWaveSpeed": "beams",
 "boss.beamSpeed": "beams",
 "boss.beamLife": "beams",
 "boss.reflectEvery": "beams",
 "boss.reflectHit": "beams",
 "boss.summonEvery": "summon",
 "boss.summonCap": "summon",
 "boss.summonMice": "summon",
 "boss.summonMoths": "summon",
 "boss.burnEvery": "fire",
 "boss.burnHit": "fire",
 "boss.fireMax": "fire",
 "boss.quenchSteps": "fire",
 "boss.quenchReach": "fire",
 "boss.quenchAim": "fire",
 "boss.saltReach": "fire",
 "boss.paceSolo": "pace",
 "boss.pacePair": "pace",
 "boss.paceTrio": "pace",
 "boss.hpShareSolo": "pace",
 "boss.hpSharePair": "pace",
 "boss.hpShareTrio": "pace",
 "growth.wave": "",
 "growth.level": "",
 "hard.hpPercent": "",
 "hard.countPercent": "",
 "hard.speedPercent": "",
 "hard.beamSpeedPercent": "",
 "hard.beamRatePercent": "",
 "hard.firePercent": "",
 "hard.pricePercent": "",
 "economy.killDustMouse": "dust",
 "economy.killDustMoth": "dust",
 "economy.killDustDamp": "dust",
 "economy.killDustSunbeam": "dust",
 "economy.killDustCat": "dust",
 "economy.killDustSunBoss": "dust",
 "economy.killDustFireBeam": "dust",
 "economy.waveDustBase": "dust",
 "economy.waveDustStep": "dust",
 "economy.offerSize": "shop",
 "economy.stackMax": "shop",
 "economy.healPrice": "services",
 "economy.repairPrice": "services",
 "economy.repairStep": "services",
 "economy.repairAmount": "services",
 "economy.replacePrice": "services",
 "economy.priceArmorAll": "itemPrices",
 "economy.priceHealthAll": "itemPrices",
 "economy.priceDamageAll": "itemPrices",
 "economy.priceHelperReach": "itemPrices",
 "economy.priceHelperArmor": "itemPrices",
 "economy.priceHeroSpeed": "itemPrices",
 "economy.priceHeroHealth": "itemPrices",
 "economy.priceWorkShield": "itemPrices",
 "economy.priceWorkArmor": "itemPrices",
 "economy.priceStillGuard": "itemPrices",
 "economy.priceShieldLonger": "itemPrices",
 "economy.priceHealMore": "itemPrices",
 "economy.priceAreaWider": "itemPrices",
 "economy.priceSlowLonger": "itemPrices",
 "economy.priceQuicker": "itemPrices",
 "economy.priceExtraLand": "itemPrices",
 "economy.priceMothNet": "itemPrices",
 "economy.priceMouseBane": "itemPrices",
 "economy.priceSponge": "itemPrices",
 "economy.priceCurtain": "itemPrices",
 "economy.priceCatBell": "itemPrices",
 "economy.priceThorns": "itemPrices",
 "economy.priceDustMagnet": "itemPrices",
 "economy.pricePierce": "itemPrices",
 "items.armorAll": "",
 "items.healthAll": "",
 "items.damageAll": "",
 "items.helperReach": "",
 "items.helperArmor": "",
 "items.heroSpeed": "",
 "items.heroHealth": "",
 "items.workShield": "",
 "items.workArmor": "",
 "items.stillGuard": "",
 "items.shieldLonger": "",
 "items.healMore": "",
 "items.areaWider": "",
 "items.slowLonger": "",
 "items.quickerPercent": "",
 "items.extraLand": "",
 "items.mothNet": "",
 "items.mouseBane": "",
 "items.sponge": "",
 "items.curtain": "",
 "items.catBell": "",
 "items.thorns": "",
 "items.dustMagnet": "",
 "items.pierce": "",
 "heroes.healthPerPoint": "",
 "heroes.hitBase": "",
 "heroes.hitPerPower": "",
 "heroes.meleeRadius": "",
 "heroes.rangedRadiusBase": "",
 "heroes.rangedRadiusPerReach": "",
 "heroes.meleePeriod": "",
 "heroes.rangedPeriod": "",
 "heroes.speedBase": "",
 "heroes.speedPerStep": "",
 "heroes.speedMax": "",
 "heroes.armorFactor": "",
 "heroes.spellDefenceFactor": "",
 "heroes.levelGrowth": "",
 "heroes.stillSteps": "",
 "heroes.stillArmor": "",
 "heroes.revivePercent": "",
 "abilities.cooldownShot": "cooldowns",
 "abilities.cooldownDash": "cooldowns",
 "abilities.cooldownArea": "cooldowns",
 "abilities.cooldownThrow": "cooldowns",
 "abilities.cooldownSlow": "cooldowns",
 "abilities.cooldownShield": "cooldowns",
 "abilities.cooldownHeal": "cooldowns",
 "abilities.shotSpeed": "shot",
 "abilities.shotLife": "shot",
 "abilities.shotDamage": "shot",
 "abilities.shotHitRadius": "shot",
 "abilities.throwRadius": "throw",
 "abilities.throwStep": "throw",
 "abilities.throwMaxSteps": "throw",
 "abilities.throwDamage": "throw",
 "abilities.areaRadius": "area",
 "abilities.areaDamage": "area",
 "abilities.dashLength": "dash",
 "abilities.dashRadius": "dash",
 "abilities.dashDamage": "dash",
 "abilities.shieldRadius": "shield",
 "abilities.shieldDivisor": "shield",
 "abilities.shieldSteps": "shield",
 "abilities.healRadius": "heal",
 "abilities.healDivisor": "heal",
 "abilities.slowRadius": "slow",
 "abilities.slowSteps": "slow",
 "lands.lampHp": "lamp",
 "lands.lampPull": "lamp",
 "lands.trapUses": "trap",
 "lands.trapHit": "trap",
 "lands.trapReset": "trap",
 "lands.landsMax": "lands",
 "lands.saltReach": "salt",
 "lands.tapePercent": "tape",
 "lands.rugArmor": "rug",
 "lands.rugHeal": "rug",
 "lands.rugHealEvery": "rug",
 "lands.picksStart": "stock",
 "lands.picksMax": "stock",
 "lands.picksPerWave": "stock",
 "lands.picksBossBonus": "stock",
 "rewards.offerSize": "rewards",
 "rewards.repair": "rewards",
 "rewards.damage": "rewards",
 "rewards.armor": "rewards",
 "rewards.health": "rewards",
 "rewards.reach": "rewards",
 "rewards.speed": "rewards",
 "rewards.quickCut": "rewards",
 "rewards.quickMax": "rewards",
 "rewards.minCut": "rewards",
 "rewards.treeHit": "tree",
 "rewards.treeHealth": "tree",
 "rewards.treeArmor": "tree",
 "rewards.treeReach": "tree",
 "rewards.treeSpeed": "tree",
 "rewards.treeStillGuard": "tree",
 "rewards.treeFaster": "tree",
 "rewards.treeStronger": "tree",
 "rewards.boostMax": "tree",
 "rewards.boostPercent": "tree",
 "rewards.stepLevel1": "tree",
 "rewards.stepLevel2": "tree",
 "rewards.stepLevel3": "tree",
 "rewards.stepLevel4": "tree"
};

export const BALANCE_SUB_NAMES: Record<string, Record<string, BalanceText>> = {
 "pests": {
  "mouse": {
   "en": "Mouse",
   "ru": "Мышь"
  },
  "moth": {
   "en": "Moth",
   "ru": "Моль"
  },
  "damp": {
   "en": "Damp",
   "ru": "Сырость"
  },
  "sunbeam": {
   "en": "Sunbeam",
   "ru": "Луч солнца"
  },
  "cat": {
   "en": "Cat",
   "ru": "Кот"
  },
  "sunBoss": {
   "en": "Sun boss",
   "ru": "Солнечный босс"
  },
  "fireBeam": {
   "en": "Boss beam",
   "ru": "Луч босса"
  },
  "vs": {
   "en": "Damage by material",
   "ru": "Урон по материалам"
  },
  "puddles": {
   "en": "Wet patches",
   "ru": "Мокрые пятна"
  },
  "sunbeamLine": {
   "en": "Sunbeam line",
   "ru": "Линия луча солнца"
  },
  "other": {
   "en": "Other",
   "ru": "Прочее"
  }
 },
 "boss": {
  "beams": {
   "en": "Beams",
   "ru": "Лучи"
  },
  "fire": {
   "en": "Fire",
   "ru": "Огонь"
  },
  "summon": {
   "en": "Called pests",
   "ru": "Вызов вредителей"
  },
  "pace": {
   "en": "By squad size",
   "ru": "По размеру отряда"
  }
 },
 "economy": {
  "dust": {
   "en": "Dust",
   "ru": "Пыль"
  },
  "shop": {
   "en": "Shop",
   "ru": "Магазин"
  },
  "services": {
   "en": "Services",
   "ru": "Услуги"
  },
  "itemPrices": {
   "en": "Item prices",
   "ru": "Цены предметов"
  }
 },
 "abilities": {
  "cooldowns": {
   "en": "Cooldowns",
   "ru": "Перезарядки"
  },
  "shot": {
   "en": "Shot",
   "ru": "Выстрел"
  },
  "throw": {
   "en": "Throw",
   "ru": "Бросок"
  },
  "area": {
   "en": "Area strike",
   "ru": "Удар по площади"
  },
  "dash": {
   "en": "Dash",
   "ru": "Рывок"
  },
  "shield": {
   "en": "Shield",
   "ru": "Щит"
  },
  "heal": {
   "en": "Heal",
   "ru": "Лечение"
  },
  "slow": {
   "en": "Slow",
   "ru": "Замедление"
  }
 },
 "lands": {
  "lamp": {
   "en": "Lamp",
   "ru": "Лампа"
  },
  "trap": {
   "en": "Mousetrap",
   "ru": "Мышеловка"
  },
  "rug": {
   "en": "Rug",
   "ru": "Коврик"
  },
  "salt": {
   "en": "Dry salt",
   "ru": "Сухая соль"
  },
  "tape": {
   "en": "Sticky tape",
   "ru": "Липкая лента"
  },
  "lands": {
   "en": "Limits",
   "ru": "Пределы"
  },
  "stock": {
   "en": "Lands in store",
   "ru": "Запас земель"
  }
 },
 "rewards": {
  "rewards": {
   "en": "Rewards",
   "ru": "Награды"
  },
  "tree": {
   "en": "Tree and boost",
   "ru": "Дерево и усиление"
  }
 }
};

/** Группы по порядку: ключ, название. «Тяжёлый» стоит особо. */
export const BALANCE_GROUPS: { key: string; name: BalanceText }[] = [
 {
  "key": "pests",
  "name": {
   "en": "Pests",
   "ru": "Вредители"
  }
 },
 {
  "key": "boss",
  "name": {
   "en": "Boss and beams",
   "ru": "Босс и лучи"
  }
 },
 {
  "key": "growth",
  "name": {
   "en": "Difficulty growth",
   "ru": "Рост сложности"
  }
 },
 {
  "key": "economy",
  "name": {
   "en": "Economy",
   "ru": "Экономика"
  }
 },
 {
  "key": "items",
  "name": {
   "en": "Shop items",
   "ru": "Предметы магазина"
  }
 },
 {
  "key": "heroes",
  "name": {
   "en": "Cards",
   "ru": "Карты отряда"
  }
 },
 {
  "key": "abilities",
  "name": {
   "en": "Abilities",
   "ru": "Способности"
  }
 },
 {
  "key": "lands",
  "name": {
   "en": "Lands",
   "ru": "Земли"
  }
 },
 {
  "key": "rewards",
  "name": {
   "en": "Rewards and tree",
   "ru": "Награды и дерево"
  }
 },
 {
  "key": "hard",
  "name": {
   "en": "Hard",
   "ru": "Тяжёлый"
  }
 }
];

/** Порядок чисел внутри групп — как в движке. */
export const BALANCE_ORDER: string[] = ["pests.mouseHp", "pests.mouseArmor", "pests.mouseSpeed", "pests.mouseHit", "pests.mousePeriod", "pests.mouseRange", "pests.mouseRadius", "pests.mouseKnockback", "pests.mothHp", "pests.mothArmor", "pests.mothSpeed", "pests.mothHit", "pests.mothPeriod", "pests.mothRange", "pests.mothRadius", "pests.dampHp", "pests.dampArmor", "pests.dampSpeed", "pests.dampHit", "pests.dampPeriod", "pests.dampRange", "pests.dampRadius", "pests.sunbeamSpeed", "pests.sunbeamHit", "pests.sunbeamPeriod", "pests.sunbeamRange", "pests.catHp", "pests.catArmor", "pests.catSpeed", "pests.catHit", "pests.catPeriod", "pests.catRange", "pests.catRadius", "pests.catKnockback", "pests.sunBossHp", "pests.sunBossArmor", "pests.fireBeamSpeed", "pests.fireBeamHit", "pests.fireBeamPeriod", "pests.fireBeamRange", "pests.vsMothCloth", "pests.vsMouseWood", "pests.vsCatCeramic", "pests.vsDampWoodMetal", "pests.vsDampCloth", "pests.vsBeamResin", "pests.vsBeamCloth", "pests.puddleRadius", "pests.puddleSteps", "pests.puddlesMax", "pests.dripEvery", "pests.puddleHurtEvery", "pests.puddleHurt", "pests.puddleWorkEvery", "pests.puddleWorkReach", "pests.puddleWorkHurt", "pests.saltHurt", "pests.saltHurtEvery", "pests.sunbeamLife", "pests.sunbeamOut", "pests.sunbeamBlock", "pests.entrySpread", "pests.slowedPercent", "pests.minSpeedPercent", "boss.intro", "boss.period1", "boss.period2", "boss.period3", "boss.queue", "boss.lastPhaseBeams", "boss.firstWaveSpeed", "boss.beamSpeed", "boss.beamLife", "boss.reflectEvery", "boss.reflectHit", "boss.summonEvery", "boss.summonCap", "boss.summonMice", "boss.summonMoths", "boss.burnEvery", "boss.burnHit", "boss.fireMax", "boss.quenchSteps", "boss.quenchReach", "boss.quenchAim", "boss.saltReach", "boss.paceSolo", "boss.pacePair", "boss.paceTrio", "boss.hpShareSolo", "boss.hpSharePair", "boss.hpShareTrio", "growth.wave", "growth.level", "hard.hpPercent", "hard.countPercent", "hard.speedPercent", "hard.beamSpeedPercent", "hard.beamRatePercent", "hard.firePercent", "hard.pricePercent", "economy.killDustMouse", "economy.killDustMoth", "economy.killDustDamp", "economy.killDustSunbeam", "economy.killDustCat", "economy.killDustSunBoss", "economy.killDustFireBeam", "economy.waveDustBase", "economy.waveDustStep", "economy.offerSize", "economy.stackMax", "economy.healPrice", "economy.repairPrice", "economy.repairStep", "economy.repairAmount", "economy.replacePrice", "economy.priceArmorAll", "economy.priceHealthAll", "economy.priceDamageAll", "economy.priceHelperReach", "economy.priceHelperArmor", "economy.priceHeroSpeed", "economy.priceHeroHealth", "economy.priceWorkShield", "economy.priceWorkArmor", "economy.priceStillGuard", "economy.priceShieldLonger", "economy.priceHealMore", "economy.priceAreaWider", "economy.priceSlowLonger", "economy.priceQuicker", "economy.priceExtraLand", "economy.priceMothNet", "economy.priceMouseBane", "economy.priceSponge", "economy.priceCurtain", "economy.priceCatBell", "economy.priceThorns", "economy.priceDustMagnet", "economy.pricePierce", "items.armorAll", "items.healthAll", "items.damageAll", "items.helperReach", "items.helperArmor", "items.heroSpeed", "items.heroHealth", "items.workShield", "items.workArmor", "items.stillGuard", "items.shieldLonger", "items.healMore", "items.areaWider", "items.slowLonger", "items.quickerPercent", "items.extraLand", "items.mothNet", "items.mouseBane", "items.sponge", "items.curtain", "items.catBell", "items.thorns", "items.dustMagnet", "items.pierce", "heroes.healthPerPoint", "heroes.hitBase", "heroes.hitPerPower", "heroes.meleeRadius", "heroes.rangedRadiusBase", "heroes.rangedRadiusPerReach", "heroes.meleePeriod", "heroes.rangedPeriod", "heroes.speedBase", "heroes.speedPerStep", "heroes.speedMax", "heroes.armorFactor", "heroes.spellDefenceFactor", "heroes.levelGrowth", "heroes.stillSteps", "heroes.stillArmor", "heroes.revivePercent", "abilities.cooldownShot", "abilities.cooldownDash", "abilities.cooldownArea", "abilities.cooldownThrow", "abilities.cooldownSlow", "abilities.cooldownShield", "abilities.cooldownHeal", "abilities.shotSpeed", "abilities.shotLife", "abilities.shotDamage", "abilities.shotHitRadius", "abilities.throwRadius", "abilities.throwStep", "abilities.throwMaxSteps", "abilities.throwDamage", "abilities.areaRadius", "abilities.areaDamage", "abilities.dashLength", "abilities.dashRadius", "abilities.dashDamage", "abilities.shieldRadius", "abilities.shieldDivisor", "abilities.shieldSteps", "abilities.healRadius", "abilities.healDivisor", "abilities.slowRadius", "abilities.slowSteps", "lands.lampHp", "lands.lampPull", "lands.trapUses", "lands.trapHit", "lands.trapReset", "lands.landsMax", "lands.saltReach", "lands.tapePercent", "lands.rugArmor", "lands.rugHeal", "lands.rugHealEvery", "lands.picksStart", "lands.picksMax", "lands.picksPerWave", "lands.picksBossBonus", "rewards.offerSize", "rewards.repair", "rewards.damage", "rewards.armor", "rewards.health", "rewards.reach", "rewards.speed", "rewards.quickCut", "rewards.quickMax", "rewards.minCut", "rewards.treeHit", "rewards.treeHealth", "rewards.treeArmor", "rewards.treeReach", "rewards.treeSpeed", "rewards.treeStillGuard", "rewards.treeFaster", "rewards.treeStronger", "rewards.boostMax", "rewards.boostPercent", "rewards.stepLevel1", "rewards.stepLevel2", "rewards.stepLevel3", "rewards.stepLevel4"];

// Дерево версии 2 (план роста, этап 2): подписи чисел группы «effects».
Object.assign(BALANCE_LABELS, {
 "effects.stepLevel1": { en: "Tree 2: level that opens step 1", ru: "Дерево 2: с какого уровня обороны открыта 1-я ступень" },
 "effects.stepLevel2": { en: "Tree 2: level that opens step 2", ru: "Дерево 2: с какого уровня обороны открыта 2-я ступень" },
 "effects.stepLevel3": { en: "Tree 2: level that opens step 3 (effect)", ru: "Дерево 2: с какого уровня обороны открыта 3-я ступень (эффект)" },
 "effects.stepLevel4": { en: "Tree 2: level that opens step 4 (finish)", ru: "Дерево 2: с какого уровня обороны открыта 4-я ступень (финал)" },
 "effects.retakePrice": { en: "Take a point back: first price", ru: "«Вернуть очко»: первая цена" },
 "effects.retakeStep": { en: "Take a point back: price growth per use", ru: "«Вернуть очко»: на сколько каждый следующий раз дороже" },
 "effects.shotPierce": { en: "Shot effect: extra pests pierced", ru: "Эффект «Выстрел»: сколько вредителей пробивает ещё" },
 "effects.shotRicochet": { en: "Long-pierce finish: extra pests pierced", ru: "Финал «Выстрел-рикошет»: сколько вредителей пробивает ещё" },
 "effects.knockBack": { en: "Knockback effect: distance", ru: "Эффект «Удар по площади»: на сколько отбрасывает вредителей" },
 "effects.throwSlowSteps": { en: "Slowing throw effect: slow duration, steps", ru: "Эффект «Бросок»: сколько шагов замедление после падения" },
 "effects.stunSteps": { en: "Slowing strike finish: slow duration, steps", ru: "Финал «Удар по площади»: сколько шагов замедление" },
 "effects.reflectPercent": { en: "Reflecting shield: damage returned, %", ru: "Эффект «Щит»: сколько процентов поглощённого урона возвращает" },
 "effects.healLowPercent": { en: "Healing the weak: extra healing, %", ru: "Эффект «Лечение»: насколько сильнее лечит карты с низким здоровьем" },
 "effects.brittlePercent": { en: "Weakening slow: extra damage, %", ru: "Эффект «Замедление»: насколько больше урон по замедленным" },
 "effects.heavyPercent": { en: "Heavy finish: extra damage, %", ru: "Финал «Тяжёлый»: насколько сильнее выстрел или бросок" },
 "effects.heavyCut": { en: "Heavy finish: longer cooldown, %", ru: "Финал «Тяжёлый»: насколько дольше перезарядка" },
 "effects.widePercent": { en: "Wider finish: extra area, %", ru: "Финал «Шире»: насколько шире удар, бросок, лечение или замедление" },
 "effects.shieldLongPercent": { en: "Longer shield finish: extra duration, %", ru: "Финал «Щит дольше»: насколько дольше держится" },
 "effects.shieldStrongPercent": { en: "Stronger shield finish: extra absorption, %", ru: "Финал «Щит крепче»: насколько больше поглощает" },
 "effects.workHealPercent": { en: "Healing the work finish: share of healing, %", ru: "Финал «Лечение работы»: сколько процентов лечения получает работа" },
 "effects.slowLongPercent": { en: "Longer slowing finish: extra duration, %", ru: "Финал «Замедление дольше»: насколько дольше держится" },
 "effects.dashLongPercent": { en: "Longer dash finish: extra length, %", ru: "Финал «Рывок длиннее»: насколько длиннее" },
 "effects.dashQuickCut": { en: "Quicker dash finish: shorter cooldown, %", ru: "Финал «Рывок чаще»: насколько быстрее готов" },
 "effects.racePeopleHealth": { en: "People trait: health", ru: "Свойство расы Люди: к здоровью" },
 "effects.raceGnomesArmor": { en: "Gnomes trait: armor", ru: "Свойство расы Гномы: к броне" },
 "effects.raceWitchesPower": { en: "Witches trait: ability power, %", ru: "Свойство расы Ведьмы: насколько сильнее способности" },
 "effects.raceMagesCut": { en: "Mages trait: faster abilities, %", ru: "Свойство расы Маги: насколько быстрее способности" },
 "effects.raceUndeadGuard": { en: "Undead trait: armor while standing", ru: "Свойство расы Нежить: к броне стоя" },
 "effects.raceWaterSpeed": { en: "Water Folk trait: speed", ru: "Свойство расы Водяные: к скорости" },
});
Object.assign(BALANCE_SUB, {
 "effects.stepLevel1": "tree2",
 "effects.stepLevel2": "tree2",
 "effects.stepLevel3": "tree2",
 "effects.stepLevel4": "tree2",
 "effects.retakePrice": "tree2",
 "effects.retakeStep": "tree2",
 "effects.shotPierce": "tree2",
 "effects.shotRicochet": "tree2",
 "effects.knockBack": "tree2",
 "effects.throwSlowSteps": "tree2",
 "effects.stunSteps": "tree2",
 "effects.reflectPercent": "tree2",
 "effects.healLowPercent": "tree2",
 "effects.brittlePercent": "tree2",
 "effects.heavyPercent": "tree2",
 "effects.heavyCut": "tree2",
 "effects.widePercent": "tree2",
 "effects.shieldLongPercent": "tree2",
 "effects.shieldStrongPercent": "tree2",
 "effects.workHealPercent": "tree2",
 "effects.slowLongPercent": "tree2",
 "effects.dashLongPercent": "tree2",
 "effects.dashQuickCut": "tree2",
 "effects.racePeopleHealth": "tree2",
 "effects.raceGnomesArmor": "tree2",
 "effects.raceWitchesPower": "tree2",
 "effects.raceMagesCut": "tree2",
 "effects.raceUndeadGuard": "tree2",
 "effects.raceWaterSpeed": "tree2",
});
BALANCE_SUB_NAMES.effects = { tree2: { en: "Tree version 2", ru: "Дерево версии 2" } };
BALANCE_GROUPS.splice(BALANCE_GROUPS.findIndex((g) => g.key === "hard"), 0, { key: "effects", name: { en: "Tree version 2", ru: "Дерево версии 2" } });
BALANCE_ORDER.push("effects.stepLevel1", "effects.stepLevel2", "effects.stepLevel3", "effects.stepLevel4", "effects.retakePrice", "effects.retakeStep", "effects.shotPierce", "effects.shotRicochet", "effects.knockBack", "effects.throwSlowSteps", "effects.stunSteps", "effects.reflectPercent", "effects.healLowPercent", "effects.brittlePercent", "effects.heavyPercent", "effects.heavyCut", "effects.widePercent", "effects.shieldLongPercent", "effects.shieldStrongPercent", "effects.workHealPercent", "effects.slowLongPercent", "effects.dashLongPercent", "effects.dashQuickCut", "effects.racePeopleHealth", "effects.raceGnomesArmor", "effects.raceWitchesPower", "effects.raceMagesCut", "effects.raceUndeadGuard", "effects.raceWaterSpeed");

// Выбор (план роста, этап 3): подписи чисел «Других вариантов», «Убрать вариант», продажи.
Object.assign(BALANCE_LABELS, {
 "effects.morePrice": { en: "Other options: first price in a pause", ru: "«Другие варианты»: первая цена в паузе между волнами" },
 "effects.moreStep": { en: "Other options: price growth per press in a pause", ru: "«Другие варианты»: на сколько каждое следующее нажатие в паузе дороже" },
 "effects.removeMax": { en: "Remove an option: how many per game", ru: "«Убрать вариант»: сколько вариантов можно убрать за партию" },
 "effects.sellPercent": { en: "Selling an item: share of the price returned, %", ru: "Продажа предмета: сколько процентов цены возвращается" },
});
Object.assign(BALANCE_SUB, {
 "effects.morePrice": "tree2",
 "effects.moreStep": "tree2",
 "effects.removeMax": "tree2",
 "effects.sellPercent": "tree2",
});
BALANCE_ORDER.push("effects.morePrice", "effects.moreStep", "effects.removeMax", "effects.sellPercent");

// Связи (план роста, этап 5): подписи чисел бонусов за состав и ступени против врагов работы.
Object.assign(BALANCE_LABELS, {
 "effects.teamRaceHealth": { en: "Squad “One race”: extra health, %", ru: "Состав «Одна раса»: насколько больше здоровья у карт этой расы" },
 "effects.teamMixedHit": { en: "Squad “Near and far”: extra hit for all, %", ru: "Состав «Ближняя и дальняя»: насколько сильнее удар у всех" },
 "effects.teamRacesCut": { en: "Squad “Three races”: faster abilities, %", ru: "Состав «Три расы»: насколько быстрее способности у всех" },
 "effects.teamCoverArmor": { en: "Squad “Shield and healing”: armor for all", ru: "Состав «Щит и лечение»: к броне всех карт" },
 "effects.teamTwinsPower": { en: "Squad “Twin helpers”: stronger third ability, %", ru: "Состав «Двое одинаковых помощников»: насколько сильнее их третья способность" },
 "effects.vsDangerPercent": { en: "Step “Against its enemies”: extra damage per step, %", ru: "Ступень «Против врагов работы»: насколько сильнее урон по опасным материалу вредителям (за каждую ступень)" },
});
Object.assign(BALANCE_SUB, {
 "effects.teamRaceHealth": "tree2",
 "effects.teamMixedHit": "tree2",
 "effects.teamRacesCut": "tree2",
 "effects.teamCoverArmor": "tree2",
 "effects.teamTwinsPower": "tree2",
 "effects.vsDangerPercent": "tree2",
});
BALANCE_ORDER.push("effects.teamRaceHealth", "effects.teamMixedHit", "effects.teamRacesCut", "effects.teamCoverArmor", "effects.teamTwinsPower", "effects.vsDangerPercent");

// Бесконечные волны и условия партии (план роста, этап 6).
Object.assign(BALANCE_LABELS, {
 "effects.endlessWaves": { en: "Endless waves: total number of waves", ru: "Бесконечные волны: сколько волн всего" },
 "effects.endlessCountStep": { en: "Endless waves: extra pests per wave after the 10th, %", ru: "Бесконечные волны: на сколько процентов больше вредителей с каждой волной после 10-й" },
 "effects.endlessHpStep": { en: "Endless waves: extra pest health per wave after the 10th, %", ru: "Бесконечные волны: на сколько процентов крепче вредители с каждой волной после 10-й" },
 "effects.endlessHitStep": { en: "Endless waves: extra pest damage per wave after the 10th, %", ru: "Бесконечные волны: на сколько процентов больнее бьют вредители с каждой волной после 10-й" },
 "effects.condMicePercent": { en: "Condition “More mice”: mice in waves, %", ru: "Условие «Больше мышей»: сколько процентов мышей в волнах" },
 "effects.condMiceDustPercent": { en: "Condition “More mice”: dust per pest, %", ru: "Условие «Больше мышей»: сколько процентов пыли за побитого вредителя" },
 "effects.condBeamRatePercent": { en: "Condition “Faster beams”: beam rate, %", ru: "Условие «Лучи чаще»: во сколько процентов чаще лучи босса" },
 "effects.condWorkHealthPercent": { en: "Condition “Faster beams”: work health, %", ru: "Условие «Лучи чаще»: сколько процентов здоровья работы" },
 "effects.condSwarmPercent": { en: "Condition “Swarm”: pests in waves, %", ru: "Условие «Орда»: сколько процентов вредителей в волнах" },
 "effects.condSwarmDustPercent": { en: "Condition “Swarm”: dust per wave, %", ru: "Условие «Орда»: сколько процентов пыли за волну" },
 "effects.condFrailCardPercent": { en: "Condition “Frail cards”: card health, %", ru: "Условие «Хрупкие карты»: сколько процентов здоровья у карт" },
 "effects.condFrailWorkPercent": { en: "Condition “Frail cards”: work health, %", ru: "Условие «Хрупкие карты»: сколько процентов здоровья работы" },
 "effects.condExtraPoints": { en: "Condition “No lands”: extra tree points per wave", ru: "Условие «Без земель»: сколько очков дерева ещё после волны" },
});
Object.assign(BALANCE_SUB, {
 "effects.endlessWaves": "tree2",
 "effects.endlessCountStep": "tree2",
 "effects.endlessHpStep": "tree2",
 "effects.endlessHitStep": "tree2",
 "effects.condMicePercent": "tree2",
 "effects.condMiceDustPercent": "tree2",
 "effects.condBeamRatePercent": "tree2",
 "effects.condWorkHealthPercent": "tree2",
 "effects.condSwarmPercent": "tree2",
 "effects.condSwarmDustPercent": "tree2",
 "effects.condFrailCardPercent": "tree2",
 "effects.condFrailWorkPercent": "tree2",
 "effects.condExtraPoints": "tree2",
});
BALANCE_ORDER.push("effects.endlessWaves", "effects.endlessCountStep", "effects.endlessHpStep", "effects.endlessHitStep", "effects.condMicePercent", "effects.condMiceDustPercent", "effects.condBeamRatePercent", "effects.condWorkHealthPercent", "effects.condSwarmPercent", "effects.condSwarmDustPercent", "effects.condFrailCardPercent", "effects.condFrailWorkPercent", "effects.condExtraPoints");

// Улучшения версии 3 (план `TASKS-DEFENCE-TREE-V3.md`): подписи чисел группы «upgrades».
Object.assign(BALANCE_LABELS, {
 "upgrades.menuSize": { en: "Upgrades: options after a wave", ru: "Сколько улучшений на выбор после волны" },
 "upgrades.rankMax": { en: "Upgrades: highest rank of an ordinary upgrade", ru: "Сколько раз можно взять обычное улучшение" },
 "upgrades.comboNeed": { en: "Upgrades: steps each combo theme needs", ru: "Сколько ступеней должно быть у каждой из двух тем сочетания" },
 "upgrades.pickAny": { en: "Upgrades: a point takes any open upgrade (1 yes, 0 one of three offered)", ru: "Очко карты тратится на любое открытое улучшение: 1 — да, 0 — одно из трёх на выбор" },
 "upgrades.chainOrder": { en: "Upgrades: open a theme's upgrades in order (1 yes, 0 any order)", ru: "Улучшения темы открываются по порядку: 1 — да, 0 — в любом порядке" },
 "upgrades.freeEvery": { en: "Upgrades: free point after every N-th wave", ru: "Свободное очко отряду после каждой такой волны" },
 "upgrades.genHit": { en: "Upgrade “Harder blows”: damage per rank", ru: "Улучшение «Урон»: к урону за ранг" },
 "upgrades.genHealth": { en: "Upgrade “Work health”: work health per rank, % of starting health", ru: "Улучшение «Здоровье»: к здоровью за ранг" },
 "upgrades.genArmor": { en: "Upgrade “Work armor”: work armor per rank", ru: "Улучшение «Броня»: к броне за ранг" },
 "upgrades.genReach": { en: "Upgrade “Longer reach”: reach per rank", ru: "Улучшение «Дальность»: к радиусу удара за ранг" },
 "upgrades.genSpeed": { en: "Upgrade “Faster”: speed per rank", ru: "Улучшение «Скорость»: к скорости за ранг" },
 "upgrades.genStand": { en: "Upgrade “Holding ground”: armor while standing per rank", ru: "Улучшение «Стойка»: к броне стоя за ранг" },
 "upgrades.shotPierce": { en: "Upgrade “Piercing shot”: extra pests pierced per rank", ru: "Улучшение «Пробивание»: сколько вредителей пробивает ещё за ранг" },
 "upgrades.shotRangePercent": { en: "Upgrade “Far shot”: extra range per rank, %", ru: "Улучшение «Дальний выстрел»: насколько дальше летит за ранг" },
 "upgrades.areaWidePercent": { en: "Upgrade “Wider strike”: extra width per rank, %", ru: "Улучшение «Удар шире»: насколько шире удар по площади за ранг" },
 "upgrades.areaKnock": { en: "Upgrade “Knockback”: distance per rank", ru: "Улучшение «Отбрасывание»: на сколько отбрасывает за ранг" },
 "upgrades.dashLongPercent": { en: "Upgrade “Longer dash”: extra length per rank, %", ru: "Улучшение «Рывок длиннее»: насколько длиннее за ранг" },
 "upgrades.dashTwicePercent": { en: "Upgrade “Two-way dash”: second-hit damage per rank, %", ru: "Улучшение «Рывок бьёт дважды»: какую долю урона получает второй удар за ранг" },
 "upgrades.slowWidePercent": { en: "Upgrade “Wider slowing”: extra width per rank, %", ru: "Улучшение «Замедление шире»: насколько шире круг за ранг" },
 "upgrades.slowLongPercent": { en: "Upgrade “Longer slowing”: extra duration per rank, %", ru: "Улучшение «Замедление дольше»: насколько дольше за ранг" },
 "upgrades.shieldStrongPercent": { en: "Upgrade “Stronger shield”: extra absorption per rank, %", ru: "Улучшение «Щит крепче»: насколько больше поглощает за ранг" },
 "upgrades.stickyWaveSteps": { en: "Combo “Sticky wave”: slow steps per rank", ru: "Сочетание «Липкая волна»: сколько шагов замедление после удара по площади (за ранг — столько же)" },
 "upgrades.stickyTrailSteps": { en: "Combo “Sticky trail”: slow steps per rank", ru: "Сочетание «Липкий след»: сколько шагов замедление у начала и конца рывка" },
 "upgrades.slowingShotSteps": { en: "Combo “Slowing shot”: slow steps per rank", ru: "Сочетание «Замедляющий выстрел»: сколько шагов замедление того, кого задел выстрел" },
});
Object.assign(BALANCE_SUB, {
 "upgrades.menuSize": "upgrades3",
 "upgrades.rankMax": "upgrades3",
 "upgrades.comboNeed": "upgrades3",
 "upgrades.pickAny": "upgrades3",
 "upgrades.chainOrder": "upgrades3",
 "upgrades.freeEvery": "upgrades3",
 "upgrades.genHit": "upgrades3",
 "upgrades.genHealth": "upgrades3",
 "upgrades.genArmor": "upgrades3",
 "upgrades.genReach": "upgrades3",
 "upgrades.genSpeed": "upgrades3",
 "upgrades.genStand": "upgrades3",
 "upgrades.shotPierce": "upgrades3",
 "upgrades.shotRangePercent": "upgrades3",
 "upgrades.areaWidePercent": "upgrades3",
 "upgrades.areaKnock": "upgrades3",
 "upgrades.dashLongPercent": "upgrades3",
 "upgrades.dashTwicePercent": "upgrades3",
 "upgrades.slowWidePercent": "upgrades3",
 "upgrades.slowLongPercent": "upgrades3",
 "upgrades.shieldStrongPercent": "upgrades3",
 "upgrades.stickyWaveSteps": "upgrades3",
 "upgrades.stickyTrailSteps": "upgrades3",
 "upgrades.slowingShotSteps": "upgrades3",
});
BALANCE_SUB_NAMES.upgrades = { upgrades3: { en: "Upgrades version 3", ru: "Улучшения версии 3" } };
BALANCE_GROUPS.splice(BALANCE_GROUPS.findIndex((g) => g.key === "hard"), 0, { key: "upgrades", name: { en: "Upgrades version 3", ru: "Улучшения версии 3" } });
BALANCE_ORDER.push("upgrades.menuSize", "upgrades.rankMax", "upgrades.comboNeed", "upgrades.chainOrder", "upgrades.pickAny", "upgrades.freeEvery", "upgrades.genHit", "upgrades.genHealth", "upgrades.genArmor", "upgrades.genReach", "upgrades.genSpeed", "upgrades.genStand", "upgrades.shotPierce", "upgrades.shotRangePercent", "upgrades.areaWidePercent", "upgrades.areaKnock", "upgrades.dashLongPercent", "upgrades.dashTwicePercent", "upgrades.slowWidePercent", "upgrades.slowLongPercent", "upgrades.shieldStrongPercent", "upgrades.stickyWaveSteps", "upgrades.stickyTrailSteps", "upgrades.slowingShotSteps");
