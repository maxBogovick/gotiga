# Заметки релизов

Файл читает сервер (`src/services/release.rs`): новейший релиз стоит первым.
Когда в нём появляется номер, о котором ещё не заводили черновик, в админке
(вкладка «Канал») ждёт пост для Telegram-каналов. Номер — любой, лишь бы он
был новый и стоял после `## `.

Формат: `## номер · дата`, затем `### язык` (en обязателен, остальные — по
готовности; без языка пост выходит на английском с пометкой) и строки
`new:` (новое) и `better:` (стало лучше). До шести пунктов каждого рода,
до 220 знаков. Тон как у всего канала: без восклицаний и «успейте».
Новые работы, байки, карты и битвы в пункты не пишутся — сервер считает их
сам по журналу.

## 2026-11-16 · Оборона вместе

### en
new: Defend the Work together: up to three players in one game, each in their own browser or on one screen, with their own dust and shop
new: Revive a fallen ally, pass dust to a teammate, watch a game by link; the organizer starts each wave
better: A game between waves survives a server restart; rewards for playing together are smaller than alone

### ru
new: «Оборона работы» вместе: до трёх игроков в одной партии, каждый в своём браузере или все за одним экраном, у каждого своя пыль и свой «Магазин»
new: Можно возродить павшего союзника, передать пыль товарищу и смотреть партию по ссылке; следующую волну начинает организатор
better: Партия между волнами переживает перезапуск сервера; награды за игру вместе меньше, чем в одиночной

### de
new: Die Verteidigung des Werks zusammen: bis zu drei Spieler in einer Partie, jeder im eigenen Browser oder an einem Bildschirm, mit eigenem Staub und eigenem Laden
new: Gefallene Verbündete wiederbeleben, Staub an Mitspieler geben, eine Partie per Link ansehen; der Organisator startet jede Welle
better: Eine Partie zwischen den Wellen übersteht einen Serverneustart; Belohnungen im gemeinsamen Spiel sind kleiner als allein

### es
new: Defender la obra juntos: hasta tres jugadores en una partida, cada uno en su navegador o en una sola pantalla, con su propio polvo y su propia tienda
new: Reanimar a un aliado caído, dar polvo a un compañero y mirar una partida por enlace; el organizador empieza cada oleada
better: Una partida entre oleadas sobrevive a un reinicio del servidor; las recompensas jugando juntos son menores que solo

### it
new: Difendere l'opera insieme: fino a tre giocatori in una partita, ognuno nel proprio browser o su un solo schermo, con la propria polvere e il proprio negozio
new: Rianimare un alleato caduto, dare polvere a un compagno e guardare una partita tramite link; l'organizzatore avvia ogni ondata
better: Una partita tra le ondate sopravvive al riavvio del server; le ricompense giocando insieme sono minori che da soli

## 2026-11-03 · Забег

### en
new: A new mode, the Run: a chain of waves with your own squad, a reward after each wave, swaps and trophies from defeated enemies
better: Health and wounds carry over between waves; a lost wave still pays a little dust

### ru
new: Новый режим «Забег»: цепочка волн со своим отрядом, награда после каждой волны, замена карт и трофеи с побеждённых врагов
better: Здоровье и раны переходят из волны в волну; за проигранную волну тоже платят немного пыли

### de
new: Ein neuer Modus, der Durchlauf: eine Kette von Wellen mit dem eigenen Trupp, eine Belohnung nach jeder Welle, Tausch und Trophäen besiegter Gegner
better: Leben und Verletzungen bleiben zwischen den Wellen erhalten; auch eine verlorene Welle bringt etwas Staub

### es
new: Un modo nuevo, la Carrera: una cadena de oleadas con tu propia escuadra, una recompensa tras cada oleada, cambios y trofeos de los enemigos derrotados
better: La salud y las heridas se mantienen entre oleadas; una oleada perdida también da un poco de polvo

### it
new: Una nuova modalità, la Corsa: una catena di ondate con la tua squadra, una ricompensa dopo ogni ondata, scambi e trofei dei nemici sconfitti
better: Salute e ferite restano tra un’ondata e l’altra; anche un’ondata persa dà un po’ di polvere

## 2026-10-29 · Уведомления об игре

### en
new: Notifications have a fourth topic, “Cards and battles”: a message when a new card or battle appears
better: Existing subscribers are not asked anything and are not sent old cards; the topic is theirs to switch on

### de
new: Die Benachrichtigungen haben ein viertes Thema, „Karten und Schlachten“: eine Nachricht, wenn eine neue Karte oder Schlacht erscheint
better: Bestehende Abonnenten werden nicht gefragt und bekommen keine alten Karten; das Thema schalten sie selbst ein

### es
new: Las notificaciones tienen un cuarto tema, «Cartas y batallas»: un aviso cuando aparece una carta o una batalla nueva
better: A quienes ya están suscritos no se les pregunta nada ni se les envían cartas antiguas; el tema lo activan ellos

### it
new: Le notifiche hanno un quarto tema, «Carte e battaglie»: un avviso quando compare una carta o una battaglia nuova
better: Agli iscritti non si chiede nulla e non si inviano carte vecchie; il tema lo attivano loro

### ru
new: У уведомлений появилась четвёртая тема, «Карты и битвы»: сообщение, когда выходит новая карта или битва
better: Уже подписанным ничего не навязывается и старые карты не присылаются; тему они включают сами

## 2026-10-22 · Каналы по языкам

### en
new: The site is now also in Spanish, German and Italian
new: “Ask the site” (Ctrl/⌘ K): short answers about works, tales and the game
better: The search in the header finds works, tales, the gazette and cards at once
better: The Telegram channel now has a version in every language

### de
new: Die Seite gibt es jetzt auch auf Spanisch, Deutsch und Italienisch
new: „Die Seite fragen“ (Strg/⌘ K): kurze Antworten zu Werken, Geschichten und zum Spiel
better: Die Suche oben findet Werke, Geschichten, Zeitung und Karten auf einmal
better: Den Telegram-Kanal gibt es jetzt in jeder Sprache

### es
new: El sitio ahora también está en español, alemán e italiano
new: «Pregunta al sitio» (Ctrl/⌘ K): respuestas breves sobre obras, cuentos y el juego
better: La búsqueda de arriba encuentra obras, cuentos, la gaceta y cartas a la vez
better: El canal de Telegram ahora existe en cada idioma

### it
new: Il sito ora è anche in spagnolo, tedesco e italiano
new: «Chiedi al sito» (Ctrl/⌘ K): risposte brevi su opere, racconti e gioco
better: La ricerca in alto trova opere, racconti, gazzetta e carte in un colpo solo
better: Il canale Telegram ora esiste in ogni lingua

### ru
new: Сайт теперь есть и на испанском, немецком и итальянском
new: «Спросить сайт» (Ctrl/⌘ K): короткие ответы про работы, байки и игру
better: Поиск в шапке находит работы, байки, вестник и карты разом
better: У Telegram-канала теперь есть версия на каждом языке
