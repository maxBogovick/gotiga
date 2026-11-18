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
 "boss.lap": {
  "en": "Steps for the boss to drive a full lap around the room",
  "ru": "За сколько шагов босс проезжает полный круг по комнате"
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
 "hard.hitPercent": {
  "en": "Pest damage, %",
  "ru": "Урон вредителей, %"
 },
 "hard.dustPercent": {
  "en": "Dust for defeated pests and for a wave, %",
  "ru": "Пыль за побитых вредителей и за волну, %"
 },
 "hard.xpPercent": {
  "en": "Card experience per game, %",
  "ru": "Опыт карт за партию, %"
 },
 "hard.waves": {
  "en": "Number of waves in a game",
  "ru": "Сколько волн в партии"
 },
 "hard.waveLen": {
  "en": "First wave length, steps",
  "ru": "Длина первой волны, шагов"
 },
 "hard.waveLenStep": {
  "en": "How many steps longer each next wave is",
  "ru": "На сколько шагов каждая следующая волна длиннее"
 },
 "hard.waveLenMax": {
  "en": "Longest wave, steps",
  "ru": "Самая длинная волна, шагов"
 },
 "hard.groupGap": {
  "en": "Steps between groups in the first wave",
  "ru": "Шагов между выходами групп в первой волне"
 },
 "hard.groupGapMin": {
  "en": "Groups never come out more often than once per this many steps",
  "ru": "Реже, чем раз в столько шагов, группы не выходят"
 },
 "hard.groupGapCut": {
  "en": "How many steps faster groups come in each next wave",
  "ru": "На сколько шагов быстрее группы в каждой следующей волне"
 },
 "hard.groupSize": {
  "en": "Pests per group in the first wave",
  "ru": "Вредителей в группе в первой волне"
 },
 "hard.groupGrowth": {
  "en": "Group size growth per wave, %",
  "ru": "Прирост размера группы за каждую волну, %"
 },
 "hard.spawnRadius": {
  "en": "Pests never come out closer than this to the work",
  "ru": "Ближе этого к работе вредители не выходят"
 },
 "hard.spawnSpread": {
  "en": "Spread of one group around its spawn spot",
  "ru": "Разброс вредителей одной группы вокруг места выхода"
 },
 "hard.spawnWarn": {
  "en": "How many steps before a group comes out its spot is highlighted",
  "ru": "За сколько шагов до выхода группы место подсвечивается"
 },
 "hard.pestsMax": {
  "en": "Most pests on the field at once",
  "ru": "Больше стольких вредителей на поле одновременно не бывает"
 },
 "hard.bossEvery": {
  "en": "Every Nth wave has a boss",
  "ru": "Какая по счёту волна с боссом: каждая такая"
 },
 "hard.bossAt": {
  "en": "Steps into a wave when the boss comes out",
  "ru": "Через сколько шагов волны выходит босс"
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
 "abilities.shotVolley": {
  "en": "Volley: extra shots in a fan per press",
  "ru": "Залп: сколько добавочных выстрелов веером за одно нажатие"
 },
 "abilities.shotPierce": {
  "en": "Pierce: how many pests a shot goes through",
  "ru": "Пробивание: сколько вредителей выстрел пробивает насквозь"
 },
 "abilities.shotSlowSteps": {
  "en": "Slow: steps a hit slows the pest",
  "ru": "Замедление: на сколько шагов выстрел замедляет попавшего"
 },
 "abilities.shotBounces": {
  "en": "Ricochet: how many times a shot bounces off the room walls",
  "ru": "Рикошет: сколько раз выстрел отражается от стен комнаты"
 },
 "abilities.shotChainJumps": {
  "en": "Chain: how many nearest pests the damage jumps to",
  "ru": "Цепь: на скольких ближайших вредителей перескакивает урон"
 },
 "abilities.shotChainRadius": {
  "en": "Chain: how far the damage jumps",
  "ru": "Цепь: как далеко урон перескакивает"
 },
 "abilities.shotChainPercent": {
  "en": "Chain: damage kept after each jump, %",
  "ru": "Цепь: какая доля урона остаётся после каждого прыжка, %"
 },
 "abilities.shotSplit": {
  "en": "Fragments: how many pieces a shot splits into on a hit",
  "ru": "Осколки: на сколько частей раскалывается выстрел при попадании"
 },
 "abilities.shotSplitPercent": {
  "en": "Fragments: damage of one fragment, % of the shot",
  "ru": "Осколки: урон одного осколка, % от выстрела"
 },
 "abilities.shotBoomerang": {
  "en": "Boomerang: 1 — after a hit or the end of its path the shot returns to the card",
  "ru": "Бумеранг: 1 — выстрел после попадания или конца пути возвращается к карте"
 },
 "abilities.shotBlastRadius": {
  "en": "Blast at the hit point: radius (0 — no blast)",
  "ru": "Взрыв в точке попадания: радиус (0 — без взрыва)"
 },
 "abilities.shotBlastPercent": {
  "en": "Blast on a hit: damage, % of the shot",
  "ru": "Взрыв при попадании: урон, % от выстрела"
 },
 "abilities.shotAccel": {
  "en": "Acceleration: % speed change per step (negative slows down)",
  "ru": "Разгон: на сколько % за шаг меняется скорость (минус — тормозит)"
 },
 "abilities.shotKnock": {
  "en": "Push: how far a hit pest is thrown along the shot",
  "ru": "Толчок: на сколько отбрасывает попавшего вдоль выстрела"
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
 "boss.lap": "beams",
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
 "hard.hitPercent": "",
 "hard.dustPercent": "",
 "hard.xpPercent": "",
 "hard.waves": "",
 "hard.waveLen": "",
 "hard.waveLenStep": "",
 "hard.waveLenMax": "",
 "hard.groupGap": "",
 "hard.groupGapMin": "",
 "hard.groupGapCut": "",
 "hard.groupSize": "",
 "hard.groupGrowth": "",
 "hard.spawnRadius": "",
 "hard.spawnSpread": "",
 "hard.spawnWarn": "",
 "hard.pestsMax": "",
 "hard.bossEvery": "",
 "hard.bossAt": "",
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
   "en": "Rewards",
   "ru": "Награды"
  }
 },
 {
  "key": "hard",
  "name": {
   "en": "Hard",
   "ru": "Хард"
  }
 }
];

/** Порядок чисел внутри групп — как в движке. */
export const BALANCE_ORDER: string[] = ["pests.mouseHp", "pests.mouseArmor", "pests.mouseSpeed", "pests.mouseHit", "pests.mousePeriod", "pests.mouseRange", "pests.mouseRadius", "pests.mouseKnockback", "pests.mothHp", "pests.mothArmor", "pests.mothSpeed", "pests.mothHit", "pests.mothPeriod", "pests.mothRange", "pests.mothRadius", "pests.dampHp", "pests.dampArmor", "pests.dampSpeed", "pests.dampHit", "pests.dampPeriod", "pests.dampRange", "pests.dampRadius", "pests.sunbeamSpeed", "pests.sunbeamHit", "pests.sunbeamPeriod", "pests.sunbeamRange", "pests.catHp", "pests.catArmor", "pests.catSpeed", "pests.catHit", "pests.catPeriod", "pests.catRange", "pests.catRadius", "pests.catKnockback", "pests.sunBossHp", "pests.sunBossArmor", "pests.fireBeamSpeed", "pests.fireBeamHit", "pests.fireBeamPeriod", "pests.fireBeamRange", "pests.vsMothCloth", "pests.vsMouseWood", "pests.vsCatCeramic", "pests.vsDampWoodMetal", "pests.vsDampCloth", "pests.vsBeamResin", "pests.vsBeamCloth", "pests.puddleRadius", "pests.puddleSteps", "pests.puddlesMax", "pests.dripEvery", "pests.puddleHurtEvery", "pests.puddleHurt", "pests.puddleWorkEvery", "pests.puddleWorkReach", "pests.puddleWorkHurt", "pests.saltHurt", "pests.saltHurtEvery", "pests.sunbeamLife", "pests.sunbeamOut", "pests.sunbeamBlock", "pests.entrySpread", "pests.slowedPercent", "pests.minSpeedPercent", "boss.intro", "boss.period1", "boss.period2", "boss.period3", "boss.lap", "boss.lastPhaseBeams", "boss.firstWaveSpeed", "boss.beamSpeed", "boss.beamLife", "boss.reflectEvery", "boss.reflectHit", "boss.summonEvery", "boss.summonCap", "boss.summonMice", "boss.summonMoths", "boss.burnEvery", "boss.burnHit", "boss.fireMax", "boss.quenchSteps", "boss.quenchReach", "boss.quenchAim", "boss.saltReach", "boss.paceSolo", "boss.pacePair", "boss.paceTrio", "boss.hpShareSolo", "boss.hpSharePair", "boss.hpShareTrio", "growth.wave", "growth.level", "hard.hpPercent", "hard.countPercent", "hard.speedPercent", "hard.beamSpeedPercent", "hard.beamRatePercent", "hard.firePercent", "hard.pricePercent", "hard.hitPercent", "hard.dustPercent", "hard.xpPercent", "hard.waves", "hard.waveLen", "hard.waveLenStep", "hard.waveLenMax", "hard.groupGap", "hard.groupGapMin", "hard.groupGapCut", "hard.groupSize", "hard.groupGrowth", "hard.spawnRadius", "hard.spawnSpread", "hard.spawnWarn", "hard.pestsMax", "hard.bossEvery", "hard.bossAt", "economy.killDustMouse", "economy.killDustMoth", "economy.killDustDamp", "economy.killDustSunbeam", "economy.killDustCat", "economy.killDustSunBoss", "economy.killDustFireBeam", "economy.waveDustBase", "economy.waveDustStep", "economy.offerSize", "economy.stackMax", "economy.healPrice", "economy.repairPrice", "economy.repairStep", "economy.repairAmount", "economy.replacePrice", "economy.priceArmorAll", "economy.priceHealthAll", "economy.priceDamageAll", "economy.priceHelperReach", "economy.priceHelperArmor", "economy.priceHeroSpeed", "economy.priceHeroHealth", "economy.priceWorkShield", "economy.priceWorkArmor", "economy.priceStillGuard", "economy.priceShieldLonger", "economy.priceHealMore", "economy.priceAreaWider", "economy.priceSlowLonger", "economy.priceQuicker", "economy.priceExtraLand", "economy.priceMothNet", "economy.priceMouseBane", "economy.priceSponge", "economy.priceCurtain", "economy.priceCatBell", "economy.priceThorns", "economy.priceDustMagnet", "economy.pricePierce", "items.armorAll", "items.healthAll", "items.damageAll", "items.helperReach", "items.helperArmor", "items.heroSpeed", "items.heroHealth", "items.workShield", "items.workArmor", "items.stillGuard", "items.shieldLonger", "items.healMore", "items.areaWider", "items.slowLonger", "items.quickerPercent", "items.extraLand", "items.mothNet", "items.mouseBane", "items.sponge", "items.curtain", "items.catBell", "items.thorns", "items.dustMagnet", "items.pierce", "heroes.healthPerPoint", "heroes.hitBase", "heroes.hitPerPower", "heroes.meleeRadius", "heroes.rangedRadiusBase", "heroes.rangedRadiusPerReach", "heroes.meleePeriod", "heroes.rangedPeriod", "heroes.speedBase", "heroes.speedPerStep", "heroes.speedMax", "heroes.armorFactor", "heroes.spellDefenceFactor", "heroes.levelGrowth", "heroes.stillSteps", "heroes.stillArmor", "heroes.revivePercent", "abilities.cooldownShot", "abilities.cooldownDash", "abilities.cooldownArea", "abilities.cooldownThrow", "abilities.cooldownSlow", "abilities.cooldownShield", "abilities.cooldownHeal", "abilities.shotSpeed", "abilities.shotLife", "abilities.shotDamage", "abilities.shotHitRadius", "abilities.throwRadius", "abilities.throwStep", "abilities.throwMaxSteps", "abilities.throwDamage", "abilities.areaRadius", "abilities.areaDamage", "abilities.dashLength", "abilities.dashRadius", "abilities.dashDamage", "abilities.shieldRadius", "abilities.shieldDivisor", "abilities.shieldSteps", "abilities.healRadius", "abilities.healDivisor", "abilities.slowRadius", "abilities.slowSteps", "lands.lampHp", "lands.lampPull", "lands.trapUses", "lands.trapHit", "lands.trapReset", "lands.landsMax", "lands.saltReach", "lands.tapePercent", "lands.rugArmor", "lands.rugHeal", "lands.rugHealEvery", "lands.picksStart", "lands.picksMax", "lands.picksPerWave", "lands.picksBossBonus", "rewards.offerSize", "rewards.repair", "rewards.damage", "rewards.armor", "rewards.health", "rewards.reach", "rewards.speed", "rewards.quickCut", "rewards.quickMax", "rewards.minCut"];

// Расы, составы, выбор, бесконечные волны: подписи чисел группы «effects».
Object.assign(BALANCE_LABELS, {
 "effects.retakePrice": { en: "Take a point back: first price", ru: "«Вернуть очко»: первая цена" },
 "effects.retakeStep": { en: "Take a point back: price growth per use", ru: "«Вернуть очко»: на сколько каждый следующий раз дороже" },
 "effects.racePeopleHealth": { en: "People trait: health", ru: "Свойство расы Люди: к здоровью" },
 "effects.raceGnomesArmor": { en: "Gnomes trait: armor", ru: "Свойство расы Гномы: к броне" },
 "effects.raceWitchesPower": { en: "Witches trait: ability power, %", ru: "Свойство расы Ведьмы: насколько сильнее способности" },
 "effects.raceMagesCut": { en: "Mages trait: faster abilities, %", ru: "Свойство расы Маги: насколько быстрее способности" },
 "effects.raceUndeadGuard": { en: "Undead trait: armor while standing", ru: "Свойство расы Нежить: к броне стоя" },
 "effects.raceWaterSpeed": { en: "Water Folk trait: speed", ru: "Свойство расы Водяные: к скорости" },
});
Object.assign(BALANCE_SUB, {
 "effects.retakePrice": "effects",
 "effects.retakeStep": "effects",
 "effects.racePeopleHealth": "effects",
 "effects.raceGnomesArmor": "effects",
 "effects.raceWitchesPower": "effects",
 "effects.raceMagesCut": "effects",
 "effects.raceUndeadGuard": "effects",
 "effects.raceWaterSpeed": "effects",
});
BALANCE_SUB_NAMES.effects = { effects: { en: "Races, squads, choice and endless waves", ru: "Расы, составы, выбор и бесконечные волны" } };
BALANCE_GROUPS.splice(BALANCE_GROUPS.findIndex((g) => g.key === "hard"), 0, { key: "effects", name: { en: "Races, squads, choice and endless waves", ru: "Расы, составы, выбор и бесконечные волны" } });
BALANCE_ORDER.push("effects.retakePrice", "effects.retakeStep", "effects.racePeopleHealth", "effects.raceGnomesArmor", "effects.raceWitchesPower", "effects.raceMagesCut", "effects.raceUndeadGuard", "effects.raceWaterSpeed");

// Выбор (план роста, этап 3): подписи чисел «Других вариантов», «Убрать вариант», продажи.
Object.assign(BALANCE_LABELS, {
 "effects.morePrice": { en: "Other options: first price in a pause", ru: "«Другие варианты»: первая цена в паузе между волнами" },
 "effects.moreStep": { en: "Other options: price growth per press in a pause", ru: "«Другие варианты»: на сколько каждое следующее нажатие в паузе дороже" },
 "effects.removeMax": { en: "Remove an option: how many per game", ru: "«Убрать вариант»: сколько вариантов можно убрать за партию" },
 "effects.sellPercent": { en: "Selling an item: share of the price returned, %", ru: "Продажа предмета: сколько процентов цены возвращается" },
});
Object.assign(BALANCE_SUB, {
 "effects.morePrice": "effects",
 "effects.moreStep": "effects",
 "effects.removeMax": "effects",
 "effects.sellPercent": "effects",
});
BALANCE_ORDER.push("effects.morePrice", "effects.moreStep", "effects.removeMax", "effects.sellPercent");

// Связи (план роста, этап 5): подписи чисел бонусов за состав и ступени против врагов работы.
Object.assign(BALANCE_LABELS, {
 "effects.teamRaceHealth": { en: "Squad “One race”: extra health, %", ru: "Состав «Одна раса»: насколько больше здоровья у карт этой расы" },
 "effects.teamMixedHit": { en: "Squad “Near and far”: extra hit for all, %", ru: "Состав «Ближняя и дальняя»: насколько сильнее удар у всех" },
 "effects.teamRacesCut": { en: "Squad “Three races”: faster abilities, %", ru: "Состав «Три расы»: насколько быстрее способности у всех" },
 "effects.teamCoverArmor": { en: "Squad “Shield and healing”: armor for all", ru: "Состав «Щит и лечение»: к броне всех карт" },
 "effects.teamTwinsPower": { en: "Squad “Twin helpers”: stronger third ability, %", ru: "Состав «Двое одинаковых помощников»: насколько сильнее их третья способность" },
});
Object.assign(BALANCE_SUB, {
 "effects.teamRaceHealth": "effects",
 "effects.teamMixedHit": "effects",
 "effects.teamRacesCut": "effects",
 "effects.teamCoverArmor": "effects",
 "effects.teamTwinsPower": "effects",
});
BALANCE_ORDER.push("effects.teamRaceHealth", "effects.teamMixedHit", "effects.teamRacesCut", "effects.teamCoverArmor", "effects.teamTwinsPower");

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
 "effects.endlessWaves": "effects",
 "effects.endlessCountStep": "effects",
 "effects.endlessHpStep": "effects",
 "effects.endlessHitStep": "effects",
 "effects.condMicePercent": "effects",
 "effects.condMiceDustPercent": "effects",
 "effects.condBeamRatePercent": "effects",
 "effects.condWorkHealthPercent": "effects",
 "effects.condSwarmPercent": "effects",
 "effects.condSwarmDustPercent": "effects",
 "effects.condFrailCardPercent": "effects",
 "effects.condFrailWorkPercent": "effects",
 "effects.condExtraPoints": "effects",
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
 "upgrades.throwWidePercent": { en: "Throw upgrade “Wider throw”: wider blast per rank, %", ru: "Улучшение «Бросок шире»: насколько шире взрыв за ранг, %" },
 "upgrades.throwStrongPercent": { en: "Throw upgrade “Stronger throw”: extra damage per rank, %", ru: "Улучшение «Бросок сильнее»: насколько больше урон за ранг, %" },
 "upgrades.throwSlowSteps": { en: "Throw upgrade “Slowing throw”: slow duration per rank, steps", ru: "Улучшение «Бросок замедляет»: сколько шагов замедление за ранг" },
 "upgrades.throwFarPercent": { en: "Throw upgrade “Farther throw”: extra distance per rank, %", ru: "Улучшение «Бросок дальше»: насколько дальше летит за ранг, %" },
 "upgrades.throwQuickCut": { en: "Throw upgrade “Quicker throw”: shorter cooldown per rank, %", ru: "Улучшение «Бросок чаще»: на сколько процентов быстрее готов за ранг" },
 "upgrades.healStrongPercent": { en: "Heal upgrade “Stronger healing”: extra healing per rank, %", ru: "Улучшение «Лечение сильнее»: насколько больше лечит за ранг, %" },
 "upgrades.healWidePercent": { en: "Heal upgrade “Wider healing”: wider circle per rank, %", ru: "Улучшение «Лечение шире»: насколько шире круг за ранг, %" },
 "upgrades.healLowPercent": { en: "Heal upgrade “Healing the weak”: extra healing below half health per rank, %", ru: "Улучшение «Лечение слабых»: насколько сильнее лечит карты с здоровьем меньше половины за ранг, %" },
 "upgrades.healWorkPercent": { en: "Heal upgrade “Healing the work”: share of healing the work gets per rank, %", ru: "Улучшение «Лечение работы»: какую долю лечения получает работа за ранг, %" },
 "upgrades.healQuickCut": { en: "Heal upgrade “Quicker healing”: shorter cooldown per rank, %", ru: "Улучшение «Лечение чаще»: на сколько процентов быстрее готово за ранг" },
 "upgrades.shotStrongPercent": { en: "Shot upgrade “Stronger shot”: extra damage per rank, %", ru: "Улучшение «Выстрел сильнее»: насколько больше урон за ранг, %" },
 "upgrades.shotQuickCut": { en: "Shot upgrade “Quicker shot”: shorter cooldown per rank, %", ru: "Улучшение «Выстрел чаще»: на сколько процентов быстрее готов за ранг" },
 "upgrades.shotVolleyPercent": { en: "Shot upgrade “Volley”: damage share of each extra shot, %", ru: "Улучшение «Залп»: какую долю урона несёт каждый добавочный выстрел, %" },
 "upgrades.shotVolleySpread": { en: "Shot upgrade “Volley”: how far extra shots spread, %", ru: "Улучшение «Залп»: на сколько расходятся добавочные выстрелы (наклон), %" },
 "upgrades.areaStrongPercent": { en: "Area upgrade “Stronger strike”: extra damage per rank, %", ru: "Улучшение «Удар сильнее»: насколько больше урон по площади за ранг, %" },
 "upgrades.areaQuickCut": { en: "Area upgrade “Quicker strike”: shorter cooldown per rank, %", ru: "Улучшение «Удар чаще»: на сколько процентов быстрее готов за ранг" },
 "upgrades.areaPull": { en: "Area upgrade “Pulling strike”: pull per rank, thousandths of a cell", ru: "Улучшение «Удар притягивает»: на сколько притягивает за ранг, тысячных клетки" },
 "upgrades.dashStrongPercent": { en: "Dash upgrade “Stronger dash”: extra damage per rank, %", ru: "Улучшение «Рывок сильнее»: насколько больше урон за ранг, %" },
 "upgrades.dashQuickCut": { en: "Dash upgrade “Quicker dash”: shorter cooldown per rank, %", ru: "Улучшение «Рывок чаще»: на сколько процентов быстрее готов за ранг" },
 "upgrades.dashWidePercent": { en: "Dash upgrade “Wider dash”: wider landing strike per rank, %", ru: "Улучшение «Рывок шире»: насколько шире удар в конце рывка за ранг, %" },
 "upgrades.slowQuickCut": { en: "Slow upgrade “Quicker slowing”: shorter cooldown per rank, %", ru: "Улучшение «Замедление чаще»: на сколько процентов быстрее готово за ранг" },
 "upgrades.slowHitPercent": { en: "Slow upgrade “Hurting slowing”: damage share per rank, %", ru: "Улучшение «Замедление ранит»: какую долю урона получают замедляемые за ранг, %" },
 "upgrades.slowDeepPercent": { en: "Slow upgrade “Deeper slowing”: slower walking per rank, %", ru: "Улучшение «Замедление глубже»: на сколько процентов медленнее идут замедлённые за ранг" },
 "upgrades.shieldWidePercent": { en: "Shield upgrade “Wider shield”: wider circle per rank, %", ru: "Улучшение «Щит шире»: насколько шире круг за ранг, %" },
 "upgrades.shieldLongPercent": { en: "Shield upgrade “Longer shield”: longer duration per rank, %", ru: "Улучшение «Щит дольше»: насколько дольше держится за ранг, %" },
 "upgrades.shieldQuickCut": { en: "Shield upgrade “Quicker shield”: shorter cooldown per rank, %", ru: "Улучшение «Щит чаще»: на сколько процентов быстрее готов за ранг" },
 "upgrades.shieldReflectPercent": { en: "Shield upgrade “Returning shield”: share of absorbed damage returned per rank, %", ru: "Улучшение «Щит возвращает удар»: какая доля поглощённого уходит обратно за ранг, %" },
 "upgrades.dashShieldPercent": { en: "Combo “Dash with a shield”: share of a normal shield for cards near the landing spot per rank, %", ru: "Сочетание «Рывок со щитом»: какую долю обычного щита получают карты у места приземления за ранг, %" },
 "upgrades.shieldHealsPercent": { en: "Combo “Shield that heals”: share of absorbed damage turned into healing per rank, %", ru: "Сочетание «Щит лечит»: какую долю поглощённого урона щит возвращает здоровьем за ранг, %" },
 "upgrades.areaFar": { en: "Combo “Strike from afar”: how much farther the strike lands per rank, thousandths of a cell", ru: "Сочетание «Удар издалека»: на сколько дальше от карты бьёт удар за ранг, тысячных клетки" },
 "upgrades.dashSweepPercent": { en: "Combo “Dash that strikes on the way”: share of dash damage along the path per rank, %", ru: "Сочетание «Рывок бьёт по пути»: какую долю урона рывка получают вредители по пути за ранг, %" },
 "upgrades.dashHealsPercent": { en: "Combo “Dash that heals”: share of a normal heal per rank, %", ru: "Сочетание «Рывок лечит»: какую долю обычного лечения получают карты на пути за ранг, %" },
 "upgrades.shieldKnock": { en: "Combo “Shield that pushes”: knockback per rank, thousandths of a cell", ru: "Сочетание «Щит отбрасывает»: на сколько отбрасывает за ранг, тысячных клетки" },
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
 "upgrades.throwWidePercent": "upgrades3",
 "upgrades.throwStrongPercent": "upgrades3",
 "upgrades.throwSlowSteps": "upgrades3",
 "upgrades.throwFarPercent": "upgrades3",
 "upgrades.throwQuickCut": "upgrades3",
 "upgrades.healStrongPercent": "upgrades3",
 "upgrades.healWidePercent": "upgrades3",
 "upgrades.healLowPercent": "upgrades3",
 "upgrades.healWorkPercent": "upgrades3",
 "upgrades.healQuickCut": "upgrades3",
 "upgrades.shotStrongPercent": "upgrades3",
 "upgrades.shotQuickCut": "upgrades3",
 "upgrades.shotVolleyPercent": "upgrades3",
 "upgrades.shotVolleySpread": "upgrades3",
 "upgrades.areaStrongPercent": "upgrades3",
 "upgrades.areaQuickCut": "upgrades3",
 "upgrades.areaPull": "upgrades3",
 "upgrades.dashStrongPercent": "upgrades3",
 "upgrades.dashQuickCut": "upgrades3",
 "upgrades.dashWidePercent": "upgrades3",
 "upgrades.slowQuickCut": "upgrades3",
 "upgrades.slowHitPercent": "upgrades3",
 "upgrades.slowDeepPercent": "upgrades3",
 "upgrades.shieldWidePercent": "upgrades3",
 "upgrades.shieldLongPercent": "upgrades3",
 "upgrades.shieldQuickCut": "upgrades3",
 "upgrades.shieldReflectPercent": "upgrades3",
 "upgrades.dashShieldPercent": "upgrades3",
 "upgrades.shieldHealsPercent": "upgrades3",
 "upgrades.areaFar": "upgrades3",
 "upgrades.dashSweepPercent": "upgrades3",
 "upgrades.dashHealsPercent": "upgrades3",
 "upgrades.shieldKnock": "upgrades3",
});
BALANCE_SUB_NAMES.upgrades = { upgrades3: { en: "Upgrades", ru: "Улучшения" } };
BALANCE_GROUPS.splice(BALANCE_GROUPS.findIndex((g) => g.key === "hard"), 0, { key: "upgrades", name: { en: "Upgrades", ru: "Улучшения" } });
BALANCE_ORDER.push("upgrades.menuSize", "upgrades.rankMax", "upgrades.comboNeed", "upgrades.chainOrder", "upgrades.pickAny", "upgrades.freeEvery", "upgrades.genHit", "upgrades.genHealth", "upgrades.genArmor", "upgrades.genReach", "upgrades.genSpeed", "upgrades.genStand", "upgrades.shotPierce", "upgrades.shotRangePercent", "upgrades.areaWidePercent", "upgrades.areaKnock", "upgrades.dashLongPercent", "upgrades.dashTwicePercent", "upgrades.slowWidePercent", "upgrades.slowLongPercent", "upgrades.shieldStrongPercent", "upgrades.stickyWaveSteps", "upgrades.stickyTrailSteps", "upgrades.slowingShotSteps");
BALANCE_ORDER.push("upgrades.throwWidePercent", "upgrades.throwStrongPercent", "upgrades.throwSlowSteps", "upgrades.throwFarPercent", "upgrades.throwQuickCut", "upgrades.healStrongPercent", "upgrades.healWidePercent", "upgrades.healLowPercent", "upgrades.healWorkPercent", "upgrades.healQuickCut");
BALANCE_ORDER.push("upgrades.shotStrongPercent", "upgrades.shotQuickCut", "upgrades.shotVolleyPercent", "upgrades.shotVolleySpread", "upgrades.areaStrongPercent", "upgrades.areaQuickCut", "upgrades.areaPull", "upgrades.dashStrongPercent", "upgrades.dashQuickCut", "upgrades.dashWidePercent", "upgrades.slowQuickCut", "upgrades.slowHitPercent", "upgrades.slowDeepPercent", "upgrades.shieldWidePercent", "upgrades.shieldLongPercent", "upgrades.shieldQuickCut", "upgrades.shieldReflectPercent");
BALANCE_ORDER.push("upgrades.dashShieldPercent", "upgrades.shieldHealsPercent", "upgrades.areaFar", "upgrades.dashSweepPercent", "upgrades.dashHealsPercent", "upgrades.shieldKnock");

// Оружие (план `TASKS-DEFENCE-WEAPONS.md`): подписи чисел группы «weapons».
BALANCE_LABELS["weapons.on"] = { en: "Weapons: on (1 yes, 0 no)", ru: "Оружие включено: 1 — да, 0 — нет" };
BALANCE_LABELS["weapons.slots"] = { en: "Weapons: slots per card", ru: "Слотов оружия у карты" };
BALANCE_LABELS["weapons.dropSmall"] = { en: "Weapons: drop chance from a small pest, per mille", ru: "Шанс выпадения оружия с мелкого вредителя, в тысячных" };
BALANCE_LABELS["weapons.dropBig"] = { en: "Weapons: drop chance from a big pest (thief, alpha, queen, cat), per mille", ru: "Шанс выпадения оружия с крупного вредителя (вор, вожак, матка, кот), в тысячных" };
BALANCE_LABELS["weapons.dropLife"] = { en: "Weapons: how long a weapon lies on the floor", ru: "Сколько оружие лежит на полу" };
BALANCE_LABELS["weapons.dropHold"] = { en: "Weapons: how long a dropped weapon cannot be picked up", ru: "Сколько выброшенное оружие нельзя подобрать" };
BALANCE_LABELS["weapons.pickupReach"] = { en: "Weapons: pickup distance", ru: "На каком расстоянии оружие подбирается" };
BALANCE_LABELS["weapons.levelDamage"] = { en: "Weapons: damage added per level above the first, %", ru: "Прибавка к урону оружия за уровень выше первого, %" };
BALANCE_LABELS["weapons.crossbowCharges"] = { en: "Crossbow: charges", ru: "Арбалет: зарядов" };
BALANCE_LABELS["weapons.crossbowPeriod"] = { en: "Crossbow: steps between shots", ru: "Арбалет: шагов между выстрелами" };
BALANCE_LABELS["weapons.crossbowDamage"] = { en: "Crossbow: bolt damage, % of a card's blow", ru: "Арбалет: урон болта, % от удара карты" };
BALANCE_LABELS["weapons.crossbowSpeed"] = { en: "Crossbow: bolt speed", ru: "Арбалет: скорость болта" };
BALANCE_LABELS["weapons.crossbowLife"] = { en: "Crossbow: how long a bolt flies", ru: "Арбалет: сколько шагов летит болт" };
BALANCE_LABELS["weapons.crossbowPierce"] = { en: "Crossbow: pests a bolt pierces at level 1", ru: "Арбалет: сколько вредителей пробивает болт на первом уровне" };
BALANCE_LABELS["weapons.crossbowPierceStep"] = { en: "Crossbow: extra pierce per level", ru: "Арбалет: прибавка к пробиванию за уровень" };
BALANCE_LABELS["weapons.shotgunCharges"] = { en: "Shotgun: charges", ru: "Дробовик: зарядов" };
BALANCE_LABELS["weapons.shotgunPeriod"] = { en: "Shotgun: steps between shots", ru: "Дробовик: шагов между выстрелами" };
BALANCE_LABELS["weapons.shotgunDamage"] = { en: "Shotgun: damage of one pellet, % of a card's blow", ru: "Дробовик: урон осколка, % от удара карты" };
BALANCE_LABELS["weapons.shotgunSpeed"] = { en: "Shotgun: pellet speed", ru: "Дробовик: скорость осколка" };
BALANCE_LABELS["weapons.shotgunLife"] = { en: "Shotgun: how long a pellet flies (range)", ru: "Дробовик: сколько шагов летит осколок (дальность)" };
BALANCE_LABELS["weapons.shotgunPellets"] = { en: "Shotgun: pellets per shot at level 1", ru: "Дробовик: осколков за выстрел на первом уровне" };
BALANCE_LABELS["weapons.shotgunPelletsStep"] = { en: "Shotgun: extra pellets per level", ru: "Дробовик: прибавка к осколкам за уровень" };
BALANCE_LABELS["weapons.shotgunSpread"] = { en: "Shotgun: fan spread, %", ru: "Дробовик: разброс веера, %" };
Object.assign(BALANCE_SUB, {
 "weapons.on": "weapons1",
 "weapons.slots": "weapons1",
 "weapons.dropSmall": "weapons1",
 "weapons.dropBig": "weapons1",
 "weapons.dropLife": "weapons1",
 "weapons.dropHold": "weapons1",
 "weapons.pickupReach": "weapons1",
 "weapons.levelDamage": "weapons1",
 "weapons.crossbowCharges": "weapons1",
 "weapons.crossbowPeriod": "weapons1",
 "weapons.crossbowDamage": "weapons1",
 "weapons.crossbowSpeed": "weapons1",
 "weapons.crossbowLife": "weapons1",
 "weapons.crossbowPierce": "weapons1",
 "weapons.crossbowPierceStep": "weapons1",
 "weapons.shotgunCharges": "weapons1",
 "weapons.shotgunPeriod": "weapons1",
 "weapons.shotgunDamage": "weapons1",
 "weapons.shotgunSpeed": "weapons1",
 "weapons.shotgunLife": "weapons1",
 "weapons.shotgunPellets": "weapons1",
 "weapons.shotgunPelletsStep": "weapons1",
 "weapons.shotgunSpread": "weapons1"
});
BALANCE_SUB_NAMES.weapons = { weapons1: { en: "Weapons", ru: "Оружие" } };
BALANCE_GROUPS.splice(BALANCE_GROUPS.findIndex((g) => g.key === "hard"), 0, { key: "weapons", name: { en: "Weapons", ru: "Оружие" } });
BALANCE_ORDER.push("weapons.on", "weapons.slots", "weapons.dropSmall", "weapons.dropBig", "weapons.dropLife", "weapons.dropHold", "weapons.pickupReach", "weapons.levelDamage", "weapons.crossbowCharges", "weapons.crossbowPeriod", "weapons.crossbowDamage", "weapons.crossbowSpeed", "weapons.crossbowLife", "weapons.crossbowPierce", "weapons.crossbowPierceStep", "weapons.shotgunCharges", "weapons.shotgunPeriod", "weapons.shotgunDamage", "weapons.shotgunSpeed", "weapons.shotgunLife", "weapons.shotgunPellets", "weapons.shotgunPelletsStep", "weapons.shotgunSpread");

BALANCE_LABELS["weapons.dropPity"] = { en: "Weapons: chance added by each pest in a row without a drop, per mille", ru: "Оружие: сколько к шансу выпадения прибавляет каждый вредитель подряд без выпадения, в тысячных" };
BALANCE_LABELS["weapons.dropPityMax"] = { en: "Weapons: most the pity can add to the drop chance, per mille", ru: "Оружие: сколько всего может прибавить такая прибавка, в тысячных" };
BALANCE_LABELS["weapons.crossbowFrom"] = { en: "Crossbow: first wave it can drop (from 0)", ru: "Арбалет: с какой волны (с нуля) может выпасть" };
BALANCE_LABELS["weapons.shotgunFrom"] = { en: "Shotgun: first wave it can drop (from 0)", ru: "Дробовик: с какой волны (с нуля) может выпасть" };
Object.assign(BALANCE_SUB, {"weapons.dropPity": "weapons1", "weapons.dropPityMax": "weapons1", "weapons.crossbowFrom": "weapons1", "weapons.shotgunFrom": "weapons1"});
BALANCE_ORDER.push("weapons.dropPity", "weapons.dropPityMax", "weapons.crossbowFrom", "weapons.shotgunFrom");

BALANCE_LABELS["weapons.boomerangFrom"] = { en: "Boomerang: first wave it can drop (from 0)", ru: "С какой волны (с нуля) бумеранг может выпасть" };
BALANCE_LABELS["weapons.boomerangCharges"] = { en: "Boomerang: charges", ru: "Зарядов у бумеранга" };
BALANCE_LABELS["weapons.boomerangPeriod"] = { en: "Boomerang: steps between throws", ru: "Шагов между бросками бумеранга" };
BALANCE_LABELS["weapons.boomerangDamage"] = { en: "Boomerang: damage, % of a card's blow", ru: "Урон бумеранга, в процентах от удара карты" };
BALANCE_LABELS["weapons.boomerangSpeed"] = { en: "Boomerang: speed", ru: "Скорость бумеранга" };
BALANCE_LABELS["weapons.boomerangLife"] = { en: "Boomerang: steps from the card to the turn", ru: "Сколько шагов бумеранг летит от карты до разворота" };
BALANCE_LABELS["weapons.boomerangPierce"] = { en: "Boomerang: pests pierced on one pass", ru: "Сколько вредителей бумеранг пробивает за пролёт" };
BALANCE_LABELS["weapons.iceFrom"] = { en: "Ice staff: first wave it can drop (from 0)", ru: "С какой волны (с нуля) ледяной посох может выпасть" };
BALANCE_LABELS["weapons.iceCharges"] = { en: "Ice staff: charges", ru: "Зарядов у ледяного посоха" };
BALANCE_LABELS["weapons.icePeriod"] = { en: "Ice staff: steps between shots", ru: "Шагов между выстрелами ледяного посоха" };
BALANCE_LABELS["weapons.iceDamage"] = { en: "Ice staff: shot damage, % of a card's blow", ru: "Урон выстрела ледяного посоха, в процентах от удара карты" };
BALANCE_LABELS["weapons.iceSpeed"] = { en: "Ice staff: shot speed", ru: "Скорость выстрела ледяного посоха" };
BALANCE_LABELS["weapons.iceLife"] = { en: "Ice staff: how long a shot flies", ru: "Сколько шагов летит выстрел ледяного посоха" };
BALANCE_LABELS["weapons.iceSlow"] = { en: "Ice staff: slow steps at level 1", ru: "Сколько шагов замедление от ледяного посоха на первом уровне" };
BALANCE_LABELS["weapons.iceSlowStep"] = { en: "Ice staff: extra slow steps per level", ru: "Прибавка к замедлению за уровень выше первого" };
BALANCE_LABELS["weapons.iceFrozen"] = { en: "Ice staff: bonus damage on frozen pests, %", ru: "На сколько процентов сильнее бьёт посох замороженных" };
BALANCE_LABELS["weapons.chainFrom"] = { en: "Chain lightning: first wave it can drop (from 0)", ru: "С какой волны (с нуля) цепная молния может выпасть" };
BALANCE_LABELS["weapons.chainCharges"] = { en: "Chain lightning: charges", ru: "Зарядов у цепной молнии" };
BALANCE_LABELS["weapons.chainPeriod"] = { en: "Chain lightning: steps between strikes", ru: "Шагов между разрядами цепной молнии" };
BALANCE_LABELS["weapons.chainDamage"] = { en: "Chain lightning: first strike damage, % of a card's blow", ru: "Урон первого разряда, в процентах от удара карты" };
BALANCE_LABELS["weapons.chainReach"] = { en: "Chain lightning: how far from the card it takes a target", ru: "На каком расстоянии от карты молния берёт цель" };
BALANCE_LABELS["weapons.chainJumps"] = { en: "Chain lightning: jumps at level 1", ru: "Сколько раз разряд перескакивает на первом уровне" };
BALANCE_LABELS["weapons.chainJumpsStep"] = { en: "Chain lightning: extra jumps per level", ru: "Прибавка к прыжкам за уровень выше первого" };
BALANCE_LABELS["weapons.chainRadius"] = { en: "Chain lightning: jump distance", ru: "На какое расстояние разряд перескакивает" };
BALANCE_LABELS["weapons.chainFalloff"] = { en: "Chain lightning: damage kept after each jump, %", ru: "Сколько урона остаётся после каждого прыжка, в процентах" };
BALANCE_LABELS["weapons.potsFrom"] = { en: "Fire pots: first wave they can drop (from 0)", ru: "С какой волны (с нуля) огненные горшки могут выпасть" };
BALANCE_LABELS["weapons.potsCharges"] = { en: "Fire pots: charges", ru: "Зарядов у огненных горшков" };
BALANCE_LABELS["weapons.potsPeriod"] = { en: "Fire pots: steps between throws", ru: "Шагов между бросками горшка" };
BALANCE_LABELS["weapons.potsDamage"] = { en: "Fire pots: blast damage, % of a card's blow", ru: "Урон взрыва горшка, в процентах от удара карты" };
BALANCE_LABELS["weapons.potsRadius"] = { en: "Fire pots: blast radius at level 1", ru: "Радиус взрыва горшка на первом уровне" };
BALANCE_LABELS["weapons.potsRadiusStep"] = { en: "Fire pots: extra radius per level", ru: "Прибавка к радиусу взрыва за уровень" };
BALANCE_LABELS["weapons.potsSpeed"] = { en: "Fire pots: flight speed", ru: "Скорость полёта горшка" };
BALANCE_LABELS["weapons.potsRange"] = { en: "Fire pots: throw range", ru: "На какое расстояние от карты летит горшок" };
BALANCE_LABELS["weapons.potsFireLife"] = { en: "Fire pots: puddle burn steps at level 1", ru: "Сколько шагов горит лужа на первом уровне" };
BALANCE_LABELS["weapons.potsFireLifeStep"] = { en: "Fire pots: extra burn steps per level", ru: "Прибавка ко времени горения за уровень" };
BALANCE_LABELS["weapons.potsFireDamage"] = { en: "Fire pots: puddle damage per tick, % of a card's blow", ru: "Урон лужи за тик, в процентах от удара карты" };
BALANCE_LABELS["weapons.potsFireEvery"] = { en: "Fire pots: steps between puddle ticks", ru: "Шагов между тиками лужи" };
BALANCE_LABELS["weapons.potsFireRadius"] = { en: "Fire pots: puddle radius", ru: "Радиус горящей лужи" };
BALANCE_LABELS["weapons.laserFrom"] = { en: "Laser: first wave it can drop (from 0)", ru: "С какой волны (с нуля) лазер может выпасть" };
BALANCE_LABELS["weapons.laserCharges"] = { en: "Laser: charges (one beam tick each)", ru: "Зарядов у лазера (каждый заряд — один тик луча)" };
BALANCE_LABELS["weapons.laserPeriod"] = { en: "Laser: steps between beam ticks", ru: "Шагов между тиками луча" };
BALANCE_LABELS["weapons.laserDamage"] = { en: "Laser: tick damage, % of a card's blow", ru: "Урон тика луча, в процентах от удара карты" };
BALANCE_LABELS["weapons.laserReach"] = { en: "Laser: reach at level 1", ru: "Дальность лазера на первом уровне" };
BALANCE_LABELS["weapons.laserReachStep"] = { en: "Laser: extra reach per level", ru: "Прибавка к дальности лазера за уровень" };
BALANCE_LABELS["weapons.laserHeatStep"] = { en: "Laser: damage growth per tick on one target, %", ru: "На сколько процентов растёт урон луча с каждым тиком на одной цели" };
BALANCE_LABELS["weapons.laserHeatMax"] = { en: "Laser: most ticks the beam can heat up", ru: "Сколько тиков подряд луч может нагреваться" };
BALANCE_LABELS["weapons.minesFrom"] = { en: "Mines: first wave they can drop (from 0)", ru: "С какой волны (с нуля) мины могут выпасть" };
BALANCE_LABELS["weapons.minesCharges"] = { en: "Mines: charges", ru: "Зарядов у мин" };
BALANCE_LABELS["weapons.minesPeriod"] = { en: "Mines: steps between laying", ru: "Шагов между постановками мины" };
BALANCE_LABELS["weapons.minesDamage"] = { en: "Mines: blast damage, % of a card's blow", ru: "Урон взрыва мины, в процентах от удара карты" };
BALANCE_LABELS["weapons.minesRadius"] = { en: "Mines: blast radius", ru: "Радиус взрыва мины" };
BALANCE_LABELS["weapons.minesTrigger"] = { en: "Mines: distance that sets a mine off", ru: "На каком расстоянии от мины вредитель её взрывает" };
BALANCE_LABELS["weapons.minesLife"] = { en: "Mines: steps a mine waits", ru: "Сколько шагов мина лежит, если никто не подошёл" };
BALANCE_LABELS["weapons.minesMax"] = { en: "Mines: most mines on the field", ru: "Сколько мин одновременно на поле" };
BALANCE_LABELS["weapons.minesRange"] = { en: "Mines: how far from the card it is laid", ru: "На какое расстояние от карты кладётся мина" };
BALANCE_LABELS["weapons.minesSight"] = { en: "Mines: how far it sees a target", ru: "На каком расстоянии от карты оружие ставит мину (видит цель)" };
BALANCE_LABELS["weapons.flameFrom"] = { en: "Flamethrower: first wave it can drop (from 0)", ru: "С какой волны (с нуля) огнемёт может выпасть" };
BALANCE_LABELS["weapons.flameCharges"] = { en: "Flamethrower: charges (one flame tick each)", ru: "Зарядов у огнемёта (каждый заряд — один тик огня)" };
BALANCE_LABELS["weapons.flamePeriod"] = { en: "Flamethrower: steps between ticks", ru: "Шагов между тиками огнемёта" };
BALANCE_LABELS["weapons.flameDamage"] = { en: "Flamethrower: tick damage, % of a card's blow", ru: "Урон тика огнемёта, в процентах от удара карты" };
BALANCE_LABELS["weapons.flameReach"] = { en: "Flamethrower: reach at level 1", ru: "Дальность огнемёта на первом уровне" };
BALANCE_LABELS["weapons.flameReachStep"] = { en: "Flamethrower: extra reach per level", ru: "Прибавка к дальности огнемёта за уровень" };
BALANCE_LABELS["weapons.flameCone"] = { en: "Flamethrower: cone width as cosine of the half angle, % (lower is wider)", ru: "Ширина конуса огня: косинус полуугла в процентах (меньше — шире)" };
BALANCE_LABELS["weapons.ramFrom"] = { en: "Ram: first wave it can drop (from 0)", ru: "С какой волны (с нуля) таран может выпасть" };
BALANCE_LABELS["weapons.ramCharges"] = { en: "Ram: charges", ru: "Зарядов у тарана" };
BALANCE_LABELS["weapons.ramPeriod"] = { en: "Ram: steps between rushes", ru: "Шагов между рывками тарана" };
BALANCE_LABELS["weapons.ramDamage"] = { en: "Ram: damage to each pest hit, % of a card's blow", ru: "Урон тарана каждому задетому, в процентах от удара карты" };
BALANCE_LABELS["weapons.ramLength"] = { en: "Ram: rush length at level 1", ru: "Длина рывка тарана на первом уровне" };
BALANCE_LABELS["weapons.ramLengthStep"] = { en: "Ram: extra length per level", ru: "Прибавка к длине рывка за уровень" };
BALANCE_LABELS["weapons.ramWidth"] = { en: "Ram: width of the band it hits", ru: "Ширина полосы, в которой таран задевает вредителей" };
BALANCE_LABELS["weapons.ramKnock"] = { en: "Ram: knockback of those hit", ru: "На сколько таран отбрасывает задетых" };
BALANCE_LABELS["weapons.ramGuard"] = { en: "Ram: steps of protection after the rush", ru: "Сколько шагов карта защищена после рывка" };
BALANCE_LABELS["weapons.ramShield"] = { en: "Ram: damage the protection absorbs", ru: "Сколько урона поглощает защита после рывка" };
BALANCE_LABELS["weapons.ramRange"] = { en: "Ram: how far it sees a target", ru: "На каком расстоянии от карты таран видит цель" };
BALANCE_LABELS["weapons.magnetFrom"] = { en: "Magnet: first wave it can drop (from 0)", ru: "С какой волны (с нуля) магнит может выпасть" };
BALANCE_LABELS["weapons.magnetCharges"] = { en: "Magnet: charges (one pull each)", ru: "Зарядов у магнита (каждый — один рывок притяжения)" };
BALANCE_LABELS["weapons.magnetPeriod"] = { en: "Magnet: steps between pulls", ru: "Шагов между рывками притяжения" };
BALANCE_LABELS["weapons.magnetRadius"] = { en: "Magnet: pull radius at level 1", ru: "Радиус притяжения магнита на первом уровне" };
BALANCE_LABELS["weapons.magnetRadiusStep"] = { en: "Magnet: extra radius per level", ru: "Прибавка к радиусу магнита за уровень" };
BALANCE_LABELS["weapons.magnetPull"] = { en: "Magnet: how far one pull drags pests", ru: "На сколько магнит подтягивает вредителей за рывок" };
BALANCE_LABELS["weapons.magnetLootPull"] = { en: "Magnet: how far per step it drags dust and weapons", ru: "На сколько за шаг магнит подтягивает пыль и оружие с пола" };
BALANCE_LABELS["weapons.magnetHold"] = { en: "Magnet: steps a max-level magnet keeps pests slowed", ru: "Сколько шагов предельный магнит держит вредителей замедленными" };
BALANCE_LABELS["weapons.magnetSynergy"] = { en: "Magnet: bonus to mines, pots and lightning, %", ru: "На сколько процентов магнит усиливает мины, горшки и молнию" };
BALANCE_LABELS["weapons.fireVsDamp"] = { en: "Fire: damage vs damp, %", ru: "Во сколько процентов огонь бьёт сырость" };
Object.assign(BALANCE_SUB, {"weapons.boomerangFrom": "weapons1", "weapons.boomerangCharges": "weapons1", "weapons.boomerangPeriod": "weapons1", "weapons.boomerangDamage": "weapons1", "weapons.boomerangSpeed": "weapons1", "weapons.boomerangLife": "weapons1", "weapons.boomerangPierce": "weapons1", "weapons.iceFrom": "weapons1", "weapons.iceCharges": "weapons1", "weapons.icePeriod": "weapons1", "weapons.iceDamage": "weapons1", "weapons.iceSpeed": "weapons1", "weapons.iceLife": "weapons1", "weapons.iceSlow": "weapons1", "weapons.iceSlowStep": "weapons1", "weapons.iceFrozen": "weapons1", "weapons.chainFrom": "weapons1", "weapons.chainCharges": "weapons1", "weapons.chainPeriod": "weapons1", "weapons.chainDamage": "weapons1", "weapons.chainReach": "weapons1", "weapons.chainJumps": "weapons1", "weapons.chainJumpsStep": "weapons1", "weapons.chainRadius": "weapons1", "weapons.chainFalloff": "weapons1", "weapons.potsFrom": "weapons1", "weapons.potsCharges": "weapons1", "weapons.potsPeriod": "weapons1", "weapons.potsDamage": "weapons1", "weapons.potsRadius": "weapons1", "weapons.potsRadiusStep": "weapons1", "weapons.potsSpeed": "weapons1", "weapons.potsRange": "weapons1", "weapons.potsFireLife": "weapons1", "weapons.potsFireLifeStep": "weapons1", "weapons.potsFireDamage": "weapons1", "weapons.potsFireEvery": "weapons1", "weapons.potsFireRadius": "weapons1", "weapons.laserFrom": "weapons1", "weapons.laserCharges": "weapons1", "weapons.laserPeriod": "weapons1", "weapons.laserDamage": "weapons1", "weapons.laserReach": "weapons1", "weapons.laserReachStep": "weapons1", "weapons.laserHeatStep": "weapons1", "weapons.laserHeatMax": "weapons1", "weapons.minesFrom": "weapons1", "weapons.minesCharges": "weapons1", "weapons.minesPeriod": "weapons1", "weapons.minesDamage": "weapons1", "weapons.minesRadius": "weapons1", "weapons.minesTrigger": "weapons1", "weapons.minesLife": "weapons1", "weapons.minesMax": "weapons1", "weapons.minesRange": "weapons1", "weapons.minesSight": "weapons1", "weapons.flameFrom": "weapons1", "weapons.flameCharges": "weapons1", "weapons.flamePeriod": "weapons1", "weapons.flameDamage": "weapons1", "weapons.flameReach": "weapons1", "weapons.flameReachStep": "weapons1", "weapons.flameCone": "weapons1", "weapons.ramFrom": "weapons1", "weapons.ramCharges": "weapons1", "weapons.ramPeriod": "weapons1", "weapons.ramDamage": "weapons1", "weapons.ramLength": "weapons1", "weapons.ramLengthStep": "weapons1", "weapons.ramWidth": "weapons1", "weapons.ramKnock": "weapons1", "weapons.ramGuard": "weapons1", "weapons.ramShield": "weapons1", "weapons.ramRange": "weapons1", "weapons.magnetFrom": "weapons1", "weapons.magnetCharges": "weapons1", "weapons.magnetPeriod": "weapons1", "weapons.magnetRadius": "weapons1", "weapons.magnetRadiusStep": "weapons1", "weapons.magnetPull": "weapons1", "weapons.magnetLootPull": "weapons1", "weapons.magnetHold": "weapons1", "weapons.magnetSynergy": "weapons1", "weapons.fireVsDamp": "weapons1"});
BALANCE_ORDER.push("weapons.boomerangFrom", "weapons.boomerangCharges", "weapons.boomerangPeriod", "weapons.boomerangDamage", "weapons.boomerangSpeed", "weapons.boomerangLife", "weapons.boomerangPierce", "weapons.iceFrom", "weapons.iceCharges", "weapons.icePeriod", "weapons.iceDamage", "weapons.iceSpeed", "weapons.iceLife", "weapons.iceSlow", "weapons.iceSlowStep", "weapons.iceFrozen", "weapons.chainFrom", "weapons.chainCharges", "weapons.chainPeriod", "weapons.chainDamage", "weapons.chainReach", "weapons.chainJumps", "weapons.chainJumpsStep", "weapons.chainRadius", "weapons.chainFalloff", "weapons.potsFrom", "weapons.potsCharges", "weapons.potsPeriod", "weapons.potsDamage", "weapons.potsRadius", "weapons.potsRadiusStep", "weapons.potsSpeed", "weapons.potsRange", "weapons.potsFireLife", "weapons.potsFireLifeStep", "weapons.potsFireDamage", "weapons.potsFireEvery", "weapons.potsFireRadius", "weapons.laserFrom", "weapons.laserCharges", "weapons.laserPeriod", "weapons.laserDamage", "weapons.laserReach", "weapons.laserReachStep", "weapons.laserHeatStep", "weapons.laserHeatMax", "weapons.minesFrom", "weapons.minesCharges", "weapons.minesPeriod", "weapons.minesDamage", "weapons.minesRadius", "weapons.minesTrigger", "weapons.minesLife", "weapons.minesMax", "weapons.minesRange", "weapons.minesSight", "weapons.flameFrom", "weapons.flameCharges", "weapons.flamePeriod", "weapons.flameDamage", "weapons.flameReach", "weapons.flameReachStep", "weapons.flameCone", "weapons.ramFrom", "weapons.ramCharges", "weapons.ramPeriod", "weapons.ramDamage", "weapons.ramLength", "weapons.ramLengthStep", "weapons.ramWidth", "weapons.ramKnock", "weapons.ramGuard", "weapons.ramShield", "weapons.ramRange", "weapons.magnetFrom", "weapons.magnetCharges", "weapons.magnetPeriod", "weapons.magnetRadius", "weapons.magnetRadiusStep", "weapons.magnetPull", "weapons.magnetLootPull", "weapons.magnetHold", "weapons.magnetSynergy", "weapons.fireVsDamp");

BALANCE_LABELS["weapons.priceCrossbow"] = { en: "Weapon price in the shop: crossbow", ru: "Цена оружия в «Магазине»: арбалет" };
BALANCE_LABELS["weapons.priceShotgun"] = { en: "Weapon price in the shop: shotgun", ru: "Цена оружия в «Магазине»: дробовик" };
BALANCE_LABELS["weapons.priceBoomerang"] = { en: "Weapon price in the shop: boomerang", ru: "Цена оружия в «Магазине»: бумеранг" };
BALANCE_LABELS["weapons.priceIce"] = { en: "Weapon price in the shop: ice staff", ru: "Цена оружия в «Магазине»: ледяной посох" };
BALANCE_LABELS["weapons.priceChain"] = { en: "Weapon price in the shop: chain lightning", ru: "Цена оружия в «Магазине»: цепная молния" };
BALANCE_LABELS["weapons.pricePots"] = { en: "Weapon price in the shop: fire pots", ru: "Цена оружия в «Магазине»: огненные горшки" };
BALANCE_LABELS["weapons.priceLaser"] = { en: "Weapon price in the shop: laser", ru: "Цена оружия в «Магазине»: лазер" };
BALANCE_LABELS["weapons.priceMines"] = { en: "Weapon price in the shop: mines", ru: "Цена оружия в «Магазине»: мины" };
BALANCE_LABELS["weapons.priceFlame"] = { en: "Weapon price in the shop: flamethrower", ru: "Цена оружия в «Магазине»: огнемёт" };
BALANCE_LABELS["weapons.priceRam"] = { en: "Weapon price in the shop: ram", ru: "Цена оружия в «Магазине»: таран" };
BALANCE_LABELS["weapons.priceMagnet"] = { en: "Weapon price in the shop: magnet", ru: "Цена оружия в «Магазине»: магнит" };
Object.assign(BALANCE_SUB, {"weapons.priceCrossbow": "weapons1", "weapons.priceShotgun": "weapons1", "weapons.priceBoomerang": "weapons1", "weapons.priceIce": "weapons1", "weapons.priceChain": "weapons1", "weapons.pricePots": "weapons1", "weapons.priceLaser": "weapons1", "weapons.priceMines": "weapons1", "weapons.priceFlame": "weapons1", "weapons.priceRam": "weapons1", "weapons.priceMagnet": "weapons1"});
BALANCE_ORDER.push("weapons.priceCrossbow", "weapons.priceShotgun", "weapons.priceBoomerang", "weapons.priceIce", "weapons.priceChain", "weapons.pricePots", "weapons.priceLaser", "weapons.priceMines", "weapons.priceFlame", "weapons.priceRam", "weapons.priceMagnet");

BALANCE_LABELS["weapons.smallRare"] = { en: "Weapon tier from small pests: % rare (rest common)", ru: "Ступень оружия от мелких: сколько процентов редкого (остальное обычное)" };
BALANCE_LABELS["weapons.smallStrong"] = { en: "Weapon tier from small pests: % strong", ru: "Ступень оружия от мелких: сколько процентов сильного" };
BALANCE_LABELS["weapons.bigRare"] = { en: "Weapon tier from strong enemies: % rare", ru: "Ступень оружия от сильных врагов: сколько процентов редкого" };
BALANCE_LABELS["weapons.bigStrong"] = { en: "Weapon tier from strong enemies: % strong (rest common)", ru: "Ступень оружия от сильных врагов: сколько процентов сильного (остальное обычное)" };
BALANCE_LABELS["weapons.bossStrong"] = { en: "Boss: % chance each of its two weapons is strong (rest rare)", ru: "Два оружия босса: сколько процентов, что оружие сильное (остальное редкое)" };
BALANCE_LABELS["weapons.boughtPercent"] = { en: "Bought weapon damage, % of a found one", ru: "Урон купленного оружия в процентах от найденного" };
Object.assign(BALANCE_SUB, {"weapons.smallRare": "weapons1", "weapons.smallStrong": "weapons1", "weapons.bigRare": "weapons1", "weapons.bigStrong": "weapons1", "weapons.bossStrong": "weapons1", "weapons.boughtPercent": "weapons1"});
BALANCE_ORDER.push("weapons.smallRare", "weapons.smallStrong", "weapons.bigRare", "weapons.bigStrong", "weapons.bossStrong", "weapons.boughtPercent");

BALANCE_LABELS["weapons.sellFoundPercent"] = { en: "Found weapon: sale price, % of the kind's price at full charges", ru: "За сколько процентов цены вида продаётся найденное оружие с полными зарядами" };
BALANCE_LABELS["weapons.sellFoundLevel"] = { en: "Found weapon: sale price bonus per level above the first, %", ru: "Прибавка к цене продажи найденного оружия за уровень выше первого, %" };
Object.assign(BALANCE_SUB, {"weapons.sellFoundPercent": "weapons1", "weapons.sellFoundLevel": "weapons1"});
BALANCE_ORDER.push("weapons.sellFoundPercent", "weapons.sellFoundLevel");

BALANCE_LABELS["weapons.enemyHp"] = { en: "Weapons on: extra pest health, %", ru: "Пока оружие включено: прибавка к здоровью вредителей, %" };
Object.assign(BALANCE_SUB, {"weapons.enemyHp": "weapons1"});
BALANCE_ORDER.push("weapons.enemyHp");

BALANCE_LABELS["coop.countPair"] = { en: "Pair: pest group size, %", ru: "Двое: размер групп вредителей, %" };
BALANCE_LABELS["coop.countTrio"] = { en: "Trio: pest group size, %", ru: "Трое: размер групп вредителей, %" };
BALANCE_LABELS["coop.hpPair"] = { en: "Pair: pest health, %", ru: "Двое: здоровье вредителей, %" };
BALANCE_LABELS["coop.hpTrio"] = { en: "Trio: pest health, %", ru: "Трое: здоровье вредителей, %" };
BALANCE_LABELS["coop.workPair"] = { en: "Pair: work health, %", ru: "Двое: здоровье работы, %" };
BALANCE_LABELS["coop.workTrio"] = { en: "Trio: work health, %", ru: "Трое: здоровье работы, %" };
BALANCE_LABELS["coop.reviveSteps"] = { en: "Revive: steps an ally stands beside a fallen card", ru: "Возрождение: сколько шагов союзник стоит рядом с павшей картой" };
BALANCE_LABELS["coop.reviveRange"] = { en: "Revive: how close the ally must be", ru: "Возрождение: как близко должен стоять союзник" };
BALANCE_LABELS["coop.revivePercent"] = { en: "Revive: health of a revived card, %", ru: "Возрождение: здоровье возрождённой карты, %" };
BALANCE_LABELS["coop.reviveDecay"] = { en: "Revive: progress lost per step without an ally", ru: "Возрождение: сколько хода теряется в шаг без союзника" };
BALANCE_LABELS["coop.giftWave"] = { en: "Gift: dust one player may pass on per pause", ru: "Передача: сколько пыли можно передать за одну паузу" };
BALANCE_LABELS["coop.giftGame"] = { en: "Gift: dust one player may pass on per game", ru: "Передача: сколько пыли можно передать за партию" };
BALANCE_LABELS["coop.dustPercent"] = { en: "Rewards: dust into the wallet, % of solo", ru: "Награды: пыль в кошелёк, % от одиночной" };
BALANCE_LABELS["coop.xpPercent"] = { en: "Rewards: card experience, % of solo", ru: "Награды: опыт карт, % от одиночной" };
Object.assign(BALANCE_SUB, {"coop.countPair": "coop1", "coop.countTrio": "coop1", "coop.hpPair": "coop1", "coop.hpTrio": "coop1", "coop.workPair": "coop1", "coop.workTrio": "coop1", "coop.reviveSteps": "coop1", "coop.reviveRange": "coop1", "coop.revivePercent": "coop1", "coop.reviveDecay": "coop1", "coop.giftWave": "coop1", "coop.giftGame": "coop1", "coop.dustPercent": "coop1", "coop.xpPercent": "coop1"});
BALANCE_SUB_NAMES.coop = { coop1: { en: "Together", ru: "Вместе" } };
BALANCE_GROUPS.splice(BALANCE_GROUPS.findIndex((g) => g.key === "hard"), 0, { key: "coop", name: { en: "Together (co-op)", ru: "Совместная партия" } });
BALANCE_ORDER.push("coop.countPair", "coop.countTrio", "coop.hpPair", "coop.hpTrio", "coop.workPair", "coop.workTrio", "coop.reviveSteps", "coop.reviveRange", "coop.revivePercent", "coop.reviveDecay", "coop.giftWave", "coop.giftGame", "coop.dustPercent", "coop.xpPercent");
BALANCE_LABELS["coop.hardHpPair"] = { en: "Pair, hard: extra pest health, %", ru: "Двое, хард: ещё прибавка к здоровью вредителей, %" };
BALANCE_LABELS["coop.hardHpTrio"] = { en: "Trio, hard: extra pest health, %", ru: "Трое, хард: ещё прибавка к здоровью вредителей, %" };
Object.assign(BALANCE_SUB, {"coop.hardHpPair": "coop1", "coop.hardHpTrio": "coop1"});
BALANCE_ORDER.push("coop.hardHpPair", "coop.hardHpTrio");
