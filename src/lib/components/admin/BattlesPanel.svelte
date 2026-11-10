<script lang="ts">
  // The keeper's desk for the card shelf.
  //
  // Two things are edited here and they are deliberately kept apart. A CARD is
  // content: name, effect, corners, price, which work it stands for. A FRAME is
  // design: how a whole rank is dressed. Editing forty cards to change how rank
  // three looks is the mistake every card-authoring tool exists to prevent, so
  // the frames live in their own view and there are exactly five of them.
  //
  // The card editor does not draw a form beside a preview — it edits the
  // preview. `draft` is the one live `BattleCard` object; `BattleCard.svelte`
  // (`editable`) mutates its fields directly as the keeper clicks and types on
  // the card itself, and this desk never keeps a second copy of the same data
  // in a pile of loose variables that could drift from what the card shows.
  import { onDestroy, onMount, tick } from "svelte";
  import { api } from "$lib/api";
  import ChannelRepost from "$lib/components/admin/ChannelRepost.svelte";
  import {
    t,
    lang,
    LANGS,
    countForm,
    LANG_META,
    localized,
    pick,
    type Lang,
    type TranslationKey,
  } from "$lib/i18n";
  import BattleScene from "$lib/components/BattleScene.svelte";
  import FrameDesk from "$lib/components/studio/FrameDesk.svelte";
  import BattleFieldDesk from "$lib/components/admin/BattleFieldDesk.svelte";
  import {
    CARD_WIDTHS,
    DEFAULT_FRAMES,
    PRESETS_MAX,
    FRAME_MODES,
    LAYOUTS,
    KIND_SIDES,
    SLICE_FITS,
    SHEET_SHOWS,
    statMark,
    sheetSlotMark,
    SHEET_SLOT_BANDS,
    SLICE_GROW_MAX,
    SLICE_KIND,
    SLICE_KINDS,
    SLICE_LAYERS,
    SLICE_SLOTS,
    SLICE_TURNS,
    TIERS,
    HOUSE_RULES,
    rulesApart,
    UNSTANDABLE,
    DEFAULT_FIELD,
    applyInsetDelta,
    badgeReserve,
    clampTier,
    emptyBattleCard,
    completeSlices,
    defaultSheet,
    moveSheetRow,
    SHEET_BANDS,
    defaultSlices,
    dressWindowMissing,
    newOrnament,
    dressOf,
    frameName,
    frameFor,
    frameForCard,
    isFreeform,
    isBaked,
    readyCardDress,
    pictureInks,
    mostlyCyrillic,
    inkByPicture,
    freeMarkLabel,
    freeMarkOf,
    setFreeMark,
    isFreeBadge,
    FREE_SLOTS,
    FREE_TEXT_SLOTS,
    READY_ASPECT_SLACK,
    DEFAULT_ASPECT,
    kindOf,
    livePiece,
    normalizeSheet,
    sliceSigns,
    parseFocal,
    FOCAL_ZOOM_MIN,
    parseFrameOverride,
    parseLevelFrames,
    pickImageFile,
    type FrameOverride,
    type InsetKey,
    CHANNELS,
    CHANNEL_ICON,
    CHANNEL_LABELS,
    CITY_FIELD,
    cityLayout,
    probeVerdict,
    siegeGearRequests,
    siegeRules,
    siegeWarnings,
    type SiegeWarning,
  } from "$lib/battles";
  import { SITE_FONTS } from "$lib/fonts";
  import { selectOnFocus, blurOnWheel } from "$lib/utils/fields";
  import BattleCard from "$lib/components/BattleCard.svelte";
  import BattleIcon from "$lib/components/BattleIcon.svelte";
  import BattleAbilities from "$lib/components/BattleAbilities.svelte";
  import SheetHead from "$lib/components/sheet/SheetHead.svelte";
  import SheetPanel from "$lib/components/sheet/SheetPanel.svelte";
  import SheetField from "$lib/components/sheet/SheetField.svelte";
  import Medallion from "$lib/components/sheet/Medallion.svelte";
  import StatPlate from "$lib/components/sheet/StatPlate.svelte";
  import StatCell from "$lib/components/sheet/StatCell.svelte";
  import BattleAssetsPanel from "$lib/components/admin/BattleAssetsPanel.svelte";
  import BattleAssetPicker from "$lib/components/admin/BattleAssetPicker.svelte";
  import BattleFramePicker from "$lib/components/admin/BattleFramePicker.svelte";
  import BattleErrandsPanel from "$lib/components/admin/BattleErrandsPanel.svelte";
  import BattleRoutesPanel from "$lib/components/admin/BattleRoutesPanel.svelte";
  import RunStandPanel from "$lib/components/admin/RunStandPanel.svelte";
  import DefencePanel from "$lib/components/admin/DefencePanel.svelte";
  import BattleMotionsPanel from "$lib/components/admin/BattleMotionsPanel.svelte";
  import BattleMotionWear from "$lib/components/admin/BattleMotionWear.svelte";
  import BattleRaceCards from "$lib/components/admin/BattleRaceCards.svelte";
  import BattleRaceDamage from "$lib/components/admin/BattleRaceDamage.svelte";
  import type {
    BattleProbeReport,
    BattleAssetRole,
    BattleCard as BattleCardDto,
    BattleDustRates,
    BattleWelcomeGift,
    BattleClock,
    AdminBattleErrand,
    BattleCardStatus,
    BattleChannel,
    CardAbility,
    BattleFrame,
    BattleFramePreset,
    BattleRules,
    Motion,
    SheetBand,
    SheetRow,
    SheetShow,
    SheetSlot,
    SliceFit,
    SliceKind,
    SliceOrnament,
    SlicePiece,
    SliceSide,
    SliceSlot,
    SliceTurn,
    BattleRace,
    RaceDamage,
    BattleKeyword,
    BattleWeigh,
    BattleAction,
    BattleEvent,
    BattleMatch,
    BattleMatches,
    MatchReplay,
    BattleChallenge,
    BattlePlayerSide,
    Bench,
    ChallengeSetup,
    BattleGround,
    BattleField,
    AbilityVerb,
    AbilityShape,
    AbilityTrigger,
    FreeSlot,
    FigurineListItem,
    AdminUserListItem,
    BattleMe,
    SaveBattleCardRequest,
  } from "$lib/types/api";

  const REORDER_MS = 600;

  let view = $state<
    | "cards"
    | "frames"
    | "face"
    | "motions"
    | "assets"
    | "races"
    | "keywords"
    | "bench"
    | "field"
    | "hand"
    | "matches"
    | "errands"
    | "routes"
    | "stand"
    | "defence"
  >("cards");
  let cards = $state<BattleCardDto[]>([]);
  let frames = $state<BattleFrame[]>(DEFAULT_FRAMES.map(completeSlices));
  /** Свод движений. Столу он нужен ради двух вещей сразу: надеть движение на
   *  карту и проиграть его на скамье — та же комната, тот же проигрыватель. */
  let motions = $state<Motion[]>([]);
  let figurines = $state<FigurineListItem[]>([]);
  let races = $state<BattleRace[]>([]);
  let keywords = $state<BattleKeyword[]>([]);
  let loading = $state(true);
  let saving = $state(false);
  let message = $state("");
  let listQuery = $state("");
  /** Отбор списка карт по расе: id расы, `"none"` — без расы, пусто — все. */
  let listRace = $state("");

  // ── The card being written — one live object, edited on the card itself ──
  let selectedId = $state<string | null>(null);
  let draft = $state<BattleCardDto>(emptyBattleCard());
  /** Which language the on-card fields read and write. The card shows one
   *  language at a time, same as a reader would see it. */
  let editLang = $state<Lang>($lang ?? "ru");
  const capOf = (l: Lang) => l[0].toUpperCase() + l.slice(1);
  /** One language's text of a field of a card or of one of its traits:
   *  `said(draft, "title")` is `draft.titleEn`, `titleRu`, `titleUk`, `titleEs`… */
  function said(rec: object, stem: string, l: Lang = editLang): string {
    return (
      (rec as Record<string, string | null | undefined>)[stem + capOf(l)] ?? ""
    );
  }
  /** The write that goes with `said`. `nullable` for the optional fields, where
   *  the empty string means «not written» and travels as `null`. */
  function say(
    rec: object,
    stem: string,
    value: string,
    nullable = false,
    l: Lang = editLang,
  ) {
    (rec as Record<string, string | null>)[stem + capOf(l)] = nullable
      ? value || null
      : value;
  }
  /** Prices only ever show on a card's back — flipping is how the desk gets
   *  at them, the same as anyone else would have to turn the card over. */
  let facedown = $state(false);
  // The preview shows what a copy looks like, which is a different thing from
  // the card's rank — so the desk can set it, and it is off by default.
  let previewLevel = $state<number | null>(null);

  // The frames view edits one rank at a time. Five stacked blocks of sliders is
  // a wall; one rank with its card standing next to it is a workbench.
  let frameIndex = $state(0);
  let uploading = $state(false);
  /** Поле имени наряда на табличке рамки — чтобы «Новая» сразу просила имя. */
  let frameNameBox = $state<HTMLInputElement | null>(null);

  // ── The drawer of saved dresses ────────────────────────────────────────
  //
  // A frame is slow to build: a picture cut into nine pieces, four insets set
  // by eye, bands balanced against a real photograph. Presets are the drawer
  // that work goes into, so the second card that wants that frame costs one
  // click instead of an evening. Nothing renders a preset — it is only ever
  // taken out ONTO something: a rank, a race's level, all five of them, or one
  // card.
  let presets = $state<BattleFramePreset[]>([]);
  let presetName = $state("");
  /** Which saved dress the two dictionaries are about to put on. Kept apart
   *  from the frames view's own list so choosing one in the race editor never
   *  moves what the rank editor is showing. */
  let presetChosen = $state<string | null>(null);
  /**
   * Какой наряд вынут из ящика НА ЭТОТ ЧИН — то есть с чего начата работа.
   *
   * Без этого стол помнил только «надето» и тут же забывал, откуда: хранитель
   * брал наряд, дописывал к нему завиток, жал «Сохранить» — и сохранялся ЧИН,
   * а наряд в ящике оставался вчерашним. Второй раз его доставали, и завитка
   * там не было. Единственный способ было положить его обратно — вспомнить имя
   * по буквам и напечатать заново, иначе в ящике заводился близнец.
   *
   * Теперь ящик знает, что открыт, и «обновить» стоит рядом с ним.
   */
  let presetOpen = $state<string | null>(null);

  let dragFrom = $state<number | null>(null);
  let dragOver = $state<number | null>(null);
  let reorderTimer: ReturnType<typeof setTimeout> | null = null;
  let flashTimer: ReturnType<typeof setTimeout> | null = null;

  // The race dictionary, edited in its own view.
  let raceDraftId = $state<string | null>(null);
  /** Открыт разбор карт без расы вместо листа расы. */
  let raceSorting = $state(false);
  let raceDragFrom = $state<number | null>(null);
  let raceDragOver = $state<number | null>(null);
  let keywordDraftId = $state<string | null>(null);
  let keywordNameEn = $state("");
  let keywordNameRu = $state("");
  let keywordNameUk = $state("");
  let keywordNameEs = $state("");
  let keywordNameDe = $state("");
  let keywordNameIt = $state("");
  let keywordRulesEn = $state("");
  let keywordRulesRu = $state("");
  let keywordRulesUk = $state("");
  let keywordRulesEs = $state("");
  let keywordRulesDe = $state("");
  let keywordRulesIt = $state("");
  let keywordPoints = $state<number | null>(null);
  let raceNameEn = $state("");
  let raceNameRu = $state("");
  let raceNameUk = $state("");
  let raceNameEs = $state("");
  let raceNameDe = $state("");
  let raceNameIt = $state("");
  let raceNoteEn = $state("");
  let raceNoteRu = $state("");
  let raceNoteUk = $state("");
  let raceNoteEs = $state("");
  let raceNoteDe = $state("");
  let raceNoteIt = $state("");
  let raceIconUrl = $state("");
  /** Движения расы. Стоят между картой и домом: все лучники расы стреляют её
   *  стрелой, пока отдельная карта не скажет иначе. */
  let raceMotionWear = $state<string | null>(null);
  /** Урон по расам открытой расы. */
  let raceDamage = $state<RaceDamage>({ attack: 0, against: [], defence: 0, from: [] });
  /** This race's own dress per level of an owned copy — 5 slots, index 0 = level 1. */
  let raceLevelFrames = $state<(FrameOverride | null)[]>([
    null,
    null,
    null,
    null,
    null,
  ]);
  /** Which level's slot the uploader and the sample card currently show. */
  let raceLevelPreview = $state(1);

  /**
   * Шесть чисел тела. Списком, а не шестью копиями разметки: они отличаются
   * только пределами, и разъехаться им незачем.
   */
  /**
   * Пять чисел тела. Списком, а не пятью копиями разметки: они отличаются
   * только пределами, и разъехаться им незачем.
   *
   * Скорости здесь больше нет. Она бралась в весах по 2 очка за ступень — 8 за
   * пятую, весь бюджет первого чина, — а в движке её не существует: ход
   * чередуется, очерёдности по скорости в игре нет. Поле у карты сохранено и
   * значения не теряются (`cardBody` по-прежнему их отправляет), но задавать
   * число, которое ни на что не влияет, форма больше не предлагает.
   */
  // Знак берётся из `STAT_MARKS`, а не вписан сюда рукой: тот же знак стоит
  // рядом с тем же числом на лице карты, на листе взятия и в разборе сцены, и
  // плашка, называющая своё сердце отдельно, однажды покажет хранителю одну
  // картинку здесь и другую на карте, которую он этой плашкой правит.
  const bodyStats = [
    { key: "armor", label: "adminBattlesArmor", min: 0, max: 20 },
    { key: "ward", label: "adminBattlesWard", min: 0, max: 20 },
    { key: "reach", label: "adminBattlesReach", min: 0, max: 5 },
    { key: "step", label: "adminBattlesStep", min: 0, max: 3 },
    { key: "mend", label: "adminBattlesMend", min: 0, max: 20 },
  ] as const;

  /** Тот же порог, что в `battles.rs`: выше 1.15 перегруз, ниже 0.85 мертва. */
  function verdictWord(index: number): string {
    if (index > 1.15) return $t("adminBattlesOverloaded");
    if (index < 0.85) return $t("adminBattlesUnderweight");
    return $t("adminBattlesOnCurve");
  }

  function verdictColour(index: number): string {
    if (index > 1.15) return "#8f2f22";
    if (index < 0.85) return "#4d6673";
    return "#4a6141";
  }

  const tierBudget = (tier: number) =>
    8 + 6 * (Math.max(1, Math.min(5, tier)) - 1);

  // ── Стол ───────────────────────────────────────────────────────────────
  //
  // Ничего не записывает: расстановка и журнал целиком едут с каждым запросом,
  // доска пересобирается свёрткой. Поэтому со стола нельзя ни начислить пыль,
  // ни оставить мусор в базе, а свойство «журнал переигрывается» проверяется
  // на каждом клике.

  /** Величина поля этюда, открытого на столе. Не константа: этюд выбирает
   *  её сам (вкладка «Поле боя»), и стол раскладывает ту, что выбрана. */
  let benchField = $state<BattleField>({ ...DEFAULT_FIELD });
  let BENCH_WIDTH = $derived(benchField.width);
  let BENCH_DEPTH = $derived(benchField.depth * 2);

  /** Сколько карт на столе гостя: три на доске и три в руке. То же число, что
   *  `DECK_BOARD + DECK_HAND` на сервере, — здесь оно нужно, чтобы понять,
   *  сколько заёмных карт дому надо иметь, чтобы стол не был шестью копиями
   *  одной. */
  const DECK_SIZE = 6;

  /** Кто может встать на поле этюда: опубликованные и «только для этюдов»
   *  (стены, башни, таран), с ненулевым здоровьем. Зеркало серверного
   *  `can_stand_in_an_etude`: без второго статуса город собирался бы только
   *  запросом руками. */
  let benchable = $derived(
    cards.filter(
      (c) => (c.status === "published" || c.status === "etude") && c.health > 0,
    ),
  );

  let benchBoard = $state<Record<string, string>>({});
  /** Местность этюда по клетке. Рядом с расстановкой, а не внутри неё: на
   *  укрытии и в топи стоят, и одна клетка несёт и тело, и землю. */
  let benchTerrain = $state<Record<string, BattleGround>>({});
  /** Фон поля этюда: путь `/static/…` или пусто. Только вид — партии не меняет. */
  let benchBackground = $state<string | null>(null);
  let benchHands = $state<{ player: string[]; keeper: string[] }>({
    player: [],
    keeper: [],
  });
  let benchJournal = $state<BattleAction[]>([]);
  let bench = $state<Bench | null>(null);
  let benchBusy = $state(false);
  let benchBoth = $state(false);
  let benchComplaint = $state<string | null>(null);

  let benchSetup = $derived.by((): ChallengeSetup => {
    const board = (half: "keeper" | "player") =>
      Object.entries(benchBoard)
        .filter(([key]) => {
          const y = Number(key.split(",")[1]);
          return half === "keeper" ? y < benchField.depth : y >= benchField.depth;
        })
        .map(([key, card]) => {
          const [x, y] = key.split(",").map(Number);
          return { card, x, y };
        });
    return {
      playerBoard: board("player"),
      playerHand: benchHands.player,
      keeperBoard: board("keeper"),
      keeperHand: benchHands.keeper,
      // Правила едут вместе с расстановкой — и на стол, и в запись. Стол,
      // играющий домашними правилами при своих у этюда, проверял бы не тот
      // этюд, а хранитель узнавал бы об этом от гостя.
      rules: etudeOwnRules ? etudeRules : null,
      field: benchField,
      background: benchBackground,
      terrain: Object.entries(benchTerrain).map(([key, ground]) => {
        const [x, y] = key.split(",").map(Number);
        return { cell: { x, y }, ground };
      }),
    };
  });

  /** Стена или овраг под стоящим телом: сервер такую расстановку не примет.
   *  Стол поля не даёт её нарисовать, но тело могли поставить на стену уже
   *  ПОСЛЕ — выпадающим списком расстановки, — и сказать об этом надо там. */
  let wallUnderBody = $derived(
    Object.entries(benchTerrain).some(
      ([key, ground]) => UNSTANDABLE.has(ground) && !!benchBoard[key],
    ),
  );
  let terrainCount = $derived(Object.keys(benchTerrain).length);

  /**
   * Сменить величину поля. Всё, что стоит, держится у ШВА: расстояния через
   * шов не меняются, и этюд остаётся той же задачей, только на другом поле.
   * Сдвиг один на обе половины — на разницу глубины. Что за новым краем,
   * снимается, и стол говорит, сколько: молча пропавшее тело — это этюд,
   * который сохранили не тем, каким его видели.
   */
  function resizeField(next: BattleField) {
    const shift = next.depth - benchField.depth;
    const rows = next.depth * 2;
    const move = <T,>(from: Record<string, T>) => {
      const out: Record<string, T> = {};
      let lost = 0;
      for (const [key, value] of Object.entries(from)) {
        const [x, y] = key.split(",").map(Number);
        const ny = y + shift;
        if (x < next.width && ny >= 0 && ny < rows) out[`${x},${ny}`] = value;
        else lost += 1;
      }
      return { out, lost };
    };
    const bodies = move(benchBoard);
    const ground = move(benchTerrain);
    benchBoard = bodies.out;
    benchTerrain = ground.out;
    benchField = { ...next };
    benchJournal = [];
    bench = null;
    if (bodies.lost || ground.lost) {
      flash(
        `${$t("adminBattlesFieldResizedLost")}: ${bodies.lost} / ${ground.lost}`,
        6000,
      );
    }
  }



  let benchReady = $derived(
    benchSetup.playerBoard.length > 0 && benchSetup.keeperBoard.length > 0,
  );

  /** Стол притворяется партией, чтобы доску рисовал тот же компонент. */
  let benchMatch = $derived.by((): BattleMatch | null =>
    bench
      ? {
          id: "bench",
          challengeId: null,
          seq: 0,
          state: bench.state,
          legalActions: bench.legalActions,
          events: bench.events,
          outcome: bench.outcome,
          rewardDust: 0,
        }
      : null,
  );

  async function benchCall(
    next: BattleAction | null,
    playOut = false,
    autoKeeper?: boolean,
  ) {
    benchBusy = true;
    benchComplaint = null;
    try {
      const answer = await api.adminBenchBattle({
        setup: benchSetup,
        actions: benchJournal,
        next,
        // За обе стороны — хранитель молчит и ждёт, пока за него сходят.
        autoKeeper: autoKeeper ?? !benchBoth,
        // Той же рукой, какой этюд пройдёт гость: стол, проверяющий одним
        // ботом то, что достанется другому, проверяет не то.
        botDepth: etudeDepth,
        playOut,
      });
      bench = answer;
      benchJournal = answer.actions;
    } catch (e) {
      benchComplaint = String(e);
    } finally {
      benchBusy = false;
    }
  }

  /**
   * Отменить последнее действие.
   *
   * Журнал и есть истина, доска — только кэш, поэтому отмена это «выбросить
   * последнюю строку и пересобрать». Ответчик при этом молчит намеренно: иначе
   * отменённый ход хранителя он тут же сделал бы снова, и кнопка выглядела бы
   * сломанной. Если отмена вернула очередь хранителю — жмите ещё раз или
   * походите за него.
   */
  function benchUndo() {
    if (!benchJournal.length || benchBusy) return;
    benchJournal = benchJournal.slice(0, -1);
    void benchCall(null, false, false);
  }

  function benchStart() {
    benchJournal = [];
    bench = null;
    void benchCall(null);
  }

  function benchReset() {
    benchBoard = {};
    benchHands = { player: [], keeper: [] };
    benchJournal = [];
    bench = null;
    benchComplaint = null;
  }

  function benchAddToHand(side: "player" | "keeper", slug: string) {
    if (!slug) return;
    benchHands = { ...benchHands, [side]: [...benchHands[side], slug] };
  }

  function benchDropFromHand(side: "player" | "keeper", at: number) {
    benchHands = {
      ...benchHands,
      [side]: benchHands[side].filter((_, i) => i !== at),
    };
  }

  const benchTitle = (slug: string) =>
    localized(cards.find((c) => c.slug === slug), "title", $lang) || slug;

  /** Событие одной строкой, с разбором урона там, где он есть. */
  function benchLine(e: BattleEvent): string {
    if (typeof e !== "object") return String(e);
    if ("played" in e)
      return `выставлен ${benchUnitName(e.played.unit)} за ${e.played.cost}`;
    if ("moved" in e)
      return `${benchUnitName(e.moved.unit)}: ${e.moved.from.x},${e.moved.from.y} → ${e.moved.to.x},${e.moved.to.y}`;
    if ("damaged" in e) {
      const d = e.damaged;
      const why = d.trail.map((b) => `${b.step}: ${b.from}→${b.to}`).join("; ");
      const total = d.toHealth + d.toShield;
      return `${benchUnitName(d.target)} получает ${total}${why ? `  [${why}]` : ""}`;
    }
    if ("healed" in e)
      return `${benchUnitName(e.healed.target)} залечен на ${e.healed.amount}`;
    if ("immune" in e)
      return `${benchUnitName(e.immune.target)} не почувствовал`;
    if ("died" in e) return `пал ${benchUnitName(e.died.target)}`;
    if ("turnEnded" in e)
      return `— ход ${e.turnEnded.side === "player" ? "гостя" : "хранителя"} окончен`;
    if ("finished" in e) return `итог: ${e.finished.outcome}`;
    return "";
  }

  const benchUnitName = (id: number) =>
    bench
      ? benchTitle(bench.state.units[id]?.card.name ?? String(id))
      : String(id);

  // ── Этюды ──────────────────────────────────────────────────────────────
  //
  // Этюд редактируется НА СТОЛЕ, а не в отдельной форме со своей второй
  // сеткой. Причина не в экономии разметки: этюд — это расстановка, у которой
  // есть решение, и единственный способ узнать, что решение есть, — разыграть
  // её. Форма, в которой расставляют, но не играют, позволяет выложить
  // непроходимый этюд и узнать об этом от гостя.
  //
  // Поэтому порядок работы такой: расставить → разыграть → оставить. Полка
  // слева — это то, что оставили; поля наверху — то, чем оставленное
  // подписано. Расстановку они не хранят: её всегда даёт `benchSetup`.

  let challenges = $state<BattleChallenge[]>([]);
  let etudeId = $state<string | null>(null);
  let etudeTitleRu = $state("");
  let etudeTitleUk = $state("");
  let etudeTitleEs = $state("");
  let etudeTitleDe = $state("");
  let etudeTitleIt = $state("");
  let etudeTitleEn = $state("");
  let etudeNoteRu = $state("");
  let etudeNoteUk = $state("");
  let etudeNoteEs = $state("");
  let etudeNoteDe = $state("");
  let etudeNoteIt = $state("");
  let etudeNoteEn = $state("");
  /** Рука хранителя. Сложность — это она и только она: бот, которому дали
   *  лишнюю ману, ломает и честность, и всякую возможность измерить силу
   *  карты.
   *
   *  Ступеней две, а не три. Третья была измерена и не оказалась сильнее
   *  второй, а попытка сделать её сильнее считала ход секундами вместо
   *  миллисекунд. Обоснование — в `battle_core::bot::DEPTH_MAX`. */
  const BOT_HANDS = [
    { depth: 1, label: "adminBattlesHandGreedy" },
    { depth: 2, label: "adminBattlesHandSearching" },
  ] as const;
  let etudeDepth = $state(1);
  let etudeReward = $state(0);
  /** За доведённое до конца — платится и проигравшему. */
  let etudeFinish = $state(0);
  let etudeStatus = $state<BattleCardStatus>("draft");
  /** Кем задана сторона гостя. `scripted` — рукой (этюд, у него есть решение),
   *  `deck` — столом гостя (встреча). У встречи половину гостя расставлять не
   *  надо и нельзя: её приносит гость. */
  let etudeSide = $state<BattlePlayerSide>("scripted");
  // ── Правила этюда ───────────────────────────────────────────────────────
  //
  // До этой формы все этюды игрались умолчаниями дома, и ни одна из измеренных
  // ручек полке доступна не была. Между тем каждая из них меняет не оттенок, а
  // игру: шаг, тратящий ход целиком, уводит долю партий, решённых очерёдностью
  // а не картой, с 43 % на 98 %; штраф стрелку в упор переворачивает крайний
  // случай §15.2 с 2 побед из 16 на 11 из 18.
  //
  // Поэтому здесь не «настройки сложности», а вторая половина замысла этюда:
  // расстановка говорит, кто стоит, правила — во что играют.

  /** Играет ли этюд своими правилами. Выключено — в записи `null`, то есть
   *  дом; и это не то же самое, что «свои правила, совпадающие с домашними»:
   *  дом со временем меняется замером, и этюд, сказавший «как дома», обязан
   *  меняться вместе с ним. */
  let etudeOwnRules = $state(false);
  let etudeRules = $state<BattleRules>({ ...HOUSE_RULES });

  /** Ручки в том порядке, в каком их выбирают: сперва то, что меняет игру
   *  целиком, потом то, что её подкручивает. */
  const RULE_DIALS = [
    { key: "breakthrough", label: "adminBattlesRuleBreakthrough", kind: "flag" },
    { key: "keeperHoldsOnTime", label: "adminBattlesRuleKeeperHolds", kind: "flag" },
    { key: "walkSpendsTurn", label: "adminBattlesRuleWalk", kind: "flag" },
    { key: "retaliation", label: "adminBattlesRuleRetaliation", kind: "flag" },
    { key: "actsPerTurn", label: "adminBattlesRuleActs", kind: "number", min: 1, max: 255 },
    { key: "openingAttacks", label: "adminBattlesRuleOpening", kind: "number", min: 0, max: 255 },
    { key: "idleToll", label: "adminBattlesRuleIdle", kind: "number", min: 0, max: 5 },
    { key: "escalationFrom", label: "adminBattlesRuleEscalation", kind: "number", min: 0, max: 24 },
    { key: "maxRounds", label: "adminBattlesRuleRounds", kind: "number", min: 1, max: 24 },
    { key: "secondSideCoin", label: "adminBattlesRuleCoin", kind: "number", min: 0, max: 10 },
    { key: "pointBlankPower", label: "adminBattlesRulePointBlank", kind: "number", min: 0, max: 100 },
    { key: "longShotPower", label: "adminBattlesRuleLongShot", kind: "number", min: 0, max: 100 },
  ] as const;

  /** Чем эти правила отличаются от домашних — теми же словами, какими это
   *  прочтёт гость. Хранитель обязан видеть ту же строку, что и он. */
  let etudeApart = $derived(etudeOwnRules ? rulesApart(etudeRules) : []);

  /** Одна ручка. Пишется в копию, а не в объект: `$state` замечает подмену, а
   *  правку внутри — нет, и форма показывала бы вчерашнее число. */
  function tune<K extends keyof BattleRules>(key: K, value: BattleRules[K]) {
    const next = { ...etudeRules };
    next[key] = value;
    etudeRules = next;
  }

  /** Что нужно, чтобы это можно было оставить. У встречи — только половина
   *  хранителя: половину гостя приносит его стол, и требовать её здесь значило
   *  бы требовать чужого. То же правило, что и на сервере. */
  let etudeReady = $derived(
    !wallUnderBody &&
      (etudeSide === "deck" ? benchSetup.keeperBoard.length > 0 : benchReady),
  );

  /** Карта, названная расстановкой, но снятая с полки: `benchable` её больше
   *  не предлагает, и без этой проверки она пропала бы из выпадающего списка
   *  молча, а отказ пришёл бы с сервера при сохранении. */
  const gone = (slug: string) =>
    !!slug && !benchable.some((c) => c.slug === slug);

  /** Все снятые карты, названные тем, что сейчас на столе. */
  let benchGone = $derived([
    ...new Set(
      [
        ...Object.values(benchBoard),
        ...benchHands.player,
        ...benchHands.keeper,
      ].filter(gone),
    ),
  ]);

  /** Разложить сохранённый этюд на столе. Журнал при этом сбрасывается:
   *  разыгранная партия принадлежала прежней расстановке. */
  function openEtude(challenge: BattleChallenge | null) {
    etudeId = challenge?.id ?? null;
    etudeTitleRu = challenge?.titleRu ?? "";
    etudeTitleUk = challenge?.titleUk ?? "";
    etudeTitleEs = challenge?.titleEs ?? "";
    etudeTitleDe = challenge?.titleDe ?? "";
    etudeTitleIt = challenge?.titleIt ?? "";
    etudeTitleEn = challenge?.titleEn ?? "";
    etudeNoteRu = challenge?.noteRu ?? "";
    etudeNoteUk = challenge?.noteUk ?? "";
    etudeNoteEs = challenge?.noteEs ?? "";
    etudeNoteDe = challenge?.noteDe ?? "";
    etudeNoteIt = challenge?.noteIt ?? "";
    etudeNoteEn = challenge?.noteEn ?? "";
    etudeDepth = challenge?.botDepth ?? 1;
    etudeReward = challenge?.rewardDust ?? 0;
    etudeFinish = challenge?.rewardFinishDust ?? 0;
    etudeStatus = challenge?.status ?? "draft";
    etudeSide = challenge?.playerSide ?? "scripted";
    // Своё или дом — читается по наличию, а не по совпадению чисел: этюд,
    // сказавший «как дома», и этюд, промолчавший, — разные вещи.
    const kept = challenge?.setup.rules ?? null;
    etudeOwnRules = !!kept;
    etudeRules = { ...HOUSE_RULES, ...(kept ?? {}) };

    benchJournal = [];
    bench = null;
    benchComplaint = null;
    benchField = { ...(challenge?.setup.field ?? DEFAULT_FIELD) };
    benchBackground = challenge?.setup.background ?? null;
    probe = null;
    if (!challenge) {
      benchBoard = {};
      benchTerrain = {};
      benchHands = { player: [], keeper: [] };
      etudeSaved = null;
      return;
    }
    const ground: Record<string, BattleGround> = {};
    for (const t of challenge.setup.terrain ?? []) {
      ground[`${t.cell.x},${t.cell.y}`] = t.ground;
    }
    benchTerrain = ground;
    const board: Record<string, string> = {};
    for (const p of [
      ...challenge.setup.keeperBoard,
      ...challenge.setup.playerBoard,
    ]) {
      board[`${p.x},${p.y}`] = p.card;
    }
    benchBoard = board;
    benchHands = {
      player: [...challenge.setup.playerHand],
      keeper: [...challenge.setup.keeperHand],
    };
    etudeSaved = canonical(etudeRequest());
  }

  // ── Этюд целиком: что записано и что на столе ───────────────────────────
  //
  // Один запрос на сохранение и на признак «не сохранено». Прежде признак
  // считал стол поля сам — по доске, земле и названию, — и правило, рука или
  // записка, поменянные на том же экране, кнопку сохранения не будили.

  function etudeRequest() {
    return {
      titleEn: etudeTitleEn.trim(),
      titleRu: etudeTitleRu.trim(),
      titleUk: etudeTitleUk.trim(),
      titleEs: etudeTitleEs.trim(),
      titleDe: etudeTitleDe.trim(),
      titleIt: etudeTitleIt.trim(),
      noteEn: etudeNoteEn.trim() || null,
      noteRu: etudeNoteRu.trim() || null,
      noteUk: etudeNoteUk.trim() || null,
      noteEs: etudeNoteEs.trim() || null,
      noteDe: etudeNoteDe.trim() || null,
      noteIt: etudeNoteIt.trim() || null,
      setup: benchSetup,
      botDepth: etudeDepth,
      rewardDust: etudeReward,
      rewardFinishDust: etudeFinish,
      playerSide: etudeSide,
      status: etudeStatus,
    };
  }

  /** Запись без порядка: доска и земля — множества клеток, и одна и та же
   *  расстановка, набранная в другом порядке, — не правка. */
  function canonical(value: unknown): string {
    const byCell = (a: { x?: number; y?: number; cell?: { x: number; y: number } }) => {
      const at = a.cell ?? a;
      return (at.y ?? 0) * 100 + (at.x ?? 0);
    };
    return JSON.stringify(value, (key, v) =>
      (key === "playerBoard" || key === "keeperBoard" || key === "terrain") && Array.isArray(v)
        ? [...v].sort((a, b) => byCell(a) - byCell(b))
        : v,
    );
  }

  /** Записанный этюд в том же виде; `null` — этюд ещё не записан. */
  let etudeSaved = $state<string | null>(null);
  let etudeChanged = $derived(etudeSaved === null || canonical(etudeRequest()) !== etudeSaved);

  // ── Штурм: город, его предупреждения, проверка ботами ───────────────────

  let benchHasStructures = $derived(
    Object.values(benchBoard).some(
      (slug) => cards.find((c) => c.slug === slug)?.kind === "structure",
    ),
  );
  let siegeWarns = $derived(siegeWarnings(benchHasStructures, etudeOwnRules, etudeRules));

  /** Заложить город одним нажатием: снаряжение (заводится заново, если его
   *  удалили), поле 4 × 5, стены, ров, укрытие, башня, таран и правила
   *  штурма. Всё остальное на доске остаётся на местах. */
  async function makeCity() {
    try {
      const missing = siegeGearRequests().filter(
        (r) => !cards.some((c) => c.slug === r.slug),
      );
      for (const request of missing) await api.adminSaveBattleCard(request);
      if (missing.length) {
        await loadCards();
        flash($t("adminBattlesCityGearMade"));
      }
    } catch (e) {
      flash(refusalWord(e), 6000);
      return;
    }
    if (benchField.width !== CITY_FIELD.width || benchField.depth !== CITY_FIELD.depth) {
      resizeField({ ...CITY_FIELD });
    }
    const city = cityLayout(benchField, benchBoard, benchTerrain);
    benchBoard = city.board;
    benchTerrain = city.terrain;
    etudeOwnRules = true;
    etudeRules = siegeRules(etudeRules);
    etudeSide = "scripted";
    flash(
      city.displaced
        ? `${$t("adminBattlesCityMade")} ${$t("adminBattlesCityDisplaced")}: ${city.displaced}`
        : $t("adminBattlesCityMade"),
      6000,
    );
  }

  function fixSiege(warning: SiegeWarning) {
    etudeOwnRules = true;
    etudeRules =
      warning === "idleToll"
        ? { ...etudeRules, idleToll: 0 }
        : { ...etudeRules, keeperHoldsOnTime: true };
  }

  /** Проверка ботами: итог и та расстановка, на которой он получен. */
  let probe = $state<{ key: string; report: BattleProbeReport | null; failed: boolean } | null>(
    null,
  );
  let probeTimer: ReturnType<typeof setTimeout> | undefined;
  let probeStale = $derived(!!probe && probe.key !== canonical(benchSetup));
  let probeSays = $derived(probe?.report ? probeVerdict(probe.report) : null);
  onDestroy(() => clearTimeout(probeTimer));

  async function runProbe() {
    clearTimeout(probeTimer);
    const key = canonical(benchSetup);
    probe = { key, report: null, failed: false };
    try {
      const { id } = await api.adminStartBattleProbe(benchSetup, etudeDepth);
      const ask = () => {
        probeTimer = setTimeout(async () => {
          if (probe?.key !== key) return;
          try {
            const state = await api.adminReadBattleProbe(id);
            if (probe?.key !== key) return;
            if (state.state === "done") probe = { key, report: state.report, failed: false };
            else ask();
          } catch {
            probe = { key, report: null, failed: true };
          }
        }, 3000);
      };
      ask();
    } catch {
      probe = { key, report: null, failed: true };
    }
  }

  /** Отметка на карте прямо со стола поля: «стреляет», «строение». Пишется
   *  тем же запросом, что и форма карты (`cardBody`), — второй способ
   *  собрать карту однажды записал бы не ту карту. */
  async function markCard(card: BattleCardDto, patch: Partial<BattleCardDto>) {
    try {
      const body = cardBody({
        ...card,
        traits: (card.traits ?? []).map((t) => ({ ...t })),
        ...patch,
      });
      await api.adminSaveBattleCard(body, card.id);
      await loadCards();
      flash($t("adminBattlesCardMarkSaved"));
    } catch (e) {
      flash(refusalWord(e), 6000);
    }
  }

  async function saveEtude() {
    if (!etudeTitleRu.trim() && !etudeTitleEn.trim()) {
      flash($t("adminBattlesEtudeNeedsTitle"), 6000);
      return;
    }
    saving = true;
    try {
      // Расстановку даёт стол, а не отдельная копия: второй источник правды
      // разошёлся бы с тем, что хранитель только что разыграл.
      const request = etudeRequest();
      const saved = await api.adminSaveBattleChallenge(request, etudeId ?? undefined);
      challenges = await api.adminListBattleChallenges();
      etudeId = saved.id;
      etudeSaved = canonical(request);
      flash($t("adminBattlesEtudeSaved"));
    } catch (e) {
      flash(String(e), 6000);
    } finally {
      saving = false;
    }
  }

  async function removeEtude() {
    if (!etudeId || !confirm($t("adminBattlesEtudeDeleteConfirm"))) return;
    try {
      await api.adminDeleteBattleChallenge(etudeId);
      challenges = await api.adminListBattleChallenges();
      openEtude(null);
      flash($t("adminBattlesEtudeDeleted"));
    } catch (e) {
      flash(String(e), 6000);
    }
  }

  // ── Порядок полки этюдов ────────────────────────────────────────────────
  //
  // Своё состояние перетаскивания, а не общее с полкой карт: две полки видны
  // в разных вкладках, но одна пара переменных на обе — это перетаскивание,
  // которое помнит чужой список.
  let etudeDragFrom = $state<number | null>(null);
  let etudeDragOver = $state<number | null>(null);
  let etudeOrderTimer: ReturnType<typeof setTimeout> | null = null;

  function onEtudeDrop(to: number) {
    const from = etudeDragFrom;
    etudeDragFrom = null;
    etudeDragOver = null;
    if (from == null || from === to) return;
    const next = [...challenges];
    const [moved] = next.splice(from, 1);
    next.splice(to, 0, moved);
    challenges = next;
    // Придержано на удар: три перетащенных подряд этюда — это одна полка, а не
    // три. Тот же приём и то же число, что у полки карт.
    if (etudeOrderTimer) clearTimeout(etudeOrderTimer);
    etudeOrderTimer = setTimeout(async () => {
      try {
        await api.adminReorderBattleChallenges(challenges.map((c) => c.id));
        flash($t("adminBattlesReordered"));
      } catch (e) {
        flash(String(e), 6000);
        challenges = await api.adminListBattleChallenges();
      }
    }, REORDER_MS);
  }

  // ── Из рук ──────────────────────────────────────────────────────────────
  //
  // Корм не оседает сам, как пыль: его даёт хранитель за настоящее —
  // состоявшийся показ, опубликованное впечатление, заказ работы. Поэтому
  // здесь нет ни ставки, ни правила: есть человек, число и записка.
  //
  // Записка обязательна и на сервере тоже. Корм без неё был бы просто выросшим
  // счётчиком — ровно тем, от чего эта комната отказывается.

  let guestQuery = $state("");
  let guests = $state<AdminUserListItem[]>([]);
  let guestChosen = $state<AdminUserListItem | null>(null);
  let grantCoin = $state<"feed" | "dust">("feed");
  let grantAmount = $state(1);
  let grantNote = $state("");
  let granting = $state(false);
  /**
   * Ключ ЭТОЙ выдачи — чеканится на открытие формы и заново после каждой
   * состоявшейся. Отсюда, а не с сервера: сервер, чеканящий ключ сам, сделал
   * бы двойной щелчок второй выдачей, а ключ из содержимого слил бы два
   * состоявшихся показа одному гостю в один.
   */
  let grantKey = $state(crypto.randomUUID());

  /** Что у выбранного гостя сейчас — ровно то, что видит он сам. Без этого
   *  проверять нечего: не видно ни что выдалось, ни что уже было. */
  let guestHas = $state<BattleMe | null>(null);
  let giveLevel = $state(1);
  let giving = $state(false);

  async function readGuest() {
    if (!guestChosen) {
      guestHas = null;
      return;
    }
    try {
      guestHas = await api.adminReadBattleGuest(guestChosen.id);
    } catch (e) {
      guestHas = null;
      flash(String(e), 6000);
    }
  }

  async function chooseGuest(guest: AdminUserListItem) {
    guestChosen = guest;
    await readGuest();
  }

  async function giveAllCards() {
    if (!guestChosen || giving) return;
    giving = true;
    try {
      const res = await api.adminGiveBattleCards({
        userId: guestChosen.id,
        all: true,
        level: giveLevel,
      });
      await readGuest();
      flash(`${$t("adminBattlesGiveDone")} ${res.touched}`);
    } catch (e) {
      flash(String(e), 6000);
    } finally {
      giving = false;
    }
  }

  async function takeAllCards() {
    if (!guestChosen || giving) return;
    if (!confirm($t("adminBattlesTakeConfirm"))) return;
    giving = true;
    try {
      const res = await api.adminRevokeBattleCards({
        userId: guestChosen.id,
        all: true,
      });
      await readGuest();
      flash(`${$t("adminBattlesTakeDone")} ${res.touched}`);
    } catch (e) {
      flash(String(e), 6000);
    } finally {
      giving = false;
    }
  }

  /** Обнулить монету. Строка книги со знаком минус, а не удаление строк:
   *  книга неизменяема, и ошибка — да и сброс — правятся обратной строкой. */
  async function zeroCoin(coin: "dust" | "feed") {
    if (!guestChosen || !guestHas) return;
    const has = coin === "dust" ? guestHas.dust : guestHas.feed;
    if (has === 0) return;
    try {
      await api.adminGrantBattleCoin({
        userId: guestChosen.id,
        currency: coin,
        amount: -has,
        note: $t("adminBattlesZeroNote"),
        idemKey: crypto.randomUUID(),
      });
      await readGuest();
      flash($t("adminBattlesZeroDone"));
    } catch (e) {
      flash(String(e), 6000);
    }
  }

  let grantReady = $derived(
    !!guestChosen && grantAmount !== 0 && grantNote.trim().length > 0,
  );

  async function findGuests() {
    try {
      const page = await api.adminListUsers({
        search: guestQuery.trim(),
        perPage: 20,
      });
      guests = page.items;
    } catch (e) {
      flash(String(e), 6000);
    }
  }

  async function giveByHand() {
    if (!guestChosen || !grantReady || granting) return;
    granting = true;
    try {
      const res = await api.adminGrantBattleCoin({
        userId: guestChosen.id,
        currency: grantCoin,
        amount: grantAmount,
        note: grantNote.trim(),
        idemKey: grantKey,
      });
      // Новый ключ — только после состоявшейся выдачи: пока она не прошла,
      // повтор тем же ключом безвреден и это ровно то, что нужно.
      grantKey = crypto.randomUUID();
      grantNote = "";
      await readGuest();
      flash(
        res.grantedNow
          ? `${$t("adminBattlesHandGiven")} ${res.balance}`
          : $t("adminBattlesHandAlready"),
      );
    } catch (e) {
      flash(String(e), 6000);
    } finally {
      granting = false;
    }
  }

  const etudeTitleOf = (c: BattleChallenge) => localized(c, "title", $lang);



  let visible = $derived(
    cards.filter(
      (c) =>
        (!listRace ||
          (listRace === "none" ? !c.raceId : c.raceId === listRace)) &&
        (!listQuery.trim() ||
          `${c.titleRu} ${c.titleEn} ${c.titleUk ?? ""} ${c.titleEs ?? ""} ${c.titleDe ?? ""} ${c.titleIt ?? ""} ${c.figurineName ?? ""}`
            .toLowerCase()
            .includes(listQuery.trim().toLowerCase())),
    ),
  );
  /** Перетаскивание имеет смысл только на полном списке: в отобранном у места
   *  нет одного значения. */
  let listFiltered = $derived(!!listQuery.trim() || !!listRace);
  let cardsWithoutRace = $derived(cards.filter((c) => !c.raceId).length);

  /** The "Work" picker's own filter — the collection is flat and alphabetical
   *  by nothing in particular, so past thirty or so entries scrolling to find
   *  one beats typing its name. The card's already-chosen work stays in the
   *  list even against a query that would otherwise hide it, so picking one
   *  and then narrowing the filter never makes the selection vanish. */
  let workQuery = $state("");
  let visibleFigurines = $derived(
    workQuery.trim()
      ? figurines.filter(
          (f) =>
            f.id === draft.figurineId ||
            f.name.toLowerCase().includes(workQuery.trim().toLowerCase()),
        )
      : figurines,
  );

  /** A figurine already wearing a card, spotted before the save round-trip
   *  reports it back as a `UNIQUE figurine_id` conflict — `battle_cards` allows
   *  exactly one card per work. */
  let workTaken = $derived(
    !!draft.figurineId &&
      cards.some(
        (c) => c.figurineId === draft.figurineId && c.id !== selectedId,
      ),
  );

  /** Where the picture sits in the frame, read out of the card's own JSON —
   *  the same shape the on-card drag writes, kept here only as the
   *  keyboard-reachable fallback a pointer drag cannot be. */
  let focal = $derived(parseFocal(draft.artFocal));
  function setFocal(patch: Partial<{ x: number; y: number; zoom: number }>) {
    draft.artFocal = JSON.stringify({ ...focal, ...patch });
  }

  /** The card's own picture wins; absent one, it borrows the linked work's
   *  face — the same choice the server makes in `battle_card_dto`. Kept live
   *  here so picking a different work updates the card immediately, the way
   *  it will once saved. */
  $effect(() => {
    const fig = figurines.find((f) => f.id === draft.figurineId) ?? null;
    if (!draft.artUrlOverride) {
      draft.artUrl = fig?.faceImageLargeUrl || fig?.faceImageUrl || null;
    }
  });

  /** Which real card `frameSample` below currently stands in for — a plain
   *  key, read from as little as the choice actually depends on (the open
   *  draft's presence, the rank, which card of it exists), so it changes
   *  only when the SUBJECT changes, never on every field of it. */
  type FrameSampleKey =
    | { kind: "draft" }
    | { kind: "card"; id: string }
    | { kind: "blank"; tier: number };
  let frameSampleKey = $derived.by((): FrameSampleKey => {
    if (draft.titleRu || draft.titleEn || draft.titleUk)
      return { kind: "draft" };
    const tier = frames[frameIndex]?.tier ?? 1;
    const real = cards.find((c) => c.tier === tier);
    return real ? { kind: "card", id: real.id } : { kind: "blank", tier };
  });

  /** The card the frames / face views dress: the one being written, else any
   *  real card of that rank, else a stand-in — so the sliders always have a
   *  subject. Race and card dresses are stripped: this desk edits the RANK,
   *  and a sample that wore another look would show a roster the sidebar is
   *  not editing. */
  function buildFrameSample(): BattleCardDto {
    const tier = frames[frameIndex]?.tier ?? 1;
    const raw =
      draft.titleRu || draft.titleEn || draft.titleUk
        ? { ...draft, tier }
        : (cards.find((c) => c.tier === tier) ?? {
            ...emptyBattleCard(),
            tier,
            titleEn: "The Keeper of the Key",
            titleRu: "Хранительница Ключа",
            titleUk: "Охоронниця Ключа",
            titleEs: "La Guardiana de la Llave",
            titleDe: "Die Hüterin des Schlüssels",
            titleIt: "La Custode della Chiave",
            effectUk:
              "Вир Душі: кожне третє закляття створює копію ефекту.",
            effectEs: "Torbellino del Alma: cada tercer hechizo crea una copia de su efecto.",
            effectDe: "Seelenwirbel: Jeder dritte Zauber erzeugt eine Kopie seiner Wirkung.",
            effectIt: "Vortice dell’Anima: ogni terzo incantesimo crea una copia del suo effetto.",
            effectRu:
              "Вихрь Души: каждое третье заклинание создаёт копию эффекта.",
            effectEn:
              "Wind of Soul: every third spell makes a copy of its effect.",
            cost: 5,
            power: 10,
          });
    return { ...raw, frameOverride: null, raceLevelFrames: null };
  }

  /** `$state`, not `$derived`: a drag on the stand's card writes straight
   *  into `frameSample.artFocal` (the same way it writes into `draft`'s in
   *  the card editor), and a `$derived` would both ignore that write for
   *  reactivity and throw it away outright the next time anything it reads
   *  changed. Rebuilt only when `frameSampleKey` says the SUBJECT changed —
   *  never by the drag itself, or every pointer-move would replace the very
   *  object the drag is writing into. */
  let frameSample = $state<BattleCardDto>(buildFrameSample());
  $effect(() => {
    frameSampleKey;
    frameSample = buildFrameSample();
  });

  /** The copy above exists only to hide a card's own frame override from a
   *  preview meant to show the rank's shared design — it must not also
   *  swallow the one field on it that genuinely belongs to a card. So a
   *  drag on the stand is carried back to whichever real card it stands
   *  for, the same way the card editor's own drag reaches `draft`. */
  $effect(() => {
    const focal = frameSample.artFocal;
    const key = frameSampleKey;
    if (key.kind === "draft") {
      if (draft.artFocal !== focal) draft.artFocal = focal;
    } else if (key.kind === "card") {
      const real = cards.find((c) => c.id === key.id);
      if (real && real.artFocal !== focal) real.artFocal = focal;
    }
  });

  /** The race dictionary's own sample, so the icon can be judged on a card
   *  rather than as a bare thumbnail — the same reasoning the frames view
   *  already follows for its own sample. */
  let raceSample = $derived<BattleCardDto>({
    ...emptyBattleCard(),
    tier: 3,
    titleEn: "The Keeper of the Key",
    titleRu: "Хранительница Ключа",
    titleUk: "Охоронниця Ключа",
    titleEs: "La Guardiana de la Llave",
    titleDe: "Die Hüterin des Schlüssels",
    titleIt: "La Custode della Chiave",
    effectEn: "A sample card, to see the icon in place.",
    effectRu: "Пример карты — чтобы увидеть иконку на месте.",
    effectUk: "Приклад карти — щоб побачити іконку на місці.",
    effectEs: "Carta de ejemplo, para ver el icono en su sitio.",
    effectDe: "Beispielkarte, um das Symbol an seinem Platz zu sehen.",
    effectIt: "Carta di esempio, per vedere l’icona al suo posto.",
    raceNameEn: raceNameEn || raceNameRu ? raceNameEn || raceNameRu : null,
    raceNameRu: raceNameRu || raceNameEn ? raceNameRu || raceNameEn : null,
    raceNameUk: raceNameUk || null,
    raceNameEs: raceNameEs || null,
    raceNameDe: raceNameDe || null,
    raceNameIt: raceNameIt || null,
    raceIconUrl: raceIconUrl.trim() || null,
    raceLevelFrames: raceLevelFrames.some((f) => f)
      ? JSON.stringify(raceLevelFrames)
      : null,
  });




  // ── Со склада ───────────────────────────────────────────────────────────
  //
  // Каждый из шести слотов `sliced` умеет две вещи: принять новый файл и взять
  // уже нарезанную деталь. Второе — обычный путь: детали приходят листами, и
  // перезаливать по одной то, что уже лежит на складе, значит плодить копии
  // одного и того же файла.
  let picker = $state<{
    role: BattleAssetRole;
    apply: (url: string) => void;
  } | null>(null);

  function fromStore(role: BattleAssetRole, apply: (url: string) => void) {
    picker = { role, apply };
  }

  // Шесть почти одинаковых загрузчиков стояли здесь, пока слоты были шестью
  // открытыми блоками. Блок теперь один — у детали, что в руке, — и загрузчик
  // тоже один: `uploadPiece` ниже.








  /* ── Опись ──────────────────────────────────────────────────────────────
     Что печатается на карте. Живёт в раме и правится здесь, а не отдельной
     вкладкой: рама и есть внешний вид карты, она уже ездит по цепочке чин →
     уровень расы → карта, уже кладётся в ящик нарядов и уже под отменой. */

  /** Строки описи открытой рамы. Живой объект, а не копия: галочки и выбор
   *  полосы пишут прямо в него, и «не сохранено» загорается само. */
  let sheet = $derived(frames[frameIndex]?.sheet ?? []);

  /** Подписи. `SheetSlot` закрыт, поэтому таблица полная и новая строка в
   *  доме не соберётся без своего слова. */
  const SHEET_SLOT_KEY: Record<SheetSlot, TranslationKey> = {
    raceIcon: "adminBattlesRosterRaceIcon",
    race: "adminBattlesRosterRace",
    kind: "adminBattlesRosterKind",
    channel: "adminBattlesRosterChannel",
    pips: "adminBattlesRosterPips",
    title: "adminBattlesRosterTitle",
    rank: "adminBattlesRosterRank",
    traits: "adminBattlesRosterTraits",
    effect: "adminBattlesRosterEffect",
    lore: "adminBattlesRosterLore",
    health: "battlesHealthLabel",
    mana: "battlesManaLabel",
    armor: "battleStatArmour",
    ward: "battleStatWard",
    reach: "battleStatReach",
    step: "battleStatStep",
    mend: "battleStatMend",
    stats: "adminBattlesRosterStats",
    cost: "adminBattlesRosterCost",
    power: "adminBattlesRosterPower",
    healthMark: "adminBattlesRosterHealthMark",
    new: "adminBattlesRosterNew",
    costWord: "adminBattlesRosterCostWord",
    powerWord: "adminBattlesRosterPowerWord",
  };

  const SHEET_SHOW_KEY: Record<SheetShow, TranslationKey> = {
    never: "adminBattlesRosterNever",
    large: "adminBattlesRosterLarge",
    always: "adminBattlesRosterAlways",
    cell: "adminBattlesRosterCell",
    cellOnly: "adminBattlesRosterCellOnly",
  };

  const SHEET_SHOW_SHORT: Record<SheetShow, TranslationKey> = {
    never: "adminBattlesRosterNeverShort",
    large: "adminBattlesRosterLargeShort",
    always: "adminBattlesRosterAlwaysShort",
    cell: "adminBattlesRosterCellShort",
    cellOnly: "adminBattlesRosterCellOnlyShort",
  };

  const SHEET_BAND_KEY: Record<SheetBand, TranslationKey> = {
    head: "adminBattlesRosterBandHead",
    props: "adminBattlesRosterBandProps",
    foot: "adminBattlesRosterBandFoot",
    over: "adminBattlesRosterBandOver",
  };

  /** Какая строка описи в руке. Одна на два входа — на карту и на список
   *  сбоку, — потому что берут её и там и там, а несут одну. */
  let rowHeld = $state<SheetSlot | null>(null);
  /**
   * Куда она сядет, если отпустить в списке.
   *
   * Названо соседом, а не номером: номер в полосе считается БЕЗ взятой строки,
   * и держать его в состоянии значило бы пересчитывать его на каждое движение
   * мыши — с той же ошибкой на единицу, которую он и заводит. `before: null` —
   * в конец полосы.
   */
  let rowOver = $state<{ band: SheetBand; before: SheetSlot | null } | null>(null);

  /** Строки одной полосы, в порядке описи. */
  function bandRows(band: SheetBand): SheetRow[] {
    return sheet.filter((row) => row.band === band);
  }

  /** Одна пересадка на оба входа. Стол не переставляет строки сам — он зовёт
   *  `moveSheetRow`, ту же, которой отвечает карта. */
  function moveRow(slot: SheetSlot, band: SheetBand, before: SheetSlot | null) {
    if (!frames[frameIndex]) return;
    mark();
    frames[frameIndex].sheet = moveSheetRow(frames[frameIndex].sheet, slot, band, before);
  }

  /** Переставить строку описи стрелками — то же, что мышью, но точно. */
  /** Куда метит рука в списке. Полоса, в которой строке стоять нельзя, не
   *  берётся вовсе — метка просто не появляется. */
  function aimRowList(band: SheetBand, before: SheetSlot | null) {
    if (!rowHeld || !SHEET_SLOT_BANDS[rowHeld].includes(band)) {
      rowOver = null;
      return;
    }
    rowOver = { band, before };
  }

  /** Строку отпустили в списке. */
  function dropRowList() {
    const held = rowHeld;
    const aim = rowOver;
    rowHeld = null;
    rowOver = null;
    if (!held || !aim) return;
    moveRow(held, aim.band, aim.before);
  }

  /** Сосед, перед которым сядет строка, если отпустить над этой. Верхняя
   *  половина — перед ней, нижняя — перед следующей, а взятая пропускается:
   *  «перед самой собой» не место. */
  function seatBy(band: SheetBand, over: SheetSlot, event: DragEvent): SheetSlot | null {
    const box = (event.currentTarget as HTMLElement).getBoundingClientRect();
    const below = event.clientY > box.top + box.height / 2;
    const list = bandRows(band).filter((one) => one.slot !== rowHeld);
    const at = list.findIndex((one) => one.slot === over);
    if (at < 0) return below ? null : (list[0]?.slot ?? null);
    const seat = below ? at + 1 : at;
    return list[seat]?.slot ?? null;
  }

  function resheet(slot: SheetSlot, by: -1 | 1) {
    const row = sheet.find((one) => one.slot === slot);
    if (!row) return;
    const all = bandRows(row.band);
    const here = all.findIndex((one) => one.slot === slot);
    if (here < 0) return;
    if (by < 0 ? here === 0 : here === all.length - 1) return;
    // По списку БЕЗ взятой строки: она вынимается первой, и «на одну ниже» —
    // это перед той, что стоит через одну, а не перед соседкой.
    const rest = all.filter((one) => one.slot !== slot);
    moveRow(slot, row.band, rest[by < 0 ? here - 1 : here + 1]?.slot ?? null);
  }

  function resetSheet() {
    if (!frames[frameIndex]) return;
    mark();
    frames[frameIndex].sheet = defaultSheet();
  }

  /* ── Сторож переполнения ────────────────────────────────────────────────
     Написать на карту больше, чем держит окно, можно молча: полоса свойств не
     выливается, а прокручивается, и лишнее просто пропадает — полосы прокрутки
     на карте никто не видит и не ищет. Карт десятки, руками их не перебрать,
     поэтому мерит не глаз, а сама карта. */

  /** На сколько не влезло у карты, которая открыта на столе. */
  let draftFit = $state(0);

  /**
   * Стенд «Лица карты»: одна и та же карта в трёх величинах разом.
   *
   * Ширины берутся из `CARD_WIDTHS` — одного списка на весь дом, — а не
   * выписываются здесь заново: стол резчика ставит карту на те же три, и два
   * списка разошлись бы на первом же подправленном числе. Первая величина
   * рабочая: за неё тянут строки, остальные две стоят свидетелями, и без них
   * ступень «только крупно» на столе не видна вообще.
   */
  const FACE_LABEL: Record<number, TranslationKey> = {
    400: "adminBattlesFitSheet",
    261: "adminBattlesFitShelf",
    140: "adminBattlesFitCell",
  };
  const FACE_SIZES = CARD_WIDTHS.map((px) => ({ px, label: FACE_LABEL[px] }));

  /**
   * Ширины, на которых меряют. Клетки боя здесь нет нарочно: уже́ 160 px полоса
   * свойств перестаёт быть коробкой с прокруткой (`overflow: visible`), там
   * переполниться нечему, и лишняя треть работы ничего бы не сказала.
   */
  const FIT_WIDTHS: { px: number; label: TranslationKey }[] = [
    { px: 261, label: "adminBattlesFitShelf" },
    { px: 400, label: "adminBattlesFitSheet" },
  ];

  /** Идёт ли замер. Пока идёт — на столе стоит невидимая стопка настоящих
   *  карт: считать переполнение иначе, чем это делает комната, значит завести
   *  вторую правду о том, что влезает. */
  let fitProbe = $state(false);
  let fitOver = $state<Record<string, Record<number, number>>>({});

  function noteFit(id: string, width: number, over: number) {
    const was = fitOver[id]?.[width] ?? 0;
    if (was === over) return;
    fitOver = { ...fitOver, [id]: { ...(fitOver[id] ?? {}), [width]: over } };
  }

  let fitTrouble = $derived(
    cards
      .map((card) => ({
        card,
        where: FIT_WIDTHS.filter(({ px }) => (fitOver[card.id]?.[px] ?? 0) > 0),
      }))
      .filter((row) => row.where.length > 0),
  );

  /**
   * Кто на самом деле носит открытый чин.
   *
   * Стол рамок правит чин, а гость видит КАРТУ — и между ними стоит цепочка
   * нарядов: карта может носить свою картинку, раса — свою на каждом уровне.
   * Без этой полки хранитель красит бумагу вслепую и не знает, что чин, над
   * которым он сидит, не виден ни на одной карте полки.
   */
  let rankWorn = $derived.by(() => {
    const tier = frames[frameIndex]?.tier ?? 1;
    const mine = cards.filter((one) => clampTier(one.tier) === tier);
    const own: BattleCardDto[] = [];
    const byRace: BattleCardDto[] = [];
    const plain: BattleCardDto[] = [];
    for (const one of mine) {
      // Свой наряд карты перекрывает чин ВСЕГДА; наряд расы — только на тех
      // уровнях, которые она одела, поэтому это разные списки, а не один.
      if (parseFrameOverride(one.frameOverride)) own.push(one);
      else if (parseLevelFrames(one.raceLevelFrames).some(Boolean)) byRace.push(one);
      else plain.push(one);
    }
    return { mine, own, byRace, plain };
  });

  /** Открыть карту с любой вкладки: полка нарядов — не список имён, а дверь. */
  function jumpToCard(card: BattleCardDto) {
    openCard(card);
    view = "cards";
  }

  /** Наряд этой карты принёс картинку рамы, но не принёс окна. */
  let draftDressBlind = $derived(
    dressWindowMissing(parseFrameOverride(draft.frameOverride)),
  );

  /** Готовая иллюстрация: фотография сидит на своей бумаге, а не в вырезе
   *  резьбы, и потому вправе стать меньше окна — ползунок увеличения ниже
   *  спрашивает именно эту раму, а не рамы вообще. */
  let draftFreeform = $derived(
    isFreeform(frameForCard(draft, frames, previewLevel)),
  );

  // ── Свой наряд карты, живым объектом ──────────────────────────────────────
  //
  // На карте наряд лежит строкой (`frameOverride`), а ручки на ней — значки,
  // метки, окно — правят ОБЪЕКТ. Объект живёт здесь и сам переписывается в
  // строку при всякой правке; строка, сменившаяся снаружи (открыли другую
  // карту, надели пресет, сняли наряд), заново разбирается в объект. Сверка по
  // последней записанной строке не даёт им гонять друг друга по кругу.
  //
  // Без этого ручки на листе писали в РАНГ — то есть двигали значок у всех
  // карт этого ранга, — а сохранение карты этого не сохраняло.

  let cardDress = $state<FrameOverride | null>(null);
  let cardDressRaw = "";

  $effect.pre(() => {
    const raw = draft.frameOverride ?? "";
    if (raw === cardDressRaw) return;
    cardDressRaw = raw;
    cardDress = parseFrameOverride(raw);
  });

  $effect(() => {
    if (!cardDress) return;
    const raw = JSON.stringify(cardDress);
    if (raw === cardDressRaw) return;
    cardDressRaw = raw;
    draft.frameOverride = raw;
  });

  /** Карта носит готовую картинку целиком (§ 9.10). */
  let draftBaked = $derived(isBaked(frameForCard(draft, frames, previewLevel)));

  let readyBusy = $state(false);

  /**
   * Загрузить готовую картинку карты. Первая загрузка надевает наряд «Готовой
   * карты», повторная меняет только картинку: места надписей на
   * перерисованной картинке остаются теми же.
   */
  async function uploadReadyCard() {
    const before = parseFrameOverride(draft.frameOverride);
    // Чужой наряд (своя рамка, пресет) молча уступить место не может: в нём
    // могла быть работа. Спрашивается до выбора файла, а не после загрузки.
    if (before && !(before.frameMode === "freeform" && before.artBaked)) {
      if (!confirm($t("adminBattlesReadyReplaceDress"))) return;
    }
    const file = await pickImageFile();
    if (!file) return;
    readyBusy = true;
    try {
      // Чернила — по самой картинке, пока файл ещё в руках: из файла читать
      // проще и вернее, чем из адреса, которому ещё предстоит загрузиться.
      const [art, inkAt] = await Promise.all([
        api.adminUploadBattleFrameArt(file),
        pictureInks(file),
      ]);
      const ink = frameFor(draft.tier, frames).ink;
      draft.frameOverride = JSON.stringify(readyCardDress(art.url, before, ink, inkAt));
      readyImage = { url: art.url, width: art.width, height: art.height };
    } catch (e) {
      flash(String(e), 6000);
    } finally {
      readyBusy = false;
    }
  }

  /** Перекрасить слова и числа под картинку — по тем местам, где они стоят
   *  сейчас. Для карты, расставленной до подбора, и после большого сдвига. */
  async function inkReadyCard() {
    const url = cardDress?.frameImage?.trim();
    if (!cardDress || !url) return;
    readyBusy = true;
    try {
      const inkAt = await pictureInks(url);
      if (!inkAt) {
        flash($t("adminBattlesReadyInkFailed"), 6000);
        return;
      }
      inkByPicture(cardDress, inkAt);
    } finally {
      readyBusy = false;
    }
  }

  /** Чья панель открыта на карте — метки или значка. Список в «Готовой
   *  карте» открывает её отсюда, чтобы метку не искать на картинке. */
  let readyHeld = $state<FreeSlot | null>(null);

  function openReadyMark(slot: FreeSlot) {
    if (!readyShown(slot)) setReadyShown(slot, true);
    readyHeld = slot;
  }

  function dropReadyCard() {
    if (!confirm($t("adminBattlesReadyDropConfirm"))) return;
    draft.frameOverride = null;
  }

  /** Размер картинки — чтобы сказать, если она не той формы, что карта. Узнаётся
   *  при загрузке, а для уже надетой — у самой картинки. */
  let readyImage = $state<{ url: string; width: number; height: number } | null>(null);

  $effect(() => {
    const url = draftBaked ? cardDress?.frameImage?.trim() : "";
    if (!url || readyImage?.url === url) return;
    const probe = new Image();
    probe.onload = () => {
      readyImage = { url, width: probe.naturalWidth, height: probe.naturalHeight };
    };
    probe.src = url;
  });

  /** Форма карты, которую она носит, и форма картинки. Разошлись больше чем
   *  на три сотых — картинка будет растянута, и об этом говорят словами. */
  let readyAspect = $derived.by(() => {
    if (!draftBaked || !readyImage || readyImage.url !== cardDress?.frameImage) return null;
    const picture = readyImage.width / readyImage.height;
    const card = cardDress?.aspect || frameForCard(draft, frames).aspect || DEFAULT_ASPECT;
    return {
      picture,
      card,
      off: Math.abs(picture - card) / card > READY_ASPECT_SLACK,
      width: readyImage.width,
      height: readyImage.height,
    };
  });

  /** Видна ли метка — с тем же откатом, каким её рисует карта. */
  function readyShown(slot: FreeSlot): boolean {
    const frame = frameForCard(draft, frames, previewLevel);
    if (isFreeBadge(slot)) return frame.freeMarks?.[slot]?.shown ?? false;
    return freeMarkOf(frame, slot).shown;
  }

  function setReadyShown(slot: FreeSlot, shown: boolean) {
    if (!cardDress) return;
    setFreeMark(cardDress, slot, { shown });
  }

  /** Вернуть надписи и числа на места по умолчанию. Что видно и как
   *  выглядит — остаётся: сбрасывается только место. */
  function readyHome() {
    if (!cardDress) return;
    const home = readyCardDress("", null, "");
    for (const slot of FREE_SLOTS) setFreeMark(cardDress, slot, { x: undefined, y: undefined });
    for (const key of ["costX", "costY", "powerX", "powerY", "healthX", "healthY"] as const) {
      if (home[key] != null) cardDress[key] = home[key];
      else delete cardDress[key];
    }
  }




  /** Какая КОПИЯ детали сейчас в руке — левый верхний угол, а не «угол»
   *  вообще: четыре угла кладут порознь. `id` — именованный слот или id
   *  добавленного украшения: анатомию рамы и завитки хранителя таскает один и
   *  тот же код. Одна на стол, и её же держит карта. */
  let sliceHeld = $state<{ id: string; side: SliceSide } | null>(null);

  // ── Что можно сделать с деталью, не уходя от неё ────────────────────────
  //
  // Раньше всё жило в колонке: чтобы убрать картинку или взять другую со
  // склада, надо было найти нужный блок среди шести. Теперь у взятой детали
  // прямо на карте появляется своя полоска — там, где на неё смотрят.


















  /** Где нажали, в координатах карты. Пусто, когда деталь взяли из списка
   *  сбоку: тогда курсор был не на карте и указывать нечего. */
  let pokedAt = $state<{ x: number; y: number } | null>(null);

  let barPin = $state<{ x: number; y: number } | null>(null);














  // ── Отмена, и знание о несохранённом ────────────────────────────────────
  //
  // Перетаскивание пишет в раму сразу. Без отмены одно движение не по той
  // детали стоит хранителю всех чисел, и трогать становится страшно — а
  // прямое манипулирование живо ровно тем, что пробовать не страшно.

  let history = $state<string[]>([]);
  let ahead = $state<string[]>([]);
  /** Слепок, записанный на сервер последним. Всё, что от него отличается, —
   *  несохранённое, и об этом должно быть видно. */
  let stored = $state("");
  let shot = $derived(JSON.stringify(frames));
  let dirty = $derived(!!stored && shot !== stored);

  /** Снять слепок ПЕРЕД правкой. Зовётся один раз на жест: с карты — в начале
   *  перетаскивания, из колонки — перехватом нажатия и фокуса на всей колонке,
   *  так что ни один орган управления не приходится оборачивать вручную. */
  function mark() {
    const now = JSON.stringify(frames);
    if (history[history.length - 1] === now) return;
    history.push(now);
    if (history.length > 60) history.shift();
    ahead = [];
  }

  function stepBack() {
    const was = history.pop();
    if (!was) return;
    ahead.push(JSON.stringify(frames));
    frames = (JSON.parse(was) as BattleFrame[]).map(completeSlices);
    sliceHeld = null;
  }

  function stepOn() {
    const next = ahead.pop();
    if (!next) return;
    history.push(JSON.stringify(frames));
    frames = (JSON.parse(next) as BattleFrame[]).map(completeSlices);
    sliceHeld = null;
  }





  // ── Свои украшения ──────────────────────────────────────────────────────
  //
  // Шесть слотов — анатомия рамы: два угла картинки и две стороны, названные
  // потому, что платье, надетое на другой ранг, должно значить там то же самое.
  // Украшение — не анатомия, а завиток, которого захотела именно эта рама, и
  // честного постоянного числа таких завитков не бывает. Поэтому список.






  // ── The race dictionary ───────────────────────────────────────────────────

  function openKeyword(keyword: BattleKeyword | null) {
    keywordDraftId = keyword?.id ?? null;
    keywordNameEn = keyword?.nameEn ?? "";
    keywordNameRu = keyword?.nameRu ?? "";
    keywordNameUk = keyword?.nameUk ?? "";
    keywordNameEs = keyword?.nameEs ?? "";
    keywordNameDe = keyword?.nameDe ?? "";
    keywordNameIt = keyword?.nameIt ?? "";
    keywordRulesEn = keyword?.rulesEn ?? "";
    keywordRulesRu = keyword?.rulesRu ?? "";
    keywordRulesUk = keyword?.rulesUk ?? "";
    keywordRulesEs = keyword?.rulesEs ?? "";
    keywordRulesDe = keyword?.rulesDe ?? "";
    keywordRulesIt = keyword?.rulesIt ?? "";
    keywordPoints = keyword?.pointValue ?? null;
  }

  async function saveKeyword() {
    saving = true;
    try {
      await api.adminSaveBattleKeyword(
        {
          nameEn: keywordNameEn.trim(),
          nameRu: keywordNameRu.trim(),
          nameUk: keywordNameUk.trim(),
          nameEs: keywordNameEs.trim(),
          nameDe: keywordNameDe.trim(),
          nameIt: keywordNameIt.trim(),
          rulesEn: keywordRulesEn.trim() || null,
          rulesRu: keywordRulesRu.trim() || null,
          rulesUk: keywordRulesUk.trim() || null,
          rulesEs: keywordRulesEs.trim() || null,
          rulesDe: keywordRulesDe.trim() || null,
          rulesIt: keywordRulesIt.trim() || null,
          pointValue: keywordPoints,
        },
        keywordDraftId ?? undefined,
      );
      keywords = await api.getBattleKeywords();
      openKeyword(null);
      flash($t("adminBattlesSaved"));
    } catch (e) {
      flash(String(e), 6000);
    } finally {
      saving = false;
    }
  }

  async function removeKeyword(keyword: BattleKeyword) {
    if (!confirm($t("adminBattlesKeywordDelete") + "?")) return;
    try {
      await api.adminDeleteBattleKeyword(keyword.id);
      keywords = await api.getBattleKeywords();
      if (keywordDraftId === keyword.id) openKeyword(null);
      flash($t("adminBattlesDeleted"));
    } catch (e) {
      flash(String(e), 6000);
    }
  }

  /** Лист расы целиком, как строка: по ней видно, что правка не сохранена. */
  function raceForm(): string {
    return JSON.stringify([
      raceNameEn, raceNameRu, raceNameUk, raceNameEs, raceNameDe, raceNameIt,
      raceNoteEn, raceNoteRu, raceNoteUk, raceNoteEs, raceNoteDe, raceNoteIt,
      raceIconUrl, raceMotionWear, raceLevelFrames, raceDamage,
    ]);
  }
  // Снимок пустого листа, а не пустая строка: иначе нетронутый лист новой
  // расы с первой секунды считался бы несохранённым.
  let raceSavedForm = $state(raceForm());
  let raceDirty = $derived(!raceSorting && raceForm() !== raceSavedForm);

  /** Уйти с листа с несохранённым — только переспросив. */
  function leaveRaceSheet(): boolean {
    return !raceDirty || confirm($t("adminRaceUnsaved"));
  }

  $effect(() => {
    if (!raceDirty) return;
    const warn = (e: BeforeUnloadEvent) => e.preventDefault();
    window.addEventListener("beforeunload", warn);
    return () => window.removeEventListener("beforeunload", warn);
  });

  /** `force` — открыть, не спрашивая о несохранённом: после сохранения и
   *  удаления спрашивать не о чем. */
  function openRace(race: BattleRace | null, force = false) {
    if (!force && !leaveRaceSheet()) return;
    raceSorting = false;
    raceDraftId = race?.id ?? null;
    raceNameEn = race?.nameEn ?? "";
    raceNameRu = race?.nameRu ?? "";
    raceNameUk = race?.nameUk ?? "";
    raceNameEs = race?.nameEs ?? "";
    raceNameDe = race?.nameDe ?? "";
    raceNameIt = race?.nameIt ?? "";
    raceNoteEn = race?.noteEn ?? "";
    raceNoteRu = race?.noteRu ?? "";
    raceNoteUk = race?.noteUk ?? "";
    raceNoteEs = race?.noteEs ?? "";
    raceNoteDe = race?.noteDe ?? "";
    raceNoteIt = race?.noteIt ?? "";
    raceIconUrl = race?.iconUrl ?? "";
    raceMotionWear = race?.motionWear ?? null;
    raceDamage = race?.raceDamage
      ? { ...race.raceDamage, against: [...race.raceDamage.against], from: [...race.raceDamage.from] }
      : { attack: 0, against: [], defence: 0, from: [] };
    raceLevelFrames = parseLevelFrames(race?.levelFrames);
    raceLevelPreview = 1;
    raceSavedForm = raceForm();
  }

  async function saveRace() {
    saving = true;
    try {
      const saved = await api.adminSaveBattleRace(
        {
          nameEn: raceNameEn.trim(),
          nameRu: raceNameRu.trim(),
          nameUk: raceNameUk.trim(),
          nameEs: raceNameEs.trim(),
          nameDe: raceNameDe.trim(),
          nameIt: raceNameIt.trim(),
          noteEn: raceNoteEn.trim() || null,
          noteRu: raceNoteRu.trim() || null,
          noteUk: raceNoteUk.trim() || null,
          noteEs: raceNoteEs.trim() || null,
          noteDe: raceNoteDe.trim() || null,
          noteIt: raceNoteIt.trim() || null,
          iconUrl: raceIconUrl.trim() || null,
          levelFrames: raceLevelFrames.some((f) => f)
            ? JSON.stringify(raceLevelFrames)
            : null,
          motionWear: raceMotionWear,
          // У новой расы таблицы ещё нет: ссылаться на себя она не может, пока
          // у неё нет id.
          raceDamage: raceDraftId ? $state.snapshot(raceDamage) : null,
        },
        raceDraftId ?? undefined,
      );
      // Not re-fetched: the race dictionary is a cached public read (an hour
      // on the shelf, a minute here), so a re-fetch right after saving could
      // still hand back what was true before this save. The save's own
      // response is already the truth, no round-trip needed to confirm it.
      races = raceDraftId
        ? races.map((r) => (r.id === saved.id ? saved : r))
        : [...races, saved];
      // Остаёмся на сохранённой расе: новой сразу ставят карты.
      openRace(saved, true);
      flash($t("adminBattlesRaceSaved"));
    } catch (e) {
      flash(String(e), 6000);
    } finally {
      saving = false;
    }
  }

  /** A picture for this one level of this race, kept transparent, stretched
   *  to the card's fixed ratio — the same choice a tier's own frame makes. */
  async function uploadRaceLevelFrame(index: number) {
    const file = await pickImageFile();
    if (!file) return;
    uploading = true;
    try {
      const art = await api.adminUploadBattleFrameArt(file);
      const patch: FrameOverride = {
        frameImage: art.url,
        frameMode: art.hasAlpha ? "overlay" : "behind",
      };
      if (!art.hasAlpha) flash($t("adminBattlesFrameNoAlpha"), 8000);
      raceLevelFrames[index] = patch;
    } catch (e) {
      flash(String(e), 6000);
    } finally {
      uploading = false;
    }
  }

  function clearRaceLevelFrame(index: number) {
    raceLevelFrames[index] = null;
  }

  async function removeRace(race: BattleRace) {
    if (!confirm($t("adminBattlesRaceDeleteConfirm"))) return;
    try {
      await api.adminDeleteBattleRace(race.id);
      races = await api.getBattleRaces();
      await loadCards();
      if (raceDraftId === race.id) openRace(null, true);
      flash($t("adminBattlesRaceDeleted"));
    } catch (e) {
      flash(String(e), 6000);
    }
  }

  /** The per-card editor's icon click, when the icon belongs to a race
   *  someone else's card also wears: sent here instead of editing it in place. */
  function jumpToRace() {
    const race = races.find((r) => r.id === draft.raceId) ?? null;
    openRace(race);
    view = "races";
  }

  // ── The card's text and numbers — an ordinary form, not the card face ────
  //
  // These used to be typed straight into the decorative card (see the note at
  // the top of `BattleCard.svelte`): a cost badge the size of a coin with a
  // number-input's spin arrows crammed inside it, a race dropdown clipped to
  // half the header's width. All of it read the same `draft` object the card
  // still previews live, so moving the typing here loses nothing — the card
  // stays the single source of truth, it is just no longer also the keyboard.

  /** Расу ставят сразу нескольким картам (стол рас). Карты в памяти стола
   *  переписываются тут же, вместе с полями, которые обычно присоединяет
   *  сервер, — иначе открытая карта, сохранённая следом, вернула бы прежнюю
   *  расу. */
  async function assignRace(ids: string[], raceId: string | null) {
    let changed: number;
    try {
      ({ changed } = await api.adminSetBattleCardsRace(ids, raceId));
    } catch (e) {
      flash(String(e), 6000);
      return;
    }
    // Страница отправляет только карты, которым раса действительно меняется.
    // Если сервер поменял меньше — список на странице устарел (карту убрали
    // или правили в другой вкладке): перечитываем, а не дописываем догадку.
    if (changed !== ids.length) {
      await loadCards();
      races = races.map((r) => ({
        ...r,
        cardCount: cards.filter((c) => c.raceId === r.id).length,
      }));
      flash($t("adminRaceCardsReloaded"), 6000);
      return;
    }
    const picked = races.find((r) => r.id === raceId) ?? null;
    const dress = {
      raceId,
      raceNameEn: picked?.nameEn ?? null,
      raceNameRu: picked?.nameRu ?? null,
      raceNameUk: picked?.nameUk || null,
      raceNameEs: picked?.nameEs || null,
      raceNameDe: picked?.nameDe || null,
      raceNameIt: picked?.nameIt || null,
      raceIconUrl: picked?.iconUrl ?? null,
      raceLevelFrames: picked?.levelFrames ?? null,
      raceMotionWear: picked?.motionWear ?? null,
    };
    const touched = new Set(ids);
    cards = cards.map((c) => (touched.has(c.id) ? { ...c, ...dress } : c));
    if (selectedId && touched.has(selectedId)) Object.assign(draft, dress);
    races = races.map((r) => ({
      ...r,
      cardCount: cards.filter((c) => c.raceId === r.id).length,
    }));
    flash(
      raceId
        ? `${$t("adminRaceCardsDone")} «${localized(picked!, "name", $lang)}»: ${ids.length}`
        : `${$t("adminRaceCardsTaken")}: ${ids.length}`,
    );
  }

  /** Порядок рас — перетаскиванием в списке; в нём же они стоят в отборе
   *  полки и в выборе расы на листе карты. */
  async function dropRace(to: number) {
    const from = raceDragFrom;
    raceDragFrom = null;
    raceDragOver = null;
    if (from === null || from === to) return;
    const before = races;
    const next = [...races];
    const [moved] = next.splice(from, 1);
    next.splice(to, 0, moved);
    races = next;
    try {
      await api.adminReorderBattleRaces(next.map((r) => r.id));
      flash($t("adminRacesOrderSaved"));
    } catch (e) {
      races = before;
      flash(String(e), 6000);
    }
  }

  /** Picking a race also updates what the header actually shows — the DTO's
   *  flattened name/icon are normally the server's doing, and the live card
   *  must agree with them before anything is saved. */
  function selectRace(id: string) {
    draft.raceId = id || null;
    const picked = races.find((r) => r.id === id);
    draft.raceNameEn = picked?.nameEn ?? null;
    draft.raceNameRu = picked?.nameRu ?? null;
    draft.raceNameUk = picked?.nameUk || null;
    draft.raceNameEs = picked?.nameEs || null;
    draft.raceNameDe = picked?.nameDe || null;
    draft.raceNameIt = picked?.nameIt || null;
    draft.raceIconUrl = picked?.iconUrl ?? null;
    draft.raceLevelFrames = picked?.levelFrames ?? null;
    draft.raceMotionWear = picked?.motionWear ?? null;
  }

  const TRAITS_MAX = 8;


  const abilityPoints = (id: string) =>
    weigh?.abilities.find((a) => a.id === id)?.points ?? null;

  function addTrait() {
    const list = draft.traits ?? [];
    if (list.length >= TRAITS_MAX) return;
    draft.traits = [
      ...list,
      { nameEn: "", nameRu: "", textEn: "", textRu: "", nameUk: "", textUk: "", nameEs: "", textEs: "", nameDe: "", textDe: "", nameIt: "", textIt: "" },
    ];
  }

  function removeTrait(at: number) {
    draft.traits = (draft.traits ?? []).filter((_, i) => i !== at);
  }

  function moveTrait(at: number, by: number) {
    const list = draft.traits ?? [];
    const to = at + by;
    if (to < 0 || to >= list.length) return;
    const next = [...list];
    [next[at], next[to]] = [next[to], next[at]];
    draft.traits = next;
  }

  function priceInput(coin: "priceDust" | "priceFeed", raw: string) {
    const text = raw.trim();
    draft[coin] = text === "" ? null : Math.max(0, Math.round(Number(text)));
  }

  /**
   * Цена одной ступени уровня. Ступеней всегда четыре — 1→2, 2→3, 3→4, 4→5, —
   * поэтому лестница либо есть целиком, либо её нет: сервер отказывает списку
   * другой длины, а не дополняет его нулями (карта с молча подаренными
   * ступенями обнаружится тем, кто по ним поднялся).
   *
   * Опустошить любое поле — значит убрать лестницу целиком, и это честнее, чем
   * оставить карту с тремя ценами из четырёх.
   */
  function levelPriceInput(step: number, raw: string) {
    const text = raw.trim();
    const ladder = draft.levelPriceDust ?? [0, 0, 0, 0];
    if (text === "") {
      draft.levelPriceDust = null;
      return;
    }
    const next = [...ladder];
    next[step] = Math.max(0, Math.round(Number(text)));
    draft.levelPriceDust = next;
  }

  // ── Сыгранные партии ───────────────────────────────────────────────────
  //
  // Единственное окно в живую игру. До него партии писались в базу, а
  // посмотреть их было нечем: баланс правился симуляцией по правилам, которых
  // игроки не видели.
  //
  // Читается по щелчку на вкладку, а не при открытии стола: разбор пятисот
  // партий не нужен тому, кто пришёл поправить рамку.

  let matches = $state<BattleMatches | null>(null);
  let matchesBusy = $state(false);

  async function loadMatches() {
    matchesBusy = true;
    try {
      matches = await api.adminReadBattleMatches();
    } catch (e) {
      flash(String(e), 6000);
    } finally {
      matchesBusy = false;
    }
  }

  function openMatches() {
    view = "matches";
    if (!matches) void loadMatches();
  }

  // ── Пересмотр одной партии ─────────────────────────────────────────────
  //
  // Доску рисует тот же `BattleScene`, что и комната гостей: увидеть надо
  // ровно то, что видел человек. Правила берутся из записи, а не нынешние, —
  // это делает сервер, здесь об этом знать нечего.
  //
  // Управление у сцены остаётся «за гостя», но список законных действий пуст,
  // поэтому нажать нельзя ничего: пересмотр — это чтение.

  let replayId = $state<string | null>(null);
  let replay = $state<MatchReplay | null>(null);
  let replayBusy = $state(false);

  async function stepTo(id: string, upto: number) {
    replayBusy = true;
    try {
      replay = await api.adminReplayBattleMatch(id, Math.max(0, upto));
      replayId = id;
    } catch (e) {
      flash(String(e), 6000);
    } finally {
      replayBusy = false;
    }
  }

  function closeReplay() {
    replayId = null;
    replay = null;
  }

  /** Партия притворяется живой, чтобы доску рисовал тот же компонент. */
  let replayMatch = $derived.by((): BattleMatch | null =>
    replay
      ? {
          id: "replay",
          challengeId: null,
          seq: 0,
          state: replay.state,
          legalActions: [],
          events: replay.events,
          outcome: replay.outcome,
          rewardDust: 0,
        }
      : null,
  );

  /** Доля побед одной стороны. Пусто, пока считать не из чего: «0 %» при нуле
   *  партий — это не ноль, это отсутствие ответа. */
  function share(part: number, whole: number): string {
    return whole > 0 ? `${Math.round((100 * part) / whole)}%` : "—";
  }

  const OUTCOME_WORD: Record<string, TranslationKey> = {
    player: "adminBattlesOutcomeGuest",
    keeper: "adminBattlesOutcomeKeeper",
    draw: "adminBattlesOutcomeDraw",
  };

  const tallyTitle = (t: {
    titleRu: string | null;
    titleEn: string | null;
    titleUk?: string | null;
    slug?: string;
  }) => localized(t, "title", $lang) || t.slug || "—";

  const shortDate = (iso: string) =>
    new Date(iso).toLocaleString(pick($lang, { en: "en-GB", ru: "ru-RU", uk: "uk-UA", es: "es-ES", de: "de-DE", it: "it-IT" }), {
      day: "2-digit",
      month: "2-digit",
      hour: "2-digit",
      minute: "2-digit",
    });

  // ── Ставки начисления за внимание ──────────────────────────────────────
  let dustRates = $state<BattleDustRates>({ liked: 2, seen: 1, read: 3 });
  let ratesSaving = $state(false);

  // ── Дар первого входа ──────────────────────────────────────────────────
  //
  // Стоит рядом со ставками, потому что это то же самое: числа, которые
  // подбираются на живом доме, а не закладываются в миграцию. Умолчания здесь
  // повторяют серверные — стол, который до ответа показывает нули, соврал бы
  // хранителю ровно про то, что тот пришёл править.
  let gift = $state<BattleWelcomeGift>({ dust: 10, feed: 1 });
  let giftSaving = $state(false);

  // ── Часы дома ──────────────────────────────────────────────────────────
  //
  // По ним поворачивается «сегодня» у повторяющихся поручений. Одно число —
  // и оно стоит здесь, а не в столе поручений, потому что это настройка
  // комнаты целиком, как ставки и дар: у каждого поручения свои часы были бы
  // не настройкой, а способом однажды запутаться.
  let clock = $state<BattleClock>({ offsetMin: 180 });
  let clockSaving = $state(false);

  // ── Дела, выдаваемые рукой ─────────────────────────────────────────────
  //
  // Те самые поручения, что названы гостю на полке и которые дом не платит.
  // Здесь они — заготовки выдачи: щелчок заполняет монету, число и записку,
  // чтобы «состоявшийся показ» стоил везде одинаково и назывался одинаково.
  // Перебивать заполненное можно: заготовка — это память, а не правило.
  let deeds = $state<AdminBattleErrand[]>([]);

  async function loadDustRates() {
    try {
      dustRates = await api.adminGetBattleDustRates();
    } catch {
      // Настройка не прочиталась — стол показывает умолчания и не мешает.
    }
    try {
      gift = await api.adminGetBattleGift();
    } catch {
      // То же: дар читается отдельно, и одно не должно ронять другое.
    }
    try {
      clock = await api.adminGetBattleClock();
    } catch {
      // И часы тоже: три настройки, три отдельных чтения.
    }
    try {
      deeds = (await api.adminListBattleErrands()).filter(
        (e) => e.byHand && e.status === "published",
      );
    } catch {
      // Заготовки — удобство. Без них выдача работает как раньше, руками.
    }
  }

  function takeDeed(deed: AdminBattleErrand) {
    grantCoin = deed.currency;
    grantAmount = deed.amount;
    grantNote = localized(deed, "title", $lang);
  }

  async function saveClock() {
    clockSaving = true;
    try {
      clock = await api.adminSaveBattleClock(clock);
      flash($t("adminBattlesClockSaved"), 2500);
    } catch (e) {
      flash(String(e), 6000);
    } finally {
      clockSaving = false;
    }
  }

  async function saveGift() {
    giftSaving = true;
    try {
      gift = await api.adminSaveBattleGift(gift);
      flash($t("adminBattlesGiftSaved"), 2500);
    } catch (e) {
      flash(String(e), 6000);
    } finally {
      giftSaving = false;
    }
  }

  async function saveDustRates() {
    ratesSaving = true;
    try {
      dustRates = await api.adminSaveBattleDustRates(dustRates);
      flash($t("adminBattlesRatesSaved"), 2500);
    } catch (e) {
      flash(String(e), 6000);
    } finally {
      ratesSaving = false;
    }
  }




  const STATUS_TONE: Record<BattleCardStatus, string> = {
    draft: "bg-[#b9a68f]",
    published: "bg-emerald-600",
    retired: "bg-[#b0a08e]",
    etude: "bg-[#6f3b24]",
  };

  function flash(text: string, ms = 3000) {
    message = text;
    if (flashTimer) clearTimeout(flashTimer);
    flashTimer = setTimeout(() => (message = ""), ms);
  }

  function titleOf(card: BattleCardDto): string {
    return localized(card, "title", $lang) || "—";
  }

  async function loadCards() {
    cards = await api.adminListBattleCards();
  }

  function blank() {
    selectedId = null;
    draft = emptyBattleCard();
    facedown = false;
  }

  function openCard(card: BattleCardDto) {
    selectedId = card.id;
    draft = {
      ...card,
      traits: (card.traits ?? []).map((t) => ({ ...t })),
    };
    facedown = false;
  }

  /**
   * Тело запроса — одно и то же для сохранения и для весов.
   *
   * Не ради краткости: если бы весы собирали карту по-своему, они однажды
   * начали бы взвешивать не ту карту, которую записывает кнопка, и разошлись бы
   * молча.
   */
  function cardBody(c: typeof draft = draft): SaveBattleCardRequest {
    return {
      slug: c.slug.trim() || null,
      status: c.status,
      tier: c.tier,
      titleEn: c.titleEn.trim(),
      titleRu: c.titleRu.trim(),
      titleUk: (c.titleUk ?? "").trim(),
      titleEs: (c.titleEs ?? "").trim(),
      titleDe: (c.titleDe ?? "").trim(),
      titleIt: (c.titleIt ?? "").trim(),
      effectEn: c.effectEn?.trim() || null,
      effectRu: c.effectRu?.trim() || null,
      effectUk: c.effectUk?.trim() || null,
      effectEs: c.effectEs?.trim() || null,
      effectDe: c.effectDe?.trim() || null,
      effectIt: c.effectIt?.trim() || null,
      loreEn: c.loreEn?.trim() || null,
      loreRu: c.loreRu?.trim() || null,
      loreUk: c.loreUk?.trim() || null,
      loreEs: c.loreEs?.trim() || null,
      loreDe: c.loreDe?.trim() || null,
      loreIt: c.loreIt?.trim() || null,
      cost: c.cost,
      power: c.power,
      health: c.health,
      mana: c.mana,
      traits: (c.traits ?? []).filter(
        (t) =>
          t.nameEn.trim() ||
          t.nameRu.trim() ||
          [t.nameUk, t.nameEs, t.nameDe, t.nameIt].some((x) => (x ?? "").trim()),
      ),
      kind: c.kind,
      armor: c.armor,
      ward: c.ward,
      attackChannel: c.attackChannel,
      reach: c.reach,
      step: c.step,
      speed: c.speed,
      mend: c.mend,
      // Прозу движок не читает; исполняемая половина едет отдельно.
      abilities: c.abilities ?? [],
      raceId: c.raceId || null,
      typeEn: c.typeEn?.trim() || null,
      typeRu: c.typeRu?.trim() || null,
      typeUk: c.typeUk?.trim() || null,
      typeEs: c.typeEs?.trim() || null,
      typeDe: c.typeDe?.trim() || null,
      typeIt: c.typeIt?.trim() || null,
      priceDust: c.priceDust,
      priceFeed: c.priceFeed,
      levelPriceDust: c.levelPriceDust,
      lendable: c.lendable,
      shoots: !!c.shoots,
      editionSize: c.editionSize ?? null,
      artUrl: c.artUrlOverride?.trim() || null,
      artFocal: c.artFocal,
      frameOverride: c.frameOverride,
      motionWear: c.motionWear ?? null,
      figurineId: c.figurineId || null,
    };
  }

  /** Наряд движений расы, за которой карта записана СЕЙЧАС — не тот, что
   *  приехал с карты: расу в форме меняют, и подпись «как у расы» обязана
   *  меняться вместе с ней, иначе она показывает вчерашнюю. */
  let raceWear = $derived(
    (draft.raceId && races.find((r) => r.id === draft.raceId)?.motionWear) || null,
  );

  let weigh = $state<BattleWeigh | null>(null);
  let weighTimer: ReturnType<typeof setTimeout> | undefined;

  /**
   * Когда весы спросить заново — то есть ВСЁ, что уезжает на сервер.
   *
   * Здесь стоял список полей, набранный руками: чин, цена, здоровье, сила и
   * ещё несколько. Он был верен ровно как «всё, что меняет ВЕС», — и перестал
   * быть верным в тот день, когда тем же ответом поехала годность. Годность
   * считается по имени, по строке эффекта и по свойствам, а их в списке не
   * было, потому что на вес они не влияют. Получалось так: опубликованная
   * карта требует имени на обоих языках, хранитель его набирает — и ничего не
   * происходит. Запрос не уходит, ответ прежний, надпись стоит, кнопка серая.
   * Заполнить было нельзя ничем.
   *
   * Поэтому мерка снимается с самого тела запроса. Оно уже собрано в одном
   * месте и ровно для того, чтобы весы и кнопка не расходились; список полей
   * рядом с ним — это второе место, где сказано то же самое, и второе место
   * однажды отстаёт. Лишние запросы (наводка, наряд) стоят одного маленького
   * POST раз в четверть секунды и не стоят ни одного часа на такую поломку.
   */
  let weighKey = $derived(JSON.stringify(cardBody()));

  /** Как карта зовётся НА ПОЛКЕ, а не в поле ввода. Связь этюдов идёт по
   *  сохранённому слугу: пока правку не записали, они смотрят на старое имя. */
  let savedSlug = $derived(cards.find((c) => c.id === selectedId)?.slug ?? "");

  /** Этюды, которые называют эту карту. Считается здесь, а не спрашивается у
   *  сервера: полка этюдов уже загружена целиком, и второй источник той же
   *  правды разошёлся бы с первым. */
  let etudesUsing = $derived(
    savedSlug
      ? challenges.filter(
          (c) =>
            [...c.setup.playerBoard, ...c.setup.keeperBoard].some(
              (p) => p.card === savedSlug,
            ) ||
            [...c.setup.playerHand, ...c.setup.keeperHand].some(
              (slug) => slug === savedSlug,
            ),
        )
      : [],
  );

  /** Снять со стола: карта уходит с доски у всех, кто её называет. В отличие от
   *  переименования это НЕ переезжает — этюд просто останется без тела. */
  let willEmptyEtudes = $derived(
    etudesUsing.length > 0 && draft.status !== "published",
  );

  /** Вылезла ли карта за бюджет своего чина. Считает сервер той же формулой,
   *  которой откажет при сохранении; здесь — чтобы полоска покраснела раньше,
   *  чем придёт отказ. */
  let overBudget = $derived(
    !!weigh && weigh.totalPoints > tierBudget(draft.tier),
  );
  let budgetFill = $derived(
    weigh
      ? Math.min(100, (weigh.totalPoints / tierBudget(draft.tier)) * 100)
      : 0,
  );

  /** Пока непусто — опубликовать нельзя, и сервер откажет тем же словом. */
  let blocking = $derived(weigh?.readiness.blocking ?? []);
  /** Обязательные поля, которых нет. Пока непусто — не сохранить вовсе, даже
   *  черновиком: что обязательно, называет сервер (`missing_fields`), и тем
   *  же словом откажет кнопка. */
  let missing = $derived(weigh?.readiness.missing ?? []);

  /**
   * Куда на листе показывает каждый отказ.
   *
   * Разделение здесь такое же, как между картой и рамой, и держать его надо
   * так же твёрдо: сервер решает, ЧТО не так, — стол знает только, ГДЕ это
   * лежит. Второй раз проверять «пусто ли имя», чтобы решить, отказывать ли,
   * значит завести второе правило, которое однажды разойдётся с первым. А
   * знать, что отказ по имени показывает на поле имени, — не правило, а карта
   * комнаты, и без неё жалоба внизу листа не помогает никому.
   */
  const FAULT_AT: Record<string, string> = {
    titleEn: "fault-title",
    titleRu: "fault-title",
    effectEn: "fault-effect",
    effectRu: "fault-effect",
    price: "fault-price",
    traitName: "fault-traits",
    traitText: "fault-traits",
    abilityName: "fault-abilities",
    traitsWithoutAbilities: "fault-abilities",
    forbiddenShape: "fault-abilities",
    auraNeedsRider: "fault-abilities",
    noHealth: "fault-health",
    costBeyondMana: "fault-cost",
    overTierBudget: "fault-body",
  };
  let faults = $derived(new Set([...missing, ...blocking]));

  /** Чего нет у поля на двух языках — по словам сервера. */
  const lacks = (field: "title" | "effect", side: Lang) =>
    faults.has(`${field}${capOf(side)}`);

  /** Пометка под полем: пусто здесь — или здесь заполнено, а пусто там. */
  function lackNote(field: "title" | "effect"): string {
    return lacks(field, editLang)
      ? $t("adminBattlesFaultHere")
      : $t("adminBattlesFaultOtherSide");
  }

  /** Метки EN / RU у подписи поля: что заполнено, видно сразу на обеих
   *  сторонах. Это показ, а не правило — решает сервер. */
  function langsOf(field: "title" | "effect") {
    return {
      en: !!said(draft, field, "en").trim(),
      ru: !!said(draft, field, "ru").trim(),
      uk: !!said(draft, field, "uk").trim(),
      es: !!said(draft, field, "es").trim(),
      de: !!said(draft, field, "de").trim(),
      it: !!said(draft, field, "it").trim(),
      current: editLang,
    };
  }

  /** Начато на одном языке, а на другом пусто. */
  const half = (a: string | null | undefined, b: string | null | undefined) =>
    !(a ?? "").trim() !== !(b ?? "").trim();

  /** На какой стороне пусто у черты или способности, начатой на одном
   *  языке, — чтобы отвести к ней, а не к той, что уже заполнена. */
  function halfSide(fault: string): Lang | null {
    const pairs: [string, string][] =
      fault === "abilityName"
        ? (draft.abilities ?? []).map((a) => [a.nameEn, a.nameRu])
        : (draft.traits ?? [])
            .filter((t) => t.nameEn.trim() || t.nameRu.trim())
            .map((t) =>
              fault === "traitName"
                ? [t.nameEn, t.nameRu]
                : [t.textEn, t.textRu],
            );
    const odd = pairs.find(([en, ru]) => half(en, ru));
    if (!odd) return null;
    return odd[0].trim() ? "ru" : "en";
  }

  /** Отвести к полю, на которое показывает отказ. Языковую сторону меняем до
   *  прокрутки: иначе хранитель приезжает к полю, которое уже заполнил. */
  function goToFault(fault: string) {
    if (/^(title|effect)(En|Ru)$/.test(fault)) {
      editLang = fault.endsWith("En") ? "en" : "ru";
    } else if (FAULT_AT[fault] === "fault-traits" || fault === "abilityName") {
      const side = halfSide(fault);
      if (side) editLang = side;
    }
    const at = FAULT_AT[fault];
    if (!at) return;
    // Плавность — не украшение: `prefers-reduced-motion` в доме обязательство.
    const still = window.matchMedia("(prefers-reduced-motion: reduce)").matches;
    // `tick`, а не кадр анимации: курсор обязан стоять в поле той стороны
    // раньше, чем хранитель начнёт печатать, а кадр в фоновой вкладке
    // откладывается, и набранное уходило в поле, где курсор стоял прежде.
    void tick().then(() => {
      const box = document.getElementById(at);
      if (!box) return;
      box
        .querySelector<HTMLElement>("input, textarea, select")
        ?.focus({ preventScroll: true });
      box.scrollIntoView({
        block: "center",
        behavior: still ? "auto" : "smooth",
      });
    });
  }

  /**
   * «1 карта», «2 карты», «5 карт».
   *
   * Слова лежат в словаре, а ветка выбора — здесь: склонение по числу это
   * свойство языка, а не текста, и в строку его не записать. Пока форма была
   * одна, полка расы говорила «1 карт» — мелочь, но она стоит в заголовке
   * листа крупными буквами.
   */
  function cardsOf(count: number): string {
    const form = countForm($lang, count);
    return `${count} ${$t(`adminBattlesRaceCards${form}` as TranslationKey)}`;
  }

  /** Слово отказа — то же, которым откажет сервер. */
  const faultWord = (fault: string) =>
    $t(
      `adminBattlesFault${fault[0].toUpperCase()}${fault.slice(1)}` as TranslationKey,
    );
  /** Слово недостающего поля — для списка у кнопки. */
  const missingWord = (field: string) =>
    $t(
      `adminBattlesMissing${field[0].toUpperCase()}${field.slice(1)}` as TranslationKey,
    );

  /** Отказ сервера словами стола: `card:missing:titleRu` → «Название · RU».
   *  Кнопка до отказа не допускает, но весы отвечают с задержкой, и нажатие
   *  в эту четверть секунды не должно печатать код. */
  function refusalWord(e: unknown): string {
    const raw = String(e);
    const lost = raw.match(/card:missing:(\w+)/);
    if (lost) return `${$t("adminBattlesMissingLead")} ${missingWord(lost[1])}`;
    const fault = raw.match(/card:(\w+)/);
    return fault ? faultWord(fault[1]) : raw;
  }

  let notes = $derived(weigh?.readiness.notes ?? []);

  /**
   * Чего не хватает комнате, чтобы игра работала целиком.
   *
   * Считается по уже загруженным спискам. Карты без здоровья сюда попадают
   * только старые: завести новую такую сервер больше не даёт, а те, что были
   * заведены раньше, сами не починятся.
   */
  let roomTrouble = $derived.by(() => {
    if (loading) return [] as string[];
    const out: string[] = [];
    const shelf = cards.filter((c) => c.status === "published");
    if (!shelf.length) out.push("noCards");
    const lifeless = shelf.filter((c) => c.health <= 0).length;
    if (lifeless) out.push(`lifeless:${lifeless}`);
    // Дом раздаёт заём, перебирая пул по кругу, поэтому одной отмеченной
    // карты хватает, чтобы стол «работал», — и новый гость садится за шесть
    // копий одного тела. Считаем до полного стола, а не до единицы.
    const lendable = shelf.filter(
      (c) => c.lendable && c.tier === 1 && c.health > 0,
    ).length;
    if (!lendable) out.push("noLendable");
    else if (lendable < DECK_SIZE) out.push(`fewLendable:${lendable}`);
    if (!challenges.some((c) => c.status === "published"))
      out.push("noBattles");
    return out;
  });

  /** «lifeless:2» → «lifeless» + число. */
  const troubleWord = (t: string) => t.split(":")[0];
  const troubleCount = (t: string) => t.split(":")[1] ?? "";

  // Считает сервер, по той же формуле, что при сохранении. Задержка — чтобы
  // набор числа руками не превращался в очередь запросов.
  $effect(() => {
    weighKey;
    clearTimeout(weighTimer);
    weighTimer = setTimeout(async () => {
      try {
        weigh = await api.adminWeighBattleCard(cardBody());
      } catch {
        // Весы — подсказка, а не условие сохранения. Молча гаснут.
        weigh = null;
      }
    }, 250);
    return () => clearTimeout(weighTimer);
  });

  async function save() {
    saving = true;
    try {
      const body = cardBody();
      const saved = await api.adminSaveBattleCard(
        body,
        selectedId ?? undefined,
      );
      await loadCards();
      openCard(saved);
      flash($t("adminBattlesSaved"));
    } catch (e) {
      flash(refusalWord(e), 6000);
    } finally {
      saving = false;
    }
  }

  async function remove() {
    if (!selectedId) return;
    // Спрашивается ровно то, что будет потеряно. Удаление карты, которую
    // называют этюды, не переезжает никуда: они останутся без тела, и узнать
    // об этом хранитель должен ДО, а не от гостя.
    const warning = etudesUsing.length
      ? `${$t("adminBattlesDeleteConfirm")}\n\n${$t("adminBattlesEtudesWillEmpty")} ${etudesUsing
          .map(etudeTitleOf)
          .join(", ")}`
      : $t("adminBattlesDeleteConfirm");
    if (!confirm(warning)) return;
    try {
      await api.adminDeleteBattleCard(selectedId);
      await loadCards();
      blank();
      flash($t("adminBattlesDeleted"));
    } catch (e) {
      flash(String(e), 6000);
    }
  }

  function onDrop(to: number) {
    const from = dragFrom;
    dragFrom = null;
    dragOver = null;
    if (from == null || from === to) return;
    const next = [...cards];
    const [moved] = next.splice(from, 1);
    next.splice(to, 0, moved);
    cards = next;
    // Held for a beat: dragging three cards in a row is one shelf, not three.
    if (reorderTimer) clearTimeout(reorderTimer);
    reorderTimer = setTimeout(async () => {
      try {
        await api.adminReorderBattleCards(cards.map((c) => c.id));
        flash($t("adminBattlesReordered"));
      } catch (e) {
        flash(String(e), 6000);
        await loadCards();
      }
    }, REORDER_MS);
  }

  /**
   * Сохранить — и СЛИЧИТЬ. Сервер отвечает нормализованным набором, стол его
   * принимает, и до сих пор этого было довольно, чтобы правки молча исчезали:
   * поле, которого сервер не знает, serde выбрасывает, а колонка показывает
   * обрезанный ответ как ни в чём не бывало. Теперь отправленное сравнивается
   * с вернувшимся, и если сервер что-то не принял, об этом говорят вслух.
   */
  async function saveFrames() {
    saving = true;
    const sent = JSON.stringify(frames);
    try {
      const saved = await api.adminSaveBattleFrames({ frames });
      frames = saved.frames.map(completeSlices);
      const back = JSON.stringify(frames);
      stored = back;
      // Решает РАЗБОР, а не сравнение строк: строки расходятся и тогда, когда
      // сервер положил число в свою ячейку одинарной точности и вернул его же,
      // на седьмом знаке. Пусто в разборе — значит, ничего не потеряно.
      const lost =
        back === sent ? "" : whatChanged(JSON.parse(sent), JSON.parse(back));
      if (!lost) {
        flash($t("adminBattlesFramesSaved"));
      } else {
        flash(`${$t("adminBattlesFramesSavedPartly")} ${lost}`, 12000);
      }
    } catch (e) {
      flash(String(e), 6000);
    } finally {
      saving = false;
    }
  }


  /** Первые несколько мест, где ответ разошёлся с отправленным. Путём, а не
   *  «что-то изменилось»: хранителю нужно знать, какую именно настройку сервер
   *  не взял, чтобы понять, что он смотрит на старый сервер. */
  /**
   * Одно ли это число — по мерке СЕРВЕРА, а не по мерке браузера.
   *
   * Числа рамы на сервере одинарной точности, в браузере — двойной. Всякое
   * перетаскивание складывает доли пикселя в двойной, отсылает `2.9166668666…`
   * и получает обратно `2.916667`: то же самое число, положенное в ту ячейку,
   * какая для него и заведена. Строгое сравнение объявляло это расхождением —
   * и стол честно кричал «сохранено не всё», перечисляя ровно те числа, что
   * хранитель только что и тянул. Разница там в одну десятимиллионную процента
   * ширины карты: её нет ни на экране, ни в базе, ни в чьих-либо глазах.
   *
   * Поэтому сравнивается округлённое до одинарной точности. Настоящую потерю —
   * поле, которое сервер выбросил, потому что не знает его, — это по-прежнему
   * ловит: там не соседнее число, там `undefined`.
   */
  function sameNumber(sent: number, back: unknown): boolean {
    return typeof back === "number" && Math.fround(sent) === Math.fround(back);
  }

  function whatChanged(
    sent: unknown,
    back: unknown,
    path = "",
    found: string[] = [],
  ): string {
    if (found.length >= 6) return found.join(", ");
    if (sent === back) return found.join(", ");
    if (typeof sent === "number") {
      if (!sameNumber(sent, back)) found.push(path || "?");
      return found.join(", ");
    }
    const bothObjects =
      sent && back && typeof sent === "object" && typeof back === "object";
    if (!bothObjects) {
      if (JSON.stringify(sent) !== JSON.stringify(back))
        found.push(path || "?");
      return found.join(", ");
    }
    const keys = new Set([
      ...Object.keys(sent as object),
      ...Object.keys(back as object),
    ]);
    for (const key of keys) {
      whatChanged(
        (sent as Record<string, unknown>)[key],
        (back as Record<string, unknown>)[key],
        path ? `${path}.${key}` : key,
        found,
      );
      if (found.length >= 6) break;
    }
    return found.join(", ");
  }

  // ── Presets: putting a dress away, and taking it out ────────────────────

  /** Every write to the drawer goes through the server and comes back
   *  normalised, so what the desk shows is what is actually kept — a preset
   *  the server tidied away must not linger on screen as if it existed. */
  async function savePresets(next: BattleFramePreset[], note: TranslationKey) {
    saving = true;
    try {
      const saved = await api.adminSaveBattleFramePresets({ presets: next });
      presets = saved.presets;
      if (presetChosen && !presets.some((p) => p.id === presetChosen))
        presetChosen = null;
      if (presetOpen && !presets.some((p) => p.id === presetOpen))
        presetOpen = null;
      flash($t(note));
    } catch (e) {
      flash(String(e), 6000);
    } finally {
      saving = false;
    }
  }

  /** Полный ящик говорит словами до запроса: сервер откажет и сам, но его
   *  отказ — английская строка ошибки, а не объяснение, что делать. */
  function drawerFull(): boolean {
    if (presets.length < PRESETS_MAX) return false;
    flash($t("adminBattlesPresetFull").replace("{max}", String(PRESETS_MAX)), 6000);
    return true;
  }

  /** Fold the rank being edited into the drawer under a name of the keeper's
   *  own. A name already in the drawer is overwritten rather than doubled:
   *  two dresses called the same thing could not be told apart when the time
   *  came to wear one. */
  function keepFrameAsPreset() {
    const name = presetName.trim();
    const frame = frames[frameIndex];
    if (!name || !frame) return;
    const already = presets.find(
      (p) => p.name.toLowerCase() === name.toLowerCase(),
    );
    if (!already && drawerFull()) return;
    const kept: BattleFramePreset = {
      id: already?.id ?? crypto.randomUUID(),
      name,
      frame: $state.snapshot(frame),
    };
    const next = already
      ? presets.map((p) => (p.id === already.id ? kept : p))
      : [...presets, kept];
    // Имя остаётся на табличке: отложенный наряд — это тот, с которым теперь
    // и работают, и стереть имя значило бы сразу же скрыть, какой он.
    presetName = kept.name;
    // Отложенный наряд — это тот, с которым теперь и работают: следующая правка
    // должна ложиться обратно в него, а не заводить в ящике второго с почти
    // тем же именем.
    presetOpen = kept.id;
    savePresets(
      next,
      already ? "adminBattlesPresetReplaced" : "adminBattlesPresetKept",
    );
  }

  /** Имя, которого ещё нет в ящике. «simple2» при занятом даёт «simple2 2»,
   *  а не затирает исходный — иначе «отложить как новый» молча убивал бы
   *  рамку, с которой копировали. */
  function uniquePresetName(seed: string): string {
    const taken = new Set(presets.map((p) => p.name.toLowerCase()));
    const base = seed.trim() || $t("adminBattlesFrameNew");
    if (!taken.has(base.toLowerCase())) return base;
    let n = 2;
    while (taken.has(`${base} ${n}`.toLowerCase())) n += 1;
    return `${base} ${n}`;
  }

  /** Новая рамка в ящике с того, что на столе. Исходная не трогается. */
  function keepFrameAsNew() {
    const frame = frames[frameIndex];
    if (!frame) return;
    const seed = presetName.trim() || presetWorn?.name || "";
    if (!seed) {
      tick().then(() => frameNameBox?.focus());
      return;
    }
    if (drawerFull()) return;
    const kept: BattleFramePreset = {
      id: crypto.randomUUID(),
      name: uniquePresetName(seed),
      frame: $state.snapshot(frame),
    };
    presetName = kept.name;
    presetOpen = kept.id;
    savePresets([...presets, kept], "adminBattlesPresetKept");
  }

  /** Наряд, вынутый на этот чин, — если он ещё в ящике. */
  let presetWorn = $derived(presets.find((p) => p.id === presetOpen) ?? null);

  /**
   * Сравнить два наряда, не полагаясь на порядок полей.
   *
   * Обычный `JSON.stringify` тут врёт дважды: с сервера рама приходит в одном
   * порядке ключей, а `completeSlices` перекладывает `slices` и `ornaments` в
   * конец; и числа на сервере одинарной точности, а на столе двойной. Ключи
   * сортируются, числа округляются до серверных — тогда строка зависит только
   * от того, что на раме действительно нарисовано.
   */
  function canon(value: unknown): string {
    // Число — по мерке сервера: наряд, только что отложенный, возвращается
    // округлённым до одинарной точности, а на столе лежит двойная. Без этого
    // «изменён» загоралось бы сразу после сохранения и не гасло никогда.
    if (typeof value === "number") return String(Math.fround(value));
    if (!value || typeof value !== "object") return JSON.stringify(value) ?? "";
    if (Array.isArray(value)) return `[${value.map(canon).join(",")}]`;
    const at = value as Record<string, unknown>;
    return `{${Object.keys(at)
      .sort()
      .map((key) => `${JSON.stringify(key)}:${canon(at[key])}`)
      .join(",")}}`;
  }

  /** Разошёлся ли чин с нарядом, который на него надели. Ровно то место, где
   *  хранителю нужно решить: положить правку обратно в ящик или оставить её
   *  этому чину. Пока об этом молчали, решение принималось само — и не в его
   *  пользу. */
  let presetChanged = $derived.by(() => {
    const frame = frames[frameIndex];
    if (!presetWorn || !frame) return false;
    // Обе стороны через `completeSlices`: наряд, отложенный до того, как у
    // деталей появились места, донёс бы отсутствие мест как различие — а это
    // не различие, а старая запись того же самого.
    return (
      canon(dressOf(completeSlices($state.snapshot(frame)))) !==
      canon(dressOf(completeSlices(presetWorn.frame)))
    );
  });

  /** Положить правку обратно в тот наряд, из которого её начали. Имя остаётся
   *  прежним: обновляют наряд, а не заводят похожий. */
  function updateOpenPreset() {
    const frame = frames[frameIndex];
    if (!presetWorn || !frame) return;
    const kept: BattleFramePreset = {
      id: presetWorn.id,
      name: presetWorn.name,
      frame: $state.snapshot(frame),
    };
    savePresets(
      presets.map((p) => (p.id === kept.id ? kept : p)),
      "adminBattlesPresetUpdated",
    );
  }

  function forgetPreset(preset: BattleFramePreset) {
    if (
      !confirm(
        $t("adminBattlesPresetForgetSure").replace("{name}", preset.name),
      )
    )
      return;
    if (preset.id === presetOpen) presetName = "";
    savePresets(
      presets.filter((p) => p.id !== preset.id),
      "adminBattlesPresetForgotten",
    );
  }

  /** Новая рамка на этом чине: дом, имя чина на месте, ящик закрыт.
   *  Наряд ещё не в ящике — его откладывают, когда будет имя. */
  function beginNewFrame() {
    const current = frames[frameIndex];
    if (!current) return;
    mark();
    const house = DEFAULT_FRAMES[current.tier - 1];
    frames[frameIndex] = completeSlices({
      ...house,
      tier: current.tier,
      nameEn: current.nameEn,
      nameRu: current.nameRu,
    });
    presetOpen = null;
    presetName = "";
    sliceHeld = null;
    rowHeld = null;
    tick().then(() => frameNameBox?.focus());
  }

  let presetTaken = $derived(
    presets.find((p) => p.id === presetChosen) ?? null,
  );

  /** Onto a rank: the whole design, but never the rank's number or its name —
   *  rank four is still rank four, and still called what the dictionary calls
   *  it, however it ends up dressed. Not saved here: the keeper looks at the
   *  card first and presses the frames view's own Save, the same as after any
   *  other change made in this view. */
  function wearPresetOnRank(preset: BattleFramePreset) {
    const frame = frames[frameIndex];
    if (!frame) return;
    mark();
    // Опись и кегль — дело вкладки «Лицо карты» на чине; `dressOf` их не
    // несёт (иначе раса заморозила бы вчерашний список). На чин надевают
    // целиком, и опись пресета сюда кладётся явно.
    frames[frameIndex] = completeSlices({
      ...frame,
      ...dressOf(preset.frame),
      sheet: normalizeSheet(preset.frame.sheet),
      typeScale: preset.frame.typeScale || 1,
      inkFade: preset.frame.inkFade || 1,
    });
    // В руке могло остаться украшение, которого на новом наряде нет: стол
    // держал бы деталь, которой на карте больше не рисуется.
    if (sliceHeld && !kindOf(frames[frameIndex], sliceHeld.id)) sliceHeld = null;
    presetOpen = preset.id;
    presetName = "";
    flash($t("adminBattlesPresetWorn"));
  }

  /** Onto one level of a race's copies. Saved with the race, like any other
   *  change in that editor. */
  function wearPresetOnLevel(index: number) {
    if (!presetTaken) return;
    // Снимок, а не сам наряд: `dressOf` копирует поля вширь, и `slices` с
    // `ornaments` остались бы ТЕМИ ЖЕ объектами, что лежат в ящике, — тогда
    // потянутый на уровне вырез молча правил бы отложенный наряд.
    raceLevelFrames[index] = dressOf($state.snapshot(presetTaken.frame));
  }

  function wearPresetOnAllLevels() {
    if (!presetTaken) return;
    // A copy each: five levels sharing one object would move together under
    // the inset handles, which is precisely what per-level dressing is for.
    raceLevelFrames = raceLevelFrames.map(() =>
      dressOf($state.snapshot(presetTaken!.frame)),
    );
  }

  /** Onto this one card, over whatever its rank and race already say. */
  function wearPresetOnCard() {
    if (!presetTaken) return;
    draft.frameOverride = JSON.stringify(dressOf(presetTaken.frame));
    flash($t("adminBattlesPresetWorn"));
  }

  // Уйти с несохранённым молча больше нельзя: ровно так и теряют вечер работы.
  $effect(() => {
    if (!dirty) return;
    const warn = (e: BeforeUnloadEvent) => e.preventDefault();
    window.addEventListener("beforeunload", warn);
    return () => window.removeEventListener("beforeunload", warn);
  });

  onMount(async () => {
    // С чем стол открылся — запасная мерка на случай, если рамы не придут.
    // Снимается ДО ожиданий: по столу уже можно кликать, пока он грузится, и
    // мерка, снятая после, записала бы эти правки в «сохранённое».
    const opening = JSON.stringify(frames);
    try {
      const [, figs, savedFrames, savedRaces, savedMotions] = await Promise.all([
        loadCards(),
        api.getAllFigurines(),
        api.getBattleFrames(),
        api.getBattleRaces(),
        api.getBattleMotions(),
        loadDustRates(),
      ]);
      figurines = figs;
      races = savedRaces;
      motions = savedMotions.motions;
      keywords = await api.getBattleKeywords();
      if (savedFrames.frames.length) {
        frames = savedFrames.frames.map(completeSlices);
        // Мерка снимается ЗДЕСЬ, а не в `finally`: пока стол грузится, по нему
        // уже можно кликать, и мерка, снятая после, записала бы эти правки в
        // «сохранённое» — то есть промолчала бы ровно о них.
        stored = JSON.stringify(frames);
      }
      presets = (await api.adminGetBattleFramePresets()).presets;
      // Последним и намеренно: полка этюдов — самый молодой запрос на столе, и
      // если он однажды откажет, стол не должен открыться в рамках по умолчанию
      // из-за неприменённой строки выше.
      challenges = await api.adminListBattleChallenges();
    } catch (e) {
      flash(String(e), 6000);
    } finally {
      loading = false;
      blank();
      // Если рамы не пришли вовсе, меркой становится то, с чем стол открылся:
      // иначе он молчал бы о несохранённом ровно в тот раз, когда молчать
      // всего опаснее.
      if (!stored) stored = opening;
    }
  });
</script>

<div class="h-full flex flex-col bg-[#f8f1e7] text-[#34251c]">
  <div
    class="flex items-center gap-3 px-4 py-2 border-b border-[#34251c]/10 text-[10px] uppercase tracking-[0.16em]"
  >
    <div class="flex border border-[#34251c]/15">
      <button
        onclick={() => (view = "cards")}
        class="px-3 py-1 {view === 'cards'
          ? 'bg-[#34251c] text-[#f8f1e7]'
          : ''}">{$t("adminBattlesCardsView")}</button
      >
      <button
        onclick={() => (view = "frames")}
        class="px-3 py-1 {view === 'frames'
          ? 'bg-[#34251c] text-[#f8f1e7]'
          : ''}">{$t("adminBattlesFramesView")}</button
      >
      <button
        onclick={() => (view = "face")}
        class="px-3 py-1 {view === 'face'
          ? 'bg-[#34251c] text-[#f8f1e7]'
          : ''}">{$t("adminBattlesFaceView")}</button
      >
      <button
        onclick={() => (view = "motions")}
        class="px-3 py-1 {view === 'motions'
          ? 'bg-[#34251c] text-[#f8f1e7]'
          : ''}">{$t("adminBattlesMotionsView")}</button
      >
      <button
        onclick={() => (view = "assets")}
        class="px-3 py-1 {view === 'assets'
          ? 'bg-[#34251c] text-[#f8f1e7]'
          : ''}">{$t("adminBattlesAssetsView")}</button
      >
      <button
        onclick={() => (view = "races")}
        class="px-3 py-1 {view === 'races'
          ? 'bg-[#34251c] text-[#f8f1e7]'
          : ''}">{$t("adminBattlesRacesView")}</button
      >
      <button
        onclick={() => (view = "keywords")}
        class="px-3 py-1 {view === 'keywords'
          ? 'bg-[#34251c] text-[#f8f1e7]'
          : ''}">{$t("adminBattlesKeywords")}</button
      >
      <button
        onclick={() => (view = "bench")}
        class="px-3 py-1 {view === 'bench'
          ? 'bg-[#34251c] text-[#f8f1e7]'
          : ''}">{$t("adminBattlesBench")}</button
      >
      <button
        onclick={() => (view = "field")}
        class="px-3 py-1 {view === 'field'
          ? 'bg-[#34251c] text-[#f8f1e7]'
          : ''}">{$t("adminBattlesFieldView")}</button
      >
      <button
        onclick={() => (view = "hand")}
        class="px-3 py-1 {view === 'hand' ? 'bg-[#34251c] text-[#f8f1e7]' : ''}"
        >{$t("adminBattlesHand")}</button
      >
      <button
        onclick={openMatches}
        class="px-3 py-1 {view === 'matches'
          ? 'bg-[#34251c] text-[#f8f1e7]'
          : ''}">{$t("adminBattlesMatches")}</button
      >
      <button
        onclick={() => (view = "routes")}
        class="px-3 py-1 {view === 'routes'
          ? 'bg-[#34251c] text-[#f8f1e7]'
          : ''}">{$t("adminBattlesRoutes")}</button
      >
      <button
        onclick={() => (view = "stand")}
        class="px-3 py-1 {view === 'stand'
          ? 'bg-[#34251c] text-[#f8f1e7]'
          : ''}">{$t("adminBattlesStand")}</button
      >
      <button
        onclick={() => (view = "defence")}
        class="px-3 py-1 {view === 'defence'
          ? 'bg-[#34251c] text-[#f8f1e7]'
          : ''}">{$t("defenceTitle")}</button
      >
      <button
        onclick={() => (view = "errands")}
        class="px-3 py-1 {view === 'errands'
          ? 'bg-[#34251c] text-[#f8f1e7]'
          : ''}">{$t("adminBattlesErrands")}</button
      >
    </div>
    {#if message}
      <span
        class="ml-auto normal-case tracking-normal text-[11px] text-[#6f3b24]"
        >{message}</span
      >
    {/if}
  </div>

  <!-- Чего не хватает комнате. Стоит под вкладками, а не внутри одной из них:
       нехватка заёмных карт видна в карточном редакторе, а мешает она на столе
       гостя, и искать её там, где она мешает, поздно. -->
  <!-- Складывается, и это не «спрятать неудобное»: известие о нехватке стоит
       ВСЕГДА, но одной строкой со счётчиком, а не списком во всю ширину.
       Оно про КАРТЫ, а живёт над всеми вкладками разом — и у стола рамок,
       где его читать нечего, отнимало 62 px высоты каждую секунду работы,
       у сцены, которой высоты и так не хватало. -->
  {#if roomTrouble.length}
    <details class="border-b border-[#c65f3c]/25 bg-[#c65f3c]/[0.06]">
      <summary
        class="flex items-center gap-2 px-4 py-1.5 text-[10px] uppercase tracking-[0.16em] text-[#8f2f22] cursor-pointer list-none [&::-webkit-details-marker]:hidden"
      >
        <span class="w-1.5 h-1.5 rounded-full bg-[#c65f3c]"></span>
        {$t("adminBattlesRoomTitle")}
        <span class="tabular-nums">· {roomTrouble.length}</span>
      </summary>
      <ul class="px-4 pb-2 space-y-0.5">
        {#each roomTrouble as trouble (trouble)}
          <li class="text-[11px] leading-relaxed text-[#6f3b24]">
            {$t(
              `adminBattlesRoom${troubleWord(trouble)[0].toUpperCase()}${troubleWord(trouble).slice(1)}` as TranslationKey,
            )}
            {troubleCount(trouble)}
          </li>
        {/each}
      </ul>
    </details>
  {/if}

  {#if view === "frames"}
    <FrameDesk
      bind:frames
      bind:frameIndex
      bind:sliceHeld
      bind:rowHeld
      bind:barPin
      bind:pokedAt
      bind:uploading
      bind:presetOpen
      bind:presetName
      bind:frameNameBox
      sample={frameSample}
      worn={rankWorn}
      {saving}
      {dirty}
      {history}
      {ahead}
      {presets}
      {presetWorn}
      {presetChanged}
      {mark}
      save={saveFrames}
      {flash}
      {titleOf}
      {moveRow}
      {stepBack}
      {stepOn}
      pickFromStore={fromStore}
      uploadArt={(file) => api.adminUploadBattleFrameArt(file)}
      importMedia={(file, kind, note) => api.importMediaWithVariants(file, kind, note)}
      onOpenCard={jumpToCard}
      {keepFrameAsPreset}
      {keepFrameAsNew}
      {forgetPreset}
      {updateOpenPreset}
      {beginNewFrame}
      {wearPresetOnRank}
    />
  {:else if view === "face"}
    <!-- ── Лицо карты ───────────────────────────────────
         Что карта ГОВОРИТ: какие строки печатаются, в какой полосе, в каком
         порядке и с какой величины видно. Своя вкладка, а не раздел рамок:
         рама — про резьбу, бумагу и окно, опись — про слова, и хранитель,
         пришедший поправить одно, листал мимо другого. Опись живёт в ЧИНЕ
         (пять рамок словаря) и читается с полки через `frameForCard`: раса
         надевает резьбу, но не подменяет опись — иначе правка здесь не
         доходила бы до карт расы. Сохраняет эта вкладка той же кнопкой и тем
         же запросом, что стол резчика.

         Стенд показывает карту в трёх величинах разом, и это главное, что
         вкладка вообще умеет: «только крупно» — единственная ступень, которую
         на одной карте увидеть нельзя. Крупная — рабочая, за неё тянут;
         полка и клетка боя стоят свидетелями. Метка «новая» на стенде
         зажжена нарочно (`isNew`): иначе ступень правили вслепую. -->
    <div class="flex-1 flex flex-col min-h-0">
      <!-- Ящик нарядов — буква в букву тот же, что на вкладке рамок: лицо
           рамки слева, имя справа. Иначе непонятно, чьё лицо правят. -->
      {#if frames[frameIndex]}
        <div
          class="flex flex-wrap items-center gap-x-3 gap-y-2 px-4 py-2.5 border-b border-[#34251c]/10 bg-[#f8f1e7]"
        >
          <div class="w-[22rem] max-w-full">
            <BattleFramePicker
              {presets}
              bind:chosen={presetOpen}
              onchoose={wearPresetOnRank}
              onforget={forgetPreset}
              disabled={saving}
              size="desk"
              label={$t("adminBattlesPresetChoose")}
            />
          </div>
          <div class="flex flex-wrap items-center gap-2">
            <input
              bind:this={frameNameBox}
              bind:value={presetName}
              maxlength="60"
              placeholder={presetWorn
                ? $t("adminBattlesPresetCopyName")
                : $t("adminBattlesPresetName")}
              onkeydown={(e) =>
                e.key === "Enter" &&
                (presetWorn ? keepFrameAsNew() : keepFrameAsPreset())}
              class="w-44 px-2 py-1.5 text-xs bg-transparent border border-[#34251c]/15 outline-none focus:border-[#34251c]/35"
            />
            {#if presetWorn}
              <button
                onclick={keepFrameAsNew}
                disabled={saving}
                title={$t("adminBattlesPresetKeepNewHint")}
                class="flex items-center gap-1.5 px-2.5 py-1.5 text-[10px] uppercase tracking-[0.16em] border border-[#34251c]/25 hover:bg-[#34251c]/5 disabled:opacity-40"
                ><BattleIcon name="twin" />{$t(
                  "adminBattlesPresetKeepNew",
                )}</button
              >
              <button
                onclick={updateOpenPreset}
                disabled={saving || !presetChanged}
                title={$t("adminBattlesPresetUpdateHint")}
                class="flex items-center gap-1.5 px-2.5 py-1.5 text-[10px] uppercase tracking-[0.16em] border border-[#34251c]/25 hover:bg-[#34251c]/5 disabled:opacity-40"
                ><BattleIcon name="keep" />{$t(
                  "adminBattlesPresetUpdate",
                )}</button
              >
              {#if presetChanged}
                <span
                  class="flex items-center gap-1.5 text-[10px] uppercase tracking-[0.16em] text-[#8f2f22]"
                >
                  <span class="w-1.5 h-1.5 rounded-full bg-[#c65f3c]"></span>
                  {$t("adminBattlesPresetDrifted")}
                </span>
              {/if}
              <button
                onclick={() => forgetPreset(presetWorn)}
                disabled={saving}
                title={$t("adminBattlesPresetForgetSure").replace(
                  "{name}",
                  presetWorn.name,
                )}
                class="flex items-center gap-1.5 px-2.5 py-1.5 text-[10px] uppercase tracking-[0.16em] border border-[#c65f3c]/40 text-[#8f2f22] hover:bg-[#c65f3c]/10 disabled:opacity-40"
                ><BattleIcon name="trash" />{$t(
                  "adminBattlesFrameDrop",
                )}</button
              >
            {:else}
              <button
                onclick={keepFrameAsPreset}
                disabled={saving || !presetName.trim()}
                title={$t("adminBattlesPresetKeep")}
                class="flex items-center gap-1.5 px-2.5 py-1.5 text-[10px] uppercase tracking-[0.16em] border border-[#34251c]/25 hover:bg-[#34251c]/5 disabled:opacity-40"
                ><BattleIcon name="keep" />{$t("adminBattlesPresetKeep")}</button
              >
            {/if}
            <button
              onclick={beginNewFrame}
              title={$t("adminBattlesFrameNewHint")}
              class="flex items-center gap-1.5 px-2.5 py-1.5 text-[10px] uppercase tracking-[0.16em] border border-[#34251c]/25 hover:bg-[#34251c]/5"
              ><BattleIcon name="plus" />{$t("adminBattlesFrameNew")}</button
            >
          </div>
        </div>
      {/if}

      <div class="flex-1 flex min-h-0">
      <section class="flex-1 min-w-0 flex flex-col bg-[#f1e8db]">
        <div
          class="flex flex-wrap items-center gap-3 px-4 py-2 border-b border-[#34251c]/10"
        >
          <div class="flex border border-[#34251c]/15">
            {#each frames as frame, i (frame.tier)}
              <button
                onclick={() => {
                  frameIndex = i;
                  // Открытый наряд — про ТОТ чин. На соседнем он ничего не
                  // значит, как и на вкладке рамок.
                  presetOpen = null;
                  presetName = "";
                }}
                class="px-3 py-1 text-[11px] {frameIndex === i
                  ? 'bg-[#34251c] text-[#f8f1e7]'
                  : 'hover:bg-[#34251c]/5'}"
                >{frame.tier} · {frameName(frame, $lang)}</button
              >
            {/each}
          </div>

          <div class="flex border border-[#34251c]/15">
            <button
              onclick={stepBack}
              disabled={!history.length}
              title="{$t('adminBattlesUndo')} · ⌘Z"
              class="px-2.5 py-1 text-[11px] hover:bg-[#34251c]/5 disabled:opacity-30"
              >↺</button
            >
            <button
              onclick={stepOn}
              disabled={!ahead.length}
              title="{$t('adminBattlesRedo')} · ⇧⌘Z"
              class="px-2.5 py-1 text-[11px] hover:bg-[#34251c]/5 disabled:opacity-30"
              >↻</button
            >
          </div>

          <div class="ml-auto flex items-center gap-3">
            {#if dirty}
              <span
                class="flex items-center gap-1.5 text-[10px] uppercase tracking-[0.16em] text-[#8f2f22]"
              >
                <span class="w-1.5 h-1.5 rounded-full bg-[#c65f3c]"></span>
                {$t("adminBattlesUnsaved")}
              </span>
            {/if}
            <button
              onclick={saveFrames}
              disabled={saving}
              class="px-4 py-1.5 text-[10px] uppercase tracking-[0.16em] {dirty
                ? 'bg-[#34251c] text-[#f8f1e7]'
                : 'border border-[#34251c]/25'} disabled:opacity-40"
              >{$t("adminBattlesFramesSave")}</button
            >
          </div>
        </div>

        <!-- Стенд трёх величин. Ширины не круглые для красоты: это те самые
             числа, по которым карта делит себя сама (281 и 160), взятые по
             обе стороны от порогов. -->
        <div class="flex-1 overflow-auto p-8">
          <div class="flex flex-wrap items-start gap-8">
            {#each FACE_SIZES as size (size.px)}
              <div style="width:{size.px}px" class="flex-shrink-0">
                <p
                  class="mb-2 text-[9px] uppercase tracking-[0.16em] text-[#8a6a55]"
                >
                  {$t(size.label)} · {size.px}px
                </p>
                <BattleCard
                  card={frameSample}
                  {frames}
                  owned={true}
                  level={3}
                  isNew={true}
                  transition={false}
                  interactive={false}
                  rowsEditable={size.px === FACE_SIZES[0].px}
                  onEditStart={mark}
                  onRowMove={moveRow}
                  bind:rowHeld
                  onfit={(over) => noteFit("face", size.px, over)}
                />
                {#if (fitOver["face"]?.[size.px] ?? 0) > 0}
                  <p
                    class="mt-2 flex items-center gap-1.5 text-[10px] uppercase tracking-[0.16em] text-[#8f2f22]"
                  >
                    <span class="w-1.5 h-1.5 rounded-full bg-[#c65f3c]"></span>
                    {$t("adminBattlesFitOver")}
                    {Math.round(fitOver["face"][size.px])}px
                  </p>
                {/if}
              </div>
            {/each}
          </div>
        </div>
      </section>

      <aside
        class="w-[27rem] flex-shrink-0 border-l border-[#34251c]/10 overflow-y-auto"
        onpointerdowncapture={mark}
        onfocusincapture={mark}
      >
        {#if frames[frameIndex]}
          <div class="p-4">
          <details class="mb-3">
            <summary
              class="text-[10px] uppercase tracking-[0.16em] text-[#8a6a55] cursor-pointer"
              >{$t("adminBattlesHintOpen")}</summary
            >
            <p
              class="max-w-[62ch] mt-2 text-[11px] leading-relaxed italic text-[#8a6a55]"
            >
              {$t("adminBattlesRosterHint")}
            </p>
          </details>
          <!-- Ящик на полосу. Строку перетаскивают внутри ящика — это
               порядок, — и из ящика в ящик — это полоса. Полоса, в которой
               строке стоять нельзя, метки не показывает вовсе: список
               предлагает только то, что имеет смысл. То же делается прямо
               на карте; здесь второй вход, для точности и для того, что на
               карте закрыто резьбой. -->
          {#each SHEET_BANDS as band (band)}
            {@const rows = bandRows(band)}
            <div
              role="list"
              ondragover={(e) => {
                e.preventDefault();
                aimRowList(band, null);
              }}
              ondrop={(e) => {
                e.preventDefault();
                dropRowList();
              }}
              class="mb-2 border {rowOver?.band === band
                ? 'border-[#c65f3c]'
                : 'border-[#34251c]/12'}"
            >
              <p
                class="px-2 py-1 text-[9px] uppercase tracking-[0.16em] text-[#8a6a55] bg-[#34251c]/[0.04]"
              >
                {$t(SHEET_BAND_KEY[band])}
              </p>
              {#if !rows.length}
                <p class="px-2 py-2 text-[10px] italic text-[#8a6a55]">
                  {$t("adminBattlesRosterBandEmpty")}
                </p>
              {/if}
              {#each rows as row (row.slot)}
                <div
                  role="listitem"
                  draggable="true"
                  ondragstart={(e) => {
                    rowHeld = row.slot;
                    e.dataTransfer?.setData("text/plain", row.slot);
                  }}
                  ondragover={(e) => {
                    e.preventDefault();
                    e.stopPropagation();
                    aimRowList(band, seatBy(band, row.slot, e));
                  }}
                  ondragend={() => {
                    rowHeld = null;
                    rowOver = null;
                  }}
                  ondrop={(e) => {
                    e.preventDefault();
                    e.stopPropagation();
                    dropRowList();
                  }}
                  class="px-1.5 py-1.5 border-t border-[#34251c]/8 cursor-grab {rowHeld ===
                  row.slot
                    ? 'opacity-40'
                    : ''} {rowOver?.band === band &&
                  rowOver.before === row.slot
                    ? 'shadow-[inset_0_2px_0_0_#c65f3c]'
                    : ''}"
                >
                  <!-- Имя строкой, ступени под ним. В один ряд они не встают:
                       пять слов съедали всю ширину, и от названия оставалась
                       буква с многоточием — список, по которому нельзя узнать
                       ни одной строки. -->
                  <div class="flex items-center gap-2">
                    <span
                      class="text-[10px] text-[#8a6a55] select-none"
                      title={$t("adminBattlesRosterDrag")}>⠿</span
                    >
                    <span class="flex flex-col leading-none">
                      <button
                        onclick={() => resheet(row.slot, -1)}
                        title={$t("adminBattlesStackUp")}
                        class="px-1 text-[8px] text-[#8a6a55] hover:text-[#34251c]"
                        >▲</button
                      >
                      <button
                        onclick={() => resheet(row.slot, 1)}
                        title={$t("adminBattlesStackDown")}
                        class="px-1 text-[8px] text-[#8a6a55] hover:text-[#34251c]"
                        >▼</button
                      >
                    </span>
                    <span
                      class="flex-1 min-w-0 flex items-center gap-1.5 text-[11px] {row.show ===
                      'never'
                        ? 'text-[#8a6a55] line-through'
                        : ''}"
                    >
                      <!-- Знак у строки-числа. Список описи — это пятнадцать
                           строк подряд, и «Броня» от «Оберега» в нём отличаются
                           одной буквой; на карте они отличаются знаком, и стол,
                           который его не показывает, заставляет хранителя
                           узнавать свою же строку по памяти. У строк-слов знака
                           нет, и пустого места под него тоже: `flex` сдвигает
                           имя к самому ⠿. -->
                      {#if sheetSlotMark(row.slot)}
                        <span class="shrink-0 text-[#8a6a55]"
                          ><BattleIcon
                            name={sheetSlotMark(row.slot) ?? ''}
                            size={11}
                            weight={1.4}
                          /></span
                        >
                      {/if}
                      <span class="min-w-0 truncate">{$t(SHEET_SLOT_KEY[row.slot])}</span>
                    </span>
                  </div>
                  <!-- Пять ступеней, а не тумблер: разница между полкой и
                       клеткой боя — не «бой», а ширина. Четыре говорят, с
                       какой величины строку видно, пятая — до какой. -->
                  <div class="flex mt-1 ml-[1.55rem] border border-[#34251c]/15">
                    {#each SHEET_SHOWS as show (show)}
                      <button
                        onclick={() => (row.show = show)}
                        title={$t(SHEET_SHOW_KEY[show])}
                        class="flex-1 px-1 py-0.5 text-[9px] uppercase tracking-[0.06em] {row.show ===
                        show
                          ? 'bg-[#34251c] text-[#f8f1e7]'
                          : 'hover:bg-[#34251c]/5'}"
                        >{$t(SHEET_SHOW_SHORT[show])}</button
                      >
                    {/each}
                  </div>
                </div>
              {/each}
              {#if rowOver?.band === band && rowOver.before === null}
                <div class="h-0.5 bg-[#c65f3c]"></div>
              {/if}
            </div>
          {/each}
          <button
            onclick={resetSheet}
            class="mt-3 px-3 py-1.5 text-[10px] uppercase tracking-[0.16em] border border-[#34251c]/20 hover:bg-[#34251c]/5"
            >{$t("adminBattlesRosterReset")}</button
          >

          <!-- Кегль и чернила. Множители, а не размеры: размеры карта
               считает из своей ширины, и рамка, назначающая пиксели,
               отняла бы у неё ровно то, ради чего она их считает. -->
          <div class="mt-5 pt-4 border-t border-[#34251c]/10 flex flex-wrap gap-5">
            <label class="block w-44">
              <span
                class="block mb-1 text-[9px] uppercase tracking-[0.16em] text-[#8a6a55]"
                >{$t("adminBattlesTypeScale")} · {(
                  frames[frameIndex].typeScale || 1
                ).toFixed(2)}</span
              >
              <input
                type="range"
                min="0.75"
                max="1.5"
                step="0.01"
                value={frames[frameIndex].typeScale || 1}
                oninput={(e) =>
                  (frames[frameIndex].typeScale = Number(
                    e.currentTarget.value,
                  ))}
                class="w-full"
              />
            </label>
            <label class="block w-44">
              <span
                class="block mb-1 text-[9px] uppercase tracking-[0.16em] text-[#8a6a55]"
                >{$t("adminBattlesInkFade")} · {(
                  frames[frameIndex].inkFade || 1
                ).toFixed(2)}</span
              >
              <input
                type="range"
                min="0.5"
                max="1.6"
                step="0.01"
                value={frames[frameIndex].inkFade || 1}
                oninput={(e) =>
                  (frames[frameIndex].inkFade = Number(
                    e.currentTarget.value,
                  ))}
                class="w-full"
              />
            </label>
          </div>
          </div>
        {/if}
      </aside>
      </div>
    </div>
  {:else if view === "bench"}
    <!--
      ── Стол хранителя ────────────────────────────────────────────────────
      Доску рисует тот же `BattleScene`, что и комната гостей: второй
      отрисовщик неизбежно разошёлся бы с первым, и стол начал бы врать ровно
      про то, что на нём проверяют.
    -->
    <div class="flex-1 flex min-h-0">
      <!-- ── Полка этюдов ─────────────────────────────────────────────────
           То, что оставили. Щелчок раскладывает этюд на столе — вместе с
           расстановкой, а не рядом с ней. -->
      <aside
        class="w-56 flex-shrink-0 flex flex-col border-r border-[#34251c]/10"
      >
        <div class="p-3 border-b border-[#34251c]/10">
          <button
            onclick={() => openEtude(null)}
            class="w-full px-3 py-1.5 text-[10px] uppercase tracking-[0.16em] border border-[#34251c]/20 hover:bg-[#34251c]/5"
            >{$t("adminBattlesEtudeNew")}</button
          >
        </div>
        <div class="flex-1 overflow-y-auto">
          {#if !challenges.length}
            <p class="p-3 text-xs italic text-[#5f4636]">
              {$t("adminBattlesEtudeEmpty")}
            </p>
          {:else}
            <p
              class="px-3 py-2 text-[9px] uppercase tracking-[0.16em] text-[#8a6a55]"
            >
              {$t("adminBattlesDragHint")}
            </p>
            <ul class="pb-4">
              {#each challenges as challenge, i (challenge.id)}
                <li
                  draggable="true"
                  ondragstart={() => (etudeDragFrom = i)}
                  ondragover={(e) => {
                    e.preventDefault();
                    etudeDragOver = i;
                  }}
                  ondragleave={() => {
                    if (etudeDragOver === i) etudeDragOver = null;
                  }}
                  ondrop={(e) => {
                    e.preventDefault();
                    onEtudeDrop(i);
                  }}
                  ondragend={() => {
                    etudeDragFrom = null;
                    etudeDragOver = null;
                  }}
                  class="border-b border-[#34251c]/5 {etudeDragOver === i
                    ? 'bg-[#c65f3c]/10'
                    : ''} {etudeDragFrom === i ? 'opacity-40' : ''}"
                >
                  <button
                    onclick={() => openEtude(challenge)}
                    class="w-full text-left px-3 py-2.5 flex gap-2 items-start hover:bg-[#34251c]/[0.04] {etudeId ===
                    challenge.id
                      ? 'bg-[#34251c]/[0.06]'
                      : ''}"
                  >
                    <span
                      class="mt-1.5 w-1.5 h-1.5 rounded-full flex-shrink-0 {STATUS_TONE[
                        challenge.status
                      ]}"
                    ></span>
                    <span class="min-w-0 flex-1">
                      <span
                        class="block text-[13px] leading-snug truncate"
                        style="font-family: 'Cormorant Garamond', Georgia, serif;"
                      >
                        {etudeTitleOf(challenge)}
                      </span>
                      <span class="block text-[10px] text-[#8a6a55]">
                        {challenge.playerSide === "deck"
                          ? $t("adminBattlesEtudeSideDeck")
                          : $t("adminBattlesEtudeSideScripted")}
                        · {challenge.botDepth >= 2
                          ? $t("adminBattlesHandSearching")
                          : $t("adminBattlesHandGreedy")}
                        {#if challenge.rewardDust > 0}
                          · {challenge.rewardDust}
                        {/if}
                      </span>
                    </span>
                  </button>
                </li>
              {/each}
            </ul>
          {/if}
        </div>
      </aside>

      <div class="flex-1 overflow-y-auto p-6 min-w-0">
        <details class="mb-1">
          <summary
            class="text-[10px] uppercase tracking-[0.16em] text-[#8a6a55] cursor-pointer"
            >{$t("adminBattlesHintOpen")}</summary
          >
          <p class="max-w-[62ch] mt-2 text-xs leading-relaxed text-[#5f4636]">
            {$t("adminBattlesBenchHint")}
          </p>
        </details>
        <p class="max-w-[62ch] mb-5 text-[11px] leading-relaxed text-[#8a6a55]">
          {$t("adminBattlesBenchNoHealth")}
        </p>

        <details class="border-b border-[#34251c]/10">
          <summary
            class="px-4 py-2.5 text-[10px] uppercase tracking-[0.16em] text-[#8a6a55] cursor-pointer"
            >{$t("adminBattlesRates")}</summary
          >
          <div class="px-4 pb-4">
            <!-- Ставки начисления, подарок новичку и часы. Это настройки
                 КОМНАТЫ, а не чина: рама решает, как карта выглядит, а здесь
                 решают, по чему она достаётся и когда. На вкладке рамок они
                 стояли исторически, и хранитель, пришедший красить бумагу,
                 листал мимо них курсы пыли. -->
            <div class="mb-8 pb-6 border-b border-[#34251c]/10">
              <p
                class="mb-1 text-[10px] uppercase tracking-[0.16em] text-[#8a6a55]"
              >
                {$t("adminBattlesRates")}
              </p>
              <details class="mb-3">
                <summary
                  class="text-[10px] uppercase tracking-[0.16em] text-[#8a6a55] cursor-pointer"
                  >{$t("adminBattlesHintOpen")}</summary
                >
                <p
                  class="max-w-[62ch] mt-2 text-[11px] leading-relaxed italic text-[#8a6a55]"
                >
                  {$t("adminBattlesRatesHint")}
                </p>
              </details>
              <div class="flex flex-wrap items-end gap-3">
                {#each [{ key: "liked" as const, label: $t("adminBattlesRateLiked") }, { key: "seen" as const, label: $t("adminBattlesRateSeen") }, { key: "read" as const, label: $t("adminBattlesRateRead") }] as row (row.key)}
                  <label class="block w-40">
                    <span
                      class="block mb-1 text-[9px] uppercase tracking-[0.16em] text-[#8a6a55]"
                      >{row.label}</span
                    >
                    <input
                      type="number"
                      min="0"
                      value={dustRates[row.key]}
                      oninput={(e) =>
                        (dustRates[row.key] = Math.max(
                          0,
                          Math.round(Number(e.currentTarget.value) || 0),
                        ))}
                      onfocus={selectOnFocus}
                      onwheel={blurOnWheel}
                      class="w-full px-2 py-1.5 text-sm bg-transparent border border-[#34251c]/15 outline-none focus:border-[#34251c]/35"
                    />
                  </label>
                {/each}
                <button
                  type="button"
                  disabled={ratesSaving}
                  onclick={saveDustRates}
                  class="px-3 py-1.5 text-[10px] uppercase tracking-[0.16em] border border-[#34251c]/25 hover:bg-[#34251c]/5 disabled:opacity-40"
                  >{$t("adminBattlesRatesSave")}</button
                >
              </div>
            </div>

            <!-- Дар первого входа. Ставки говорят, что дом платит за внимание;
                 дар говорит, с чего человек начинает, когда внимания ещё нет. -->
            <div class="mb-8 pb-6 border-b border-[#34251c]/10">
              <p
                class="mb-1 text-[10px] uppercase tracking-[0.16em] text-[#8a6a55]"
              >
                {$t("adminBattlesGift")}
              </p>
              <details class="mb-3">
                <summary
                  class="text-[10px] uppercase tracking-[0.16em] text-[#8a6a55] cursor-pointer"
                  >{$t("adminBattlesHintOpen")}</summary
                >
                <p
                  class="max-w-[62ch] mt-2 text-[11px] leading-relaxed italic text-[#8a6a55]"
                >
                  {$t("adminBattlesGiftHint")}
                </p>
              </details>
              <div class="flex flex-wrap items-end gap-3">
                {#each [{ key: "dust" as const, label: $t("adminBattlesGiftDust") }, { key: "feed" as const, label: $t("adminBattlesGiftFeed") }] as row (row.key)}
                  <label class="block w-40">
                    <span
                      class="block mb-1 text-[9px] uppercase tracking-[0.16em] text-[#8a6a55]"
                      >{row.label}</span
                    >
                    <input
                      type="number"
                      min="0"
                      value={gift[row.key]}
                      oninput={(e) =>
                        (gift[row.key] = Math.max(
                          0,
                          Math.round(Number(e.currentTarget.value) || 0),
                        ))}
                      onfocus={selectOnFocus}
                      onwheel={blurOnWheel}
                      class="w-full px-2 py-1.5 text-sm bg-transparent border border-[#34251c]/15 outline-none focus:border-[#34251c]/35"
                    />
                  </label>
                {/each}
                <button
                  type="button"
                  disabled={giftSaving}
                  onclick={saveGift}
                  class="px-3 py-1.5 text-[10px] uppercase tracking-[0.16em] border border-[#34251c]/25 hover:bg-[#34251c]/5 disabled:opacity-40"
                  >{$t("adminBattlesGiftSave")}</button
                >
              </div>
            </div>

            <!-- Часы дома. Одно число, от которого зависит, когда у человека
                 наступает «завтра» в повторяющихся поручениях. -->
            <div class="mb-8 pb-6 border-b border-[#34251c]/10">
              <p
                class="mb-1 text-[10px] uppercase tracking-[0.16em] text-[#8a6a55]"
              >
                {$t("adminBattlesClock")}
              </p>
              <details class="mb-3">
                <summary
                  class="text-[10px] uppercase tracking-[0.16em] text-[#8a6a55] cursor-pointer"
                  >{$t("adminBattlesHintOpen")}</summary
                >
                <p
                  class="max-w-[62ch] mt-2 text-[11px] leading-relaxed italic text-[#8a6a55]"
                >
                  {$t("adminBattlesClockHint")}
                </p>
              </details>
              <div class="flex flex-wrap items-end gap-3">
                <label class="block w-40">
                  <span
                    class="block mb-1 text-[9px] uppercase tracking-[0.16em] text-[#8a6a55]"
                    >{$t("adminBattlesClockOffset")}</span
                  >
                  <input
                    type="number"
                    step="30"
                    value={clock.offsetMin}
                    oninput={(e) =>
                      (clock.offsetMin = Math.round(
                        Number(e.currentTarget.value) || 0,
                      ))}
                    onfocus={selectOnFocus}
                    onwheel={blurOnWheel}
                    class="w-full px-2 py-1.5 text-sm bg-transparent border border-[#34251c]/15 outline-none focus:border-[#34251c]/35"
                  />
                </label>
                <p class="pb-1.5 text-[11px] text-[#8a6a55]">
                  {$t("adminBattlesClockNow")}
                  {new Date(Date.now() + (clock.offsetMin + new Date().getTimezoneOffset()) * 60000).toLocaleString(pick($lang, { en: "en-GB", ru: "ru-RU", uk: "uk-UA", es: "es-ES", de: "de-DE", it: "it-IT" }))}
                </p>
                <button
                  type="button"
                  disabled={clockSaving}
                  onclick={saveClock}
                  class="px-3 py-1.5 text-[10px] uppercase tracking-[0.16em] border border-[#34251c]/25 hover:bg-[#34251c]/5 disabled:opacity-40"
                  >{$t("adminBattlesClockSave")}</button
                >
              </div>
            </div>
          </div>
        </details>

        {@render etudeMeta(false)}

        {#if benchComplaint}
          <p class="mb-4 text-xs text-[#8f2f22]">{benchComplaint}</p>
        {/if}

        <div class="flex flex-wrap gap-8 items-start">
          <!-- Расстановка. Клетка — это просто выпадающий список: перетаскивание
               здесь ничего не проверяет, а сломать может. Лежит ВДОЛЬ, как поле
               в бою: своя половина слева, хранителя справа, ряды сверху вниз —
               те же, что видит гость. -->
          <div class="max-w-full overflow-x-auto">
            <p
              class="mb-2 text-[10px] uppercase tracking-[0.16em] text-[#8a6a55]"
            >
              {$t("adminBattlesBenchPlace")} · {benchField.width} × {benchField.depth}
            </p>
            {#each Array.from({ length: BENCH_WIDTH }, (_, x) => x) as x (x)}
              <div class="flex gap-1 mb-1">
                {#each Array.from({ length: BENCH_DEPTH }, (_, i) => BENCH_DEPTH - 1 - i) as y (y)}
                  <select
                    value={benchBoard[`${x},${y}`] ?? ""}
                    onchange={(e) => {
                      const slug = e.currentTarget.value;
                      const next = { ...benchBoard };
                      if (slug) next[`${x},${y}`] = slug;
                      else delete next[`${x},${y}`];
                      benchBoard = next;
                    }}
                    class="w-[5.5rem] flex-shrink-0 px-1 py-1 text-[11px] bg-transparent border border-[#34251c]/15 outline-none focus:border-[#34251c]/35 {y ===
                    benchField.depth - 1
                      ? 'ml-3'
                      : ''}"
                  >
                    <option value="">·</option>
                    <!-- Карта, снятая с полки после того, как этюд был
                         сохранён, осталась бы без своей строки и пропала из
                         списка молча. Ей даётся строка с пометкой: убрать её
                         должен хранитель, а не выпадающий список. -->
                    {#if gone(benchBoard[`${x},${y}`] ?? "")}
                      {@const slug = benchBoard[`${x},${y}`]}
                      <option value={slug}
                        >{benchTitle(slug)} — {$t(
                          "adminBattlesEtudeGoneShort",
                        )}</option
                      >
                    {/if}
                    {#each benchable as c (c.id)}
                      <option value={c.slug}>{localized(c, "title", $lang)}</option>
                    {/each}
                  </select>
                {/each}
              </div>
            {/each}
            <p
              class="mt-1 text-[10px] uppercase tracking-[0.16em] text-[#8a6a55]"
            >
              ← {$t("adminBattlesBenchGuestHalf")} · {$t(
                "adminBattlesBenchKeeperHalf",
              )} →
            </p>
          </div>

          <!-- Местность правится на своей вкладке, кистью по доске. Здесь —
               только сколько её и одна дверь туда: второй редактор той же
               земли разошёлся бы с первым. -->
          <div class="w-[12rem]">
            <p
              class="mb-2 text-[10px] uppercase tracking-[0.16em] text-[#8a6a55]"
            >
              {$t("adminBattlesBenchTerrain")} · {terrainCount}
            </p>
            <button
              onclick={() => (view = "field")}
              class="px-3 py-1.5 text-[10px] uppercase tracking-[0.16em] border border-[#34251c]/20 hover:bg-[#34251c]/5"
              >{$t("adminBattlesFieldOpen")}</button
            >
            {#if wallUnderBody}
              <p class="mt-2 text-[11px] text-[#8f2f22]">
                {$t("adminBattlesTerrainWallUnderBody")}
              </p>
            {/if}
          </div>

          {@render etudeHands()}

          {@render etudePlay()}
        </div>

        {@render etudeLog()}
      </div>
    </div>
  {:else if view === "hand"}
    <!--
      ── Из рук ────────────────────────────────────────────────────────────
      Единственный способ, каким в доме появляется корм. Не настройка комнаты
      (те живут при рамках), а поступок, обращённый к одному человеку, —
      поэтому своя комната, а не строка среди ставок.
    -->
    <div class="flex-1 overflow-y-auto p-6">
      <details class="mb-6">
        <summary
          class="text-[10px] uppercase tracking-[0.16em] text-[#8a6a55] cursor-pointer"
          >{$t("adminBattlesHintOpen")}</summary
        >
        <p class="max-w-[62ch] mt-2 text-xs leading-relaxed text-[#5f4636]">
          {$t("adminBattlesHandHint")}
        </p>
        <p
          class="max-w-[62ch] mt-2 text-[11px] leading-relaxed italic text-[#8a6a55]"
        >
          {$t("adminBattlesHandNoteHint")}
        </p>
      </details>

      <div class="max-w-xl">
        <!-- Кому. Поиск, а не длинный список: гостей больше, чем помещается. -->
        <label
          for="hand-who"
          class="block mb-1 text-[9px] uppercase tracking-[0.16em] text-[#8a6a55]"
          >{$t("adminBattlesHandWho")}</label
        >
        <div class="flex gap-2">
          <input
            id="hand-who"
            bind:value={guestQuery}
            onkeydown={(e) => {
              if (e.key === "Enter") {
                e.preventDefault();
                void findGuests();
              }
            }}
            placeholder={$t("adminBattlesHandSearch")}
            class="flex-1 px-2 py-1.5 text-xs bg-transparent border border-[#34251c]/15 outline-none focus:border-[#34251c]/35"
          />
          <button
            type="button"
            onclick={findGuests}
            class="px-3 py-1.5 text-[10px] uppercase tracking-[0.16em] border border-[#34251c]/20 hover:bg-[#34251c]/5"
            >{$t("adminBattlesHandFind")}</button
          >
        </div>

        {#if guests.length}
          <ul class="mt-2 max-h-52 overflow-y-auto border border-[#34251c]/10">
            {#each guests as guest (guest.id)}
              <li class="border-b border-[#34251c]/5 last:border-b-0">
                <button
                  type="button"
                  onclick={() => chooseGuest(guest)}
                  class="w-full text-left px-3 py-2 text-xs hover:bg-[#34251c]/[0.04] {guestChosen?.id ===
                  guest.id
                    ? 'bg-[#34251c]/[0.06]'
                    : ''}"
                >
                  <span
                    style="font-family: 'Cormorant Garamond', Georgia, serif;"
                    >{guest.displayName}</span
                  >
                  <span class="block text-[10px] text-[#8a6a55]"
                    >{guest.email}</span
                  >
                </button>
              </li>
            {/each}
          </ul>
        {/if}

        {#if guestChosen}
          <p class="mt-4 text-xs text-[#5f4636]">
            {$t("adminBattlesHandTo")}
            <b style="font-family: 'Cormorant Garamond', Georgia, serif;"
              >{guestChosen.displayName}</b
            >
          </p>

          <!-- Что у гостя сейчас. Без этого выдача — действие вслепую: не видно
               ни что уже было, ни что изменилось. Это ровно то, что видит сам
               гость, а не второй отчёт, который может с ним разойтись. -->
          {#if guestHas}
            <div
              class="mt-2 flex flex-wrap items-center gap-x-5 gap-y-1 text-xs text-[#5f4636]"
            >
              <span>
                {$t("battlesCoinDust")}:
                <b class="tabular-nums">{guestHas.dust}</b>
                {#if guestHas.dust !== 0}
                  <button
                    type="button"
                    onclick={() => zeroCoin("dust")}
                    class="ml-1 text-[10px] uppercase tracking-[0.14em] text-[#8a6a55] hover:text-[#c65f3c] underline"
                    >{$t("adminBattlesZero")}</button
                  >
                {/if}
              </span>
              <span>
                {$t("battlesCoinFeed")}:
                <b class="tabular-nums">{guestHas.feed}</b>
                {#if guestHas.feed !== 0}
                  <button
                    type="button"
                    onclick={() => zeroCoin("feed")}
                    class="ml-1 text-[10px] uppercase tracking-[0.14em] text-[#8a6a55] hover:text-[#c65f3c] underline"
                    >{$t("adminBattlesZero")}</button
                  >
                {/if}
              </span>
              <span
                >{$t("adminBattlesGuestCards")}:
                <b class="tabular-nums">{guestHas.owned.length}</b></span
              >
            </div>
          {/if}

          <!-- Прямая выдача карт. Отдельно от монет, потому что это не покупка:
               кошелёк не трогается, цена не проверяется. Нужна, чтобы привести
               собрание в состояние, в котором игру можно проверить. -->
          <div class="mt-5 pt-4 border-t border-[#34251c]/10">
            <p
              class="mb-1 text-[10px] uppercase tracking-[0.16em] text-[#8a6a55]"
            >
              {$t("adminBattlesGive")}
            </p>
            <details class="mb-3">
              <summary
                class="text-[10px] uppercase tracking-[0.16em] text-[#8a6a55] cursor-pointer"
                >{$t("adminBattlesHintOpen")}</summary
              >
              <p
                class="max-w-[62ch] mt-2 text-[11px] leading-relaxed italic text-[#8a6a55]"
              >
                {$t("adminBattlesGiveHint")}
              </p>
            </details>
            <div class="flex flex-wrap items-end gap-3">
              <label class="block w-32">
                <span
                  class="block mb-1 text-[9px] uppercase tracking-[0.16em] text-[#8a6a55]"
                  >{$t("adminBattlesGiveLevel")}</span
                >
                <select
                  bind:value={giveLevel}
                  class="w-full px-2 py-1.5 text-xs bg-transparent border border-[#34251c]/15 outline-none focus:border-[#34251c]/35"
                >
                  {#each TIERS as step (step)}
                    <option value={step}>{step}</option>
                  {/each}
                </select>
              </label>
              <button
                type="button"
                disabled={giving}
                onclick={giveAllCards}
                class="px-3 py-1.5 text-[10px] uppercase tracking-[0.16em] bg-[#34251c] text-[#f8f1e7] disabled:opacity-40"
                >{$t("adminBattlesGiveAll")}</button
              >
              <button
                type="button"
                disabled={giving || !guestHas?.owned.length}
                onclick={takeAllCards}
                class="px-3 py-1.5 text-[10px] uppercase tracking-[0.16em] border border-[#34251c]/25 disabled:opacity-40"
                >{$t("adminBattlesTakeAll")}</button
              >
            </div>
          </div>
        {/if}

        <!-- Заготовки дел. Названы гостю на полке — значит, и выдаваться должны
             тем же числом и теми же словами, иначе полка обещает одно, а книга
             показывает другое. -->
        {#if deeds.length}
          <div class="mt-5">
            <p class="mb-1 text-[9px] uppercase tracking-[0.16em] text-[#8a6a55]">
              {$t("adminBattlesDeeds")}
            </p>
            <div class="flex flex-wrap gap-2">
              {#each deeds as deed (deed.id)}
                <button
                  type="button"
                  onclick={() => takeDeed(deed)}
                  class="px-2.5 py-1 text-[11px] border border-[#34251c]/20 hover:bg-[#34251c]/5"
                >
                  {localized(deed, "title", $lang)}
                  <span class="ml-1 text-[#6f3b24]">{deed.amount}</span>
                </button>
              {/each}
            </div>
          </div>
        {/if}

        <div class="mt-4 flex flex-wrap items-end gap-3">
          <label class="block w-40">
            <span
              class="block mb-1 text-[9px] uppercase tracking-[0.16em] text-[#8a6a55]"
              >{$t("adminBattlesHandCoin")}</span
            >
            <select
              bind:value={grantCoin}
              class="w-full px-2 py-1.5 text-xs bg-transparent border border-[#34251c]/15 outline-none focus:border-[#34251c]/35"
            >
              <option value="feed">{$t("battlesCoinFeed")}</option>
              <option value="dust">{$t("battlesCoinDust")}</option>
            </select>
          </label>
          <label class="block w-32">
            <span
              class="block mb-1 text-[9px] uppercase tracking-[0.16em] text-[#8a6a55]"
              >{$t("adminBattlesHandAmount")}</span
            >
            <input
              type="number"
              bind:value={grantAmount}
              onfocus={selectOnFocus}
              onwheel={blurOnWheel}
              class="w-full px-2 py-1.5 text-xs bg-transparent border border-[#34251c]/15 outline-none focus:border-[#34251c]/35"
            />
          </label>
        </div>

        <label class="block mt-3">
          <span
            class="block mb-1 text-[9px] uppercase tracking-[0.16em] text-[#8a6a55]"
            >{$t("adminBattlesHandNote")}</span
          >
          <textarea
            bind:value={grantNote}
            rows="2"
            placeholder={$t("adminBattlesHandNotePlaceholder")}
            class="w-full px-2 py-1.5 text-xs bg-transparent border border-[#34251c]/15 outline-none focus:border-[#34251c]/35"
          ></textarea>
        </label>

        <button
          type="button"
          disabled={!grantReady || granting}
          onclick={giveByHand}
          class="mt-3 px-3 py-1.5 text-[10px] uppercase tracking-[0.16em] bg-[#34251c] text-[#f8f1e7] disabled:opacity-40"
          >{granting
            ? $t("adminBattlesHandGiving")
            : $t("adminBattlesHandGive")}</button
        >

        <!-- Минус — не штраф, а поправка: книга неизменяема, и ошибка правится
             обратной строкой, а не правкой строки, которая была неверна. -->
        <p class="mt-4 max-w-[62ch] text-[11px] leading-relaxed text-[#8a6a55]">
          {$t("adminBattlesHandMinusNote")}
        </p>
      </div>
    </div>
  {:else if view === "field"}
    <!-- Этюд целиком на одной странице: доска с городом и проверкой сверху,
         под ней — записка, награда, правила, руки сторон и пробная партия.
         Те же фрагменты, что на «Столе», а не их копии. -->
    <div class="flex-1 overflow-y-auto min-w-0">
    <BattleFieldDesk
      {challenges}
      {etudeId}
      bind:titleRu={etudeTitleRu}
      bind:titleEn={etudeTitleEn}
      bind:titleUk={etudeTitleUk}
      bind:titleEs={etudeTitleEs}
      bind:titleDe={etudeTitleDe}
      bind:titleIt={etudeTitleIt}
      bind:board={benchBoard}
      bind:terrain={benchTerrain}
      bind:background={benchBackground}
      bind:side={etudeSide}
      field={benchField}
      cards={benchable}
      {saving}
      titleOf={etudeTitleOf}
      onopen={openEtude}
      onsave={saveEtude}
      onresize={resizeField}
      changed={etudeChanged}
      tools={siegeTools}
      cardTools={cardMarks}
    />
      <div class="px-5 pb-10">
        <section class="pt-5 border-t border-[#34251c]/10">
          <p class="mb-3 text-[10px] uppercase tracking-[0.16em] text-[#8a6a55]">
            {$t("adminBattlesEtudeSection")}
          </p>
          {@render etudeMeta(true)}
        </section>
        <section class="pt-5 border-t border-[#34251c]/10">
          <p class="mb-3 text-[10px] uppercase tracking-[0.16em] text-[#8a6a55]">
            {$t("adminBattlesFieldPlay")}
          </p>
          {#if benchComplaint}
            <p class="mb-4 text-xs text-[#8f2f22]">{benchComplaint}</p>
          {/if}
          <div class="flex flex-wrap gap-8 items-start">
            {@render etudeHands()}
            {@render etudePlay()}
          </div>
          {@render etudeLog()}
        </section>
      </div>
    </div>
  {:else if view === "matches"}
    <!--
      ── Сыгранные партии ──────────────────────────────────────────────────
      Три взгляда на одно и то же, от общего к частному: чем кончаются этюды,
      какие карты выходят на поле и что с ними случается, и наконец сами
      партии списком. Разбор считается по ЗАМОРОЖЕННОЙ расстановке каждой
      партии: карта могла быть с тех пор переписана, а выиграла та, что стояла
      на доске.
    -->
    <div class="flex-1 overflow-y-auto p-6">
      <div class="flex items-baseline gap-3 mb-1">
        <p class="text-[10px] uppercase tracking-[0.16em] text-[#8a6a55]">
          {$t("adminBattlesMatches")}
        </p>
        <button
          type="button"
          onclick={loadMatches}
          disabled={matchesBusy}
          class="text-[10px] uppercase tracking-[0.16em] text-[#6f3b24] underline disabled:opacity-40"
          >{$t("adminBattlesMatchesRefresh")}</button
        >
      </div>
      <details class="mb-6">
        <summary
          class="text-[10px] uppercase tracking-[0.16em] text-[#8a6a55] cursor-pointer"
          >{$t("adminBattlesHintOpen")}</summary
        >
        <p class="max-w-[70ch] mt-2 text-xs leading-relaxed text-[#5f4636]">
          {$t("adminBattlesMatchesHint")}
        </p>
      </details>

      {#if matchesBusy && !matches}
        <p class="text-xs text-[#5f4636]">…</p>
      {:else if !matches || !matches.rows.length}
        <p class="text-xs italic text-[#5f4636]">
          {$t("adminBattlesMatchesEmpty")}
        </p>
      {:else}
        <!-- ── Чем кончаются этюды ──────────────────────────────────────── -->
        <p class="mb-2 text-[10px] uppercase tracking-[0.16em] text-[#8a6a55]">
          {$t("adminBattlesByChallenge")}
        </p>
        <table class="w-full mb-8 text-xs border-collapse">
          <thead class="text-[10px] uppercase tracking-[0.14em] text-[#8a6a55]">
            <tr class="border-b border-[#34251c]/15">
              <th class="py-1.5 text-left font-normal"
                >{$t("adminBattlesEtude")}</th
              >
              <th class="py-1.5 text-right font-normal"
                >{$t("adminBattlesPlayed")}</th
              >
              <th class="py-1.5 text-right font-normal"
                >{$t("adminBattlesGuestWon")}</th
              >
              <th class="py-1.5 text-right font-normal"
                >{$t("adminBattlesKeeperWon")}</th
              >
              <th class="py-1.5 text-right font-normal"
                >{$t("adminBattlesDraws")}</th
              >
              <th class="py-1.5 text-right font-normal"
                >{$t("adminBattlesUnfinished")}</th
              >
              <th class="py-1.5 text-right font-normal"
                >{$t("adminBattlesGuestShare")}</th
              >
            </tr>
          </thead>
          <tbody>
            {#each matches.byChallenge as row (row.challengeId ?? "none")}
              <tr class="border-b border-[#34251c]/5">
                <td
                  class="py-1.5"
                  style="font-family: 'Cormorant Garamond', Georgia, serif;"
                >
                  {row.challengeId
                    ? tallyTitle(row)
                    : $t("adminBattlesNoEtude")}
                </td>
                <td class="py-1.5 text-right tabular-nums">{row.played}</td>
                <td class="py-1.5 text-right tabular-nums">{row.guestWon}</td>
                <td class="py-1.5 text-right tabular-nums">{row.keeperWon}</td>
                <td class="py-1.5 text-right tabular-nums">{row.draws}</td>
                <td class="py-1.5 text-right tabular-nums text-[#8a6a55]"
                  >{row.unfinished}</td
                >
                <td class="py-1.5 text-right tabular-nums">
                  {share(
                    row.guestWon,
                    row.guestWon + row.keeperWon + row.draws,
                  )}
                </td>
              </tr>
            {/each}
          </tbody>
        </table>

        <!-- ── Что случается с картами ──────────────────────────────────── -->
        <p class="mb-1 text-[10px] uppercase tracking-[0.16em] text-[#8a6a55]">
          {$t("adminBattlesByCard")}
        </p>
        <details class="mb-2">
          <summary
            class="text-[10px] uppercase tracking-[0.16em] text-[#8a6a55] cursor-pointer"
            >{$t("adminBattlesHintOpen")}</summary
          >
          <p
            class="max-w-[70ch] mt-2 text-[11px] leading-relaxed italic text-[#8a6a55]"
          >
            {$t("adminBattlesByCardHint")}
          </p>
        </details>
        <table class="w-full mb-8 text-xs border-collapse">
          <thead class="text-[10px] uppercase tracking-[0.14em] text-[#8a6a55]">
            <tr class="border-b border-[#34251c]/15">
              <th class="py-1.5 text-left font-normal"
                >{$t("adminBattlesCardsView")}</th
              >
              <th class="py-1.5 text-right font-normal"
                >{$t("adminBattlesPlayed")}</th
              >
              <th class="py-1.5 text-right font-normal"
                >{$t("adminBattlesWon")}</th
              >
              <th class="py-1.5 text-right font-normal"
                >{$t("adminBattlesLost")}</th
              >
              <th class="py-1.5 text-right font-normal"
                >{$t("adminBattlesDraws")}</th
              >
              <th class="py-1.5 text-right font-normal"
                >{$t("adminBattlesWinShare")}</th
              >
            </tr>
          </thead>
          <tbody>
            {#each matches.byCard as row (row.slug)}
              <tr class="border-b border-[#34251c]/5">
                <td
                  class="py-1.5"
                  style="font-family: 'Cormorant Garamond', Georgia, serif;"
                  >{tallyTitle(row)}</td
                >
                <td class="py-1.5 text-right tabular-nums">{row.played}</td>
                <td class="py-1.5 text-right tabular-nums">{row.won}</td>
                <td class="py-1.5 text-right tabular-nums">{row.lost}</td>
                <td class="py-1.5 text-right tabular-nums">{row.draws}</td>
                <td class="py-1.5 text-right tabular-nums"
                  >{share(row.won, row.played)}</td
                >
              </tr>
            {/each}
          </tbody>
        </table>

        <!-- ── Пересмотр ────────────────────────────────────────────────
             Стоит НАД списком, а не под ним: список длинный, и доска,
             открывшаяся где-то внизу, осталась бы незамеченной. -->
        {#if replay && replayId}
          <div class="mb-8 p-4 border border-[#34251c]/15 bg-[#34251c]/[0.02]">
            <div class="flex flex-wrap items-center gap-2 mb-3">
              <span
                class="text-[10px] uppercase tracking-[0.16em] text-[#8a6a55]"
              >
                {$t("adminBattlesReviewStep")}
                {replay.upto} / {replay.total}
              </span>
              <div class="flex gap-1">
                {#each [{ label: "⏮", to: 0, off: replay.upto === 0 }, { label: "‹", to: replay.upto - 1, off: replay.upto === 0 }, { label: "›", to: replay.upto + 1, off: replay.upto >= replay.total }, { label: "⏭", to: replay.total, off: replay.upto >= replay.total }] as step (step.label)}
                  <button
                    type="button"
                    disabled={replayBusy || step.off}
                    onclick={() => stepTo(replayId!, step.to)}
                    class="px-2.5 py-1 text-xs border border-[#34251c]/20 hover:bg-[#34251c]/5 disabled:opacity-30"
                    >{step.label}</button
                  >
                {/each}
              </div>
              <button
                type="button"
                onclick={closeReplay}
                class="ml-auto text-[10px] uppercase tracking-[0.16em] text-[#6f3b24] underline"
                >{$t("adminBattlesReviewClose")}</button
              >
            </div>

            {#if replay.diverged}
              <p class="mb-3 text-[11px] leading-relaxed text-[#8f2f22]">
                {$t("adminBattlesReviewDiverged")}
              </p>
            {/if}

            <div class="max-w-3xl">
              {#if replayMatch}
                <BattleScene
                  match={replayMatch}
                  {cards}
                  {frames}
                  {motions}
                  busy={replayBusy}
                  control="player"
                  onact={() => {}}
                />
              {/if}
            </div>

            <!-- Что случилось именно на этой ступени. Разбор урона тем же
                 словарём, что и на столе: видно, почему три, а не восемь. -->
            {#if replay.events.length}
              <ul
                class="mt-3 space-y-0.5 text-[11px] leading-relaxed text-[#5f4636]"
              >
                {#each replay.events as e, i (i)}
                  <li>{benchLine(e)}</li>
                {/each}
              </ul>
            {:else}
              <p class="mt-3 text-[11px] italic text-[#8a6a55]">
                {$t("adminBattlesReviewOpening")}
              </p>
            {/if}
          </div>
        {/if}

        <!-- ── Сами партии ──────────────────────────────────────────────── -->
        <p class="mb-2 text-[10px] uppercase tracking-[0.16em] text-[#8a6a55]">
          {$t("adminBattlesMatchesList")} · {matches.read}
        </p>
        <table class="w-full text-xs border-collapse">
          <thead class="text-[10px] uppercase tracking-[0.14em] text-[#8a6a55]">
            <tr class="border-b border-[#34251c]/15">
              <th class="py-1.5 text-left font-normal"
                >{$t("adminBattlesWhen")}</th
              >
              <th class="py-1.5 text-left font-normal"
                >{$t("adminBattlesGuest")}</th
              >
              <th class="py-1.5 text-left font-normal"
                >{$t("adminBattlesEtude")}</th
              >
              <th class="py-1.5 text-left font-normal"
                >{$t("adminBattlesOutcome")}</th
              >
              <th class="py-1.5 text-right font-normal"
                >{$t("adminBattlesRoundsShort")}</th
              >
              <th class="py-1.5 text-right font-normal"
                >{$t("adminBattlesMoves")}</th
              >
              <th class="py-1.5"></th>
            </tr>
          </thead>
          <tbody>
            {#each matches.rows as row (row.id)}
              <tr class="border-b border-[#34251c]/5">
                <td class="py-1.5 tabular-nums text-[#8a6a55]"
                  >{shortDate(row.startedAt)}</td
                >
                <td
                  class="py-1.5"
                  style="font-family: 'Cormorant Garamond', Georgia, serif;"
                  >{row.guest}</td
                >
                <td class="py-1.5"
                  >{row.challengeId
                    ? tallyTitle(row)
                    : $t("adminBattlesNoEtude")}</td
                >
                <td class="py-1.5">
                  {#if row.outcome}
                    {$t(OUTCOME_WORD[row.outcome])}
                  {:else}
                    <span class="italic text-[#8a6a55]"
                      >{$t("adminBattlesOutcomeUnfinished")}</span
                    >
                  {/if}
                </td>
                <td class="py-1.5 text-right tabular-nums"
                  >{row.rounds ?? "—"}</td
                >
                <td class="py-1.5 text-right tabular-nums">{row.moves}</td>
                <td class="py-1.5 text-right">
                  <button
                    type="button"
                    disabled={replayBusy || !row.moves}
                    onclick={() => stepTo(row.id, 0)}
                    class="text-[10px] uppercase tracking-[0.16em] text-[#6f3b24] underline disabled:opacity-30 disabled:no-underline"
                    >{$t("adminBattlesReview")}</button
                  >
                </td>
              </tr>
            {/each}
          </tbody>
        </table>
      {/if}
    </div>
  {:else if view === "keywords"}
    <!--
      ── The keyword dictionary ────────────────────────────────────────────
      A rule worded once and priced once. `pointValue` is why this is a table
      and not a constant in the server: rebalancing the whole game is an edit
      here, not a deployment.
    -->
    <div class="flex-1 flex min-h-0">
      <div class="flex-1 overflow-y-auto p-6 min-w-0">
        <details class="mb-5">
          <summary
            class="text-[10px] uppercase tracking-[0.16em] text-[#8a6a55] cursor-pointer"
            >{$t("adminBattlesHintOpen")}</summary
          >
          <p class="max-w-[62ch] mt-2 text-xs leading-relaxed text-[#5f4636]">
            {$t("adminBattlesKeywordsHint")}
          </p>
        </details>

        {#if !keywords.length}
          <p class="mb-5 text-xs italic text-[#5f4636]">
            {$t("adminBattlesKeywordsEmpty")}
          </p>
        {:else}
          <ul class="max-w-2xl mb-6 border-t border-[#34251c]/10">
            {#each keywords as keyword (keyword.id)}
              <li
                class="flex items-center gap-3 py-2 border-b border-[#34251c]/10"
              >
                <button
                  onclick={() => openKeyword(keyword)}
                  class="flex-1 text-left hover:text-[#c65f3c] {keywordDraftId ===
                  keyword.id
                    ? 'text-[#c65f3c]'
                    : ''}"
                >
                  <span
                    class="text-sm"
                    style="font-family: 'Cormorant Garamond', Georgia, serif;"
                    >{localized(keyword, "name", $lang)}</span
                  >
                  <span class="ml-2 text-[11px] text-[#8a6a55]"
                    >{keyword.nameEn}</span
                  >
                  {#if localized(keyword, "rules", $lang)}
                    <span class="block text-[11px] leading-snug text-[#8a6a55]"
                      >{localized(keyword, "rules", $lang)}</span
                    >
                  {/if}
                </button>
                <span
                  class="text-[10px] uppercase tracking-[0.16em] text-[#8a6a55] tabular-nums"
                >
                  {keyword.pointValue == null
                    ? "—"
                    : keyword.pointValue.toFixed(2)}
                </span>
                <button
                  onclick={() => removeKeyword(keyword)}
                  class="px-2 py-1 text-xs border border-[#34251c]/20 text-[#6f3b24] hover:bg-[#c65f3c]/10"
                  >×</button
                >
              </li>
            {/each}
          </ul>
        {/if}

        <div class="max-w-2xl p-4 border border-[#34251c]/12">
          <p class="mb-3 text-[9px] uppercase tracking-[0.16em] text-[#8a6a55]">
            {keywordDraftId
              ? $t("adminBattlesKeywordName")
              : $t("adminBattlesKeywordAdd")}
          </p>
          <div class="flex flex-wrap gap-3">
            <label class="block w-52">
              <span
                class="block mb-1 text-[9px] uppercase tracking-[0.16em] text-[#8a6a55]"
                >{$t("adminBattlesKeywordName")} · RU</span
              >
              <input
                bind:value={keywordNameRu}
                maxlength="60"
                class="w-full px-2 py-1.5 text-sm bg-transparent border border-[#34251c]/15 outline-none focus:border-[#34251c]/35"
              />
            </label>
            <label class="block w-52">
              <span
                class="block mb-1 text-[9px] uppercase tracking-[0.16em] text-[#8a6a55]"
                >{$t("adminBattlesKeywordName")} · EN</span
              >
              <input
                bind:value={keywordNameEn}
                maxlength="60"
                class="w-full px-2 py-1.5 text-sm bg-transparent border border-[#34251c]/15 outline-none focus:border-[#34251c]/35"
              />
            </label>
            <label class="block w-52">
              <span
                class="block mb-1 text-[9px] uppercase tracking-[0.16em] text-[#8a6a55]"
                >{$t("adminBattlesKeywordName")} · UK</span
              >
              <input
                bind:value={keywordNameUk}
                maxlength="60"
                class="w-full px-2 py-1.5 text-sm bg-transparent border border-[#34251c]/15 outline-none focus:border-[#34251c]/35"
              />
            </label>
            <label class="block w-52">
              <span
                class="block mb-1 text-[9px] uppercase tracking-[0.16em] text-[#8a6a55]"
                >{$t("adminBattlesKeywordName")} · ES</span
              >
              <input
                bind:value={keywordNameEs}
                maxlength="60"
                class="w-full px-2 py-1.5 text-sm bg-transparent border border-[#34251c]/15 outline-none focus:border-[#34251c]/35"
              />
            </label>
            <label class="block w-52">
              <span
                class="block mb-1 text-[9px] uppercase tracking-[0.16em] text-[#8a6a55]"
                >{$t("adminBattlesKeywordName")} · DE</span
              >
              <input
                bind:value={keywordNameDe}
                maxlength="60"
                class="w-full px-2 py-1.5 text-sm bg-transparent border border-[#34251c]/15 outline-none focus:border-[#34251c]/35"
              />
            </label>
            <label class="block w-52">
              <span
                class="block mb-1 text-[9px] uppercase tracking-[0.16em] text-[#8a6a55]"
                >{$t("adminBattlesKeywordName")} · IT</span
              >
              <input
                bind:value={keywordNameIt}
                maxlength="60"
                class="w-full px-2 py-1.5 text-sm bg-transparent border border-[#34251c]/15 outline-none focus:border-[#34251c]/35"
              />
            </label>
            <label class="block w-40">
              <span
                class="block mb-1 text-[9px] uppercase tracking-[0.16em] text-[#8a6a55]"
                >{$t("adminBattlesKeywordPoints")}</span
              >
              <input
                type="number"
                min="0"
                max="100"
                step="0.05"
                bind:value={keywordPoints}
                onfocus={selectOnFocus}
                onwheel={blurOnWheel}
                class="w-full px-2 py-1.5 text-sm bg-transparent border border-[#34251c]/15 outline-none focus:border-[#34251c]/35"
              />
            </label>
          </div>
          <div class="flex flex-wrap gap-3 mt-3">
            <label class="block flex-1 min-w-[14rem]">
              <span
                class="block mb-1 text-[9px] uppercase tracking-[0.16em] text-[#8a6a55]"
                >{$t("adminBattlesKeywordRules")} · RU</span
              >
              <input
                bind:value={keywordRulesRu}
                maxlength="300"
                class="w-full px-2 py-1.5 text-sm bg-transparent border border-[#34251c]/15 outline-none focus:border-[#34251c]/35"
              />
            </label>
            <label class="block flex-1 min-w-[14rem]">
              <span
                class="block mb-1 text-[9px] uppercase tracking-[0.16em] text-[#8a6a55]"
                >{$t("adminBattlesKeywordRules")} · EN</span
              >
              <input
                bind:value={keywordRulesEn}
                maxlength="300"
                class="w-full px-2 py-1.5 text-sm bg-transparent border border-[#34251c]/15 outline-none focus:border-[#34251c]/35"
              />
            </label>
            <label class="block flex-1 min-w-[14rem]">
              <span
                class="block mb-1 text-[9px] uppercase tracking-[0.16em] text-[#8a6a55]"
                >{$t("adminBattlesKeywordRules")} · UK</span
              >
              <input
                bind:value={keywordRulesUk}
                maxlength="300"
                class="w-full px-2 py-1.5 text-sm bg-transparent border border-[#34251c]/15 outline-none focus:border-[#34251c]/35"
              />
            </label>
            <label class="block flex-1 min-w-[14rem]">
              <span
                class="block mb-1 text-[9px] uppercase tracking-[0.16em] text-[#8a6a55]"
                >{$t("adminBattlesKeywordRules")} · ES</span
              >
              <input
                bind:value={keywordRulesEs}
                maxlength="300"
                class="w-full px-2 py-1.5 text-sm bg-transparent border border-[#34251c]/15 outline-none focus:border-[#34251c]/35"
              />
            </label>
            <label class="block flex-1 min-w-[14rem]">
              <span
                class="block mb-1 text-[9px] uppercase tracking-[0.16em] text-[#8a6a55]"
                >{$t("adminBattlesKeywordRules")} · DE</span
              >
              <input
                bind:value={keywordRulesDe}
                maxlength="300"
                class="w-full px-2 py-1.5 text-sm bg-transparent border border-[#34251c]/15 outline-none focus:border-[#34251c]/35"
              />
            </label>
            <label class="block flex-1 min-w-[14rem]">
              <span
                class="block mb-1 text-[9px] uppercase tracking-[0.16em] text-[#8a6a55]"
                >{$t("adminBattlesKeywordRules")} · IT</span
              >
              <input
                bind:value={keywordRulesIt}
                maxlength="300"
                class="w-full px-2 py-1.5 text-sm bg-transparent border border-[#34251c]/15 outline-none focus:border-[#34251c]/35"
              />
            </label>
          </div>
          <div class="flex items-center gap-3 mt-4">
            <button
              onclick={saveKeyword}
              disabled={saving}
              class="px-4 py-2 text-[10px] uppercase tracking-[0.16em] bg-[#34251c] text-[#f8f1e7] disabled:opacity-40"
              >{$t("adminBattlesSave")}</button
            >
            {#if keywordDraftId}
              <button
                onclick={() => openKeyword(null)}
                class="px-4 py-2 text-[10px] uppercase tracking-[0.16em] border border-[#34251c]/20"
                >{$t("adminBattlesKeywordAdd")}</button
              >
            {/if}
          </div>
        </div>
      </div>
    </div>
  {:else if view === "routes"}
    <div class="flex-1 min-h-0 overflow-y-auto p-6">
      <BattleRoutesPanel {flash} />
    </div>
  {:else if view === "stand"}
    <div class="flex-1 min-h-0 overflow-y-auto p-6">
      <RunStandPanel />
    </div>
  {:else if view === "defence"}
    <div class="flex-1 min-h-0 overflow-y-auto p-6">
      <DefencePanel {flash} />
    </div>
  {:else if view === "errands"}
    <!-- Стол поручений живёт отдельным файлом: эта панель и без него на пять
         тысяч строк, а справочник поручений ничего из неё не переиспользует. -->
    <BattleErrandsPanel />
  {:else if view === "assets"}
    <!-- ── Склад деталей рамки ──────────────────────────────────────────── -->
    <BattleAssetsPanel {flash} />
  {:else if view === "motions"}
    <BattleMotionsPanel {flash} onSaved={(list) => (motions = list)} />
  {:else if view === "races"}
    <!-- ── Лист расы ─────────────────────────────────────────────────────
         Тот же лист, что у карты, и это не подражание ради складности. Раса и
         карта правятся одним и тем же жестом — имя, наряд, движения, — и пока
         одно лежало полкой с панелями, а другое списком с формой под ним,
         хранителю приходилось помнить, в какой из двух комнат он стоит.

         Полка слева, лист посередине, образец справа: раса судится на карте,
         а не в отрыве, — значок величиной с ноготь не говорит ничего о том,
         как он читается в шапке. -->
    <div class="flex-1 flex min-h-0">
      <aside class="w-64 flex flex-col border-r border-[#34251c]/10">
        <div class="p-3 border-b border-[#34251c]/10">
          <button
            onclick={() => openRace(null)}
            class="w-full px-3 py-1.5 text-[10px] uppercase tracking-[0.16em] border border-[#34251c]/20 hover:bg-[#34251c]/5"
            >{$t("adminBattlesRaceNew")}</button
          >
        </div>
        <!-- Сколько собрания разобрано по расам — одной полосой: видно, много
             ли осталось, не открывая «Без расы». -->
        {#if cards.length}
          <div class="px-3 py-2 border-b border-[#34251c]/10">
            <div class="flex justify-between text-[10px] text-[#8a6a55]">
              <span>{$t("adminRacesCoverage")}</span>
              <span class="tabular-nums"
                >{cards.length - cardsWithoutRace} / {cards.length}</span
              >
            </div>
            <div class="mt-1 h-1 bg-[#34251c]/10">
              <div
                class="h-full bg-[#c65f3c]/70"
                style="width: {((cards.length - cardsWithoutRace) / cards.length) * 100}%"
              ></div>
            </div>
          </div>
        {/if}
        <div class="flex-1 overflow-y-auto">
          {#if !races.length}
            <p class="p-3 text-xs italic text-[#5f4636]">
              {$t("adminBattlesRacesEmpty")}
            </p>
          {:else}
            {#if races.length > 1}
              <p
                class="px-3 pt-2 pb-1 text-[9px] uppercase tracking-[0.16em] text-[#8a6a55]"
              >
                {$t("adminRacesDragHint")}
              </p>
            {/if}
            <ul>
              {#each races as race, i (race.id)}
                <li
                  draggable="true"
                  ondragstart={() => (raceDragFrom = i)}
                  ondragover={(e) => {
                    e.preventDefault();
                    raceDragOver = i;
                  }}
                  ondragleave={() => {
                    if (raceDragOver === i) raceDragOver = null;
                  }}
                  ondrop={(e) => {
                    e.preventDefault();
                    dropRace(i);
                  }}
                  ondragend={() => {
                    raceDragFrom = null;
                    raceDragOver = null;
                  }}
                  class="relative group border-b border-[#34251c]/5 {raceDraftId ===
                    race.id && !raceSorting
                    ? 'bg-[#34251c]/[0.06]'
                    : ''} {raceDragOver === i ? 'bg-[#c65f3c]/10' : ''} {raceDragFrom ===
                  i
                    ? 'opacity-40'
                    : ''}"
                >
                  <button
                    onclick={() => openRace(race)}
                    class="w-full text-left px-3 py-2 pr-8 flex items-center gap-2.5 hover:bg-[#34251c]/[0.04]"
                  >
                    <!-- Значок расы — тот, что стоит в шапке карты; без него
                         пунктирная клетка, чтобы пустое было видно сразу. -->
                    <span
                      class="w-7 h-7 flex-shrink-0 bg-center bg-contain bg-no-repeat {race.iconUrl
                        ? ''
                        : 'border border-dashed border-[#34251c]/25'}"
                      style={race.iconUrl ? `background-image:url('${race.iconUrl}')` : ""}
                    ></span>
                    <span class="min-w-0 flex-1">
                      <span
                        class="block text-[13px] leading-snug truncate {raceDraftId ===
                          race.id && !raceSorting
                          ? 'text-[#c65f3c]'
                          : ''}"
                        style="font-family: 'Cormorant Garamond', Georgia, serif;"
                        >{localized(race, "name", $lang)}</span
                      >
                      <span class="block text-[10px] text-[#8a6a55] truncate">
                        {cardsOf(race.cardCount)}{#if race.cardCount}{" · "}{cards.filter(
                            (c) => c.raceId === race.id && c.status === "published",
                          ).length}
                          {$t("adminRacesOnShelf")}{/if}
                      </span>
                    </span>
                  </button>
                  <!-- Убрать расу — у самой расы, а не общей кнопкой внизу:
                       общая кнопка убирает ТУ, что открыта, и промахнуться ею
                       можно ровно один раз. -->
                  <button
                    onclick={() => removeRace(race)}
                    title={$t("adminBattlesDelete")}
                    class="absolute top-1/2 right-1 -translate-y-1/2 w-6 h-6 flex items-center justify-center text-xs leading-none text-[#8f2f22] opacity-0 group-hover:opacity-100 focus:opacity-100 hover:bg-[#c65f3c]/12"
                    >×</button
                  >
                </li>
              {/each}
            </ul>
          {/if}
          <!-- Карты без расы — отдельной строкой в конце списка: это не раса,
               а то, что ещё не разобрано. -->
          <button
            onclick={() => {
              if (!leaveRaceSheet()) return;
              raceSorting = true;
              raceDraftId = null;
            }}
            class="w-full text-left px-3 py-2.5 mb-4 flex items-center gap-2.5 border-t border-[#34251c]/10 hover:bg-[#34251c]/[0.04] {raceSorting
              ? 'bg-[#34251c]/[0.06]'
              : ''}"
          >
            <span class="w-7 h-7 flex-shrink-0 border border-dashed border-[#34251c]/25"></span>
            <span class="min-w-0 flex-1">
              <span
                class="block text-[13px] leading-snug italic {raceSorting
                  ? 'text-[#c65f3c]'
                  : 'text-[#5f4636]'}"
                style="font-family: 'Cormorant Garamond', Georgia, serif;"
                >{$t("adminRacesWithout")}</span
              >
              <span class="block text-[10px] text-[#8a6a55]">{cardsOf(cardsWithoutRace)}</span>
            </span>
          </button>
        </div>
      </aside>

      <div class="flex-1 flex flex-col min-h-0 overflow-y-auto @container">
        {#if raceSorting}
          <div class="flex-1 w-full max-w-[900px] mx-auto px-8 pt-7 pb-6">
            <SheetHead
              title={$t("adminRacesWithout")}
              tag={cardsOf(cardsWithoutRace)}
              lead={$t("adminRacesWithoutLead")}
            />
            <BattleRaceCards
              {cards}
              {races}
              raceId={null}
              onAssign={assignRace}
              onOpen={(card) => {
                view = "cards";
                openCard(card);
              }}
            />
          </div>
        {:else}
        <div class="flex-1 w-full max-w-[1320px] mx-auto px-8 pt-7 pb-6">
          <SheetHead
            title={raceDraftId
              ? raceNameRu || raceNameEn || raceNameUk || raceNameEs || raceNameDe || raceNameIt || $t("adminBattlesRaceNew")
              : $t("adminBattlesRaceNew")}
            tag={raceDraftId
              ? cardsOf(races.find((r) => r.id === raceDraftId)?.cardCount ?? 0)
              : undefined}
            lead={$t("adminBattlesSheetRaceLead")}
          />

          <div class="flex flex-col-reverse gap-7 @4xl:flex-row">
            <div
              class="flex-1 min-w-0 grid grid-cols-1 items-start gap-x-6 gap-y-7 @6xl:grid-cols-2"
            >
              <SheetPanel
                wide
                title={$t("adminBattlesSheetRaceNames")}
                lead={$t("adminBattlesSheetRaceNamesLead")}
                note={$t("adminBattlesRacesHint")}
              >
                <!-- Все языки разом, а не через переключатель, как на карте:
                     у расы только имя и строка, и держать их рядом дешевле,
                     чем заводить ради них переключатель. -->
                <div class="grid grid-cols-2 gap-3">
                  <SheetField label={`${$t("adminBattlesRaceName")} · RU`}>
                    <input bind:value={raceNameRu} maxlength="60" />
                  </SheetField>
                  <SheetField label={`${$t("adminBattlesRaceName")} · EN`}>
                    <input bind:value={raceNameEn} maxlength="60" />
                  </SheetField>
                  <SheetField label={`${$t("adminBattlesRaceNote")} · RU`}>
                    <input bind:value={raceNoteRu} maxlength="200" />
                  </SheetField>
                  <SheetField label={`${$t("adminBattlesRaceNote")} · EN`}>
                    <input bind:value={raceNoteEn} maxlength="200" />
                  </SheetField>
                  <SheetField label={`${$t("adminBattlesRaceName")} · UK`}>
                    <input bind:value={raceNameUk} maxlength="60" />
                  </SheetField>
                  <SheetField label={`${$t("adminBattlesRaceNote")} · UK`}>
                    <input bind:value={raceNoteUk} maxlength="200" />
                  </SheetField>
                  <SheetField label={`${$t("adminBattlesRaceName")} · ES`}>
                    <input bind:value={raceNameEs} maxlength="60" />
                  </SheetField>
                  <SheetField label={`${$t("adminBattlesRaceNote")} · ES`}>
                    <input bind:value={raceNoteEs} maxlength="200" />
                  </SheetField>
                  <SheetField label={`${$t("adminBattlesRaceName")} · DE`}>
                    <input bind:value={raceNameDe} maxlength="60" />
                  </SheetField>
                  <SheetField label={`${$t("adminBattlesRaceNote")} · DE`}>
                    <input bind:value={raceNoteDe} maxlength="200" />
                  </SheetField>
                  <SheetField label={`${$t("adminBattlesRaceName")} · IT`}>
                    <input bind:value={raceNameIt} maxlength="60" />
                  </SheetField>
                  <SheetField label={`${$t("adminBattlesRaceNote")} · IT`}>
                    <input bind:value={raceNoteIt} maxlength="200" />
                  </SheetField>
                </div>
              </SheetPanel>

              <!-- Карты расы: кто под ней стоит и кого поставить. Сразу под
                   именем — ради этого вкладку открывают чаще всего. -->
              <SheetPanel
                wide
                title={$t("adminRaceCardsTitle")}
                lead={$t("adminRaceCardsLead")}
              >
                {#if raceDraftId}
                  <BattleRaceCards
                    {cards}
                    {races}
                    raceId={raceDraftId}
                    onAssign={assignRace}
                    onOpen={(card) => {
                      view = "cards";
                      openCard(card);
                    }}
                  />
                {:else}
                  <p class="text-xs italic text-[#5f4636]">
                    {$t("adminRaceCardsSaveFirst")}
                  </p>
                {/if}
              </SheetPanel>

              <!-- Урон по расам: число и галочки, под ними сводная таблица. -->
              <SheetPanel
                wide
                title={$t("adminRaceDamageTitle")}
                lead={$t("adminRaceDamageLead")}
              >
                <BattleRaceDamage {races} raceId={raceDraftId} bind:value={raceDamage} />
              </SheetPanel>

              <!-- Наряд по уровням. Пять плиток — тот же гардероб, что у карты:
                   лицо рамы величиной с раму, а не квадратик в сорок пикселей,
                   по которому уголок от притолоки не отличить. -->
              <SheetPanel
                wide
                title={$t("adminBattlesRaceLevelFrames")}
                note={$t("adminBattlesRaceLevelFramesHint")}
              >
                <div class="flex flex-wrap gap-2.5">
                  {#each [1, 2, 3, 4, 5] as lvl (lvl)}
                    <button
                      onclick={() => (raceLevelPreview = lvl)}
                      class="w-16 flex flex-col gap-1 text-left"
                    >
                      <!-- Пустая ступень — пунктиром, как «не выбрано» в
                           гардеробе: сплошная рамка вокруг пустоты читается
                           рамой без картинки, а это разные вещи. -->
                      <span
                        class="w-full border bg-center bg-contain bg-no-repeat {raceLevelFrames[
                          lvl - 1
                        ]?.frameImage
                          ? 'border-solid'
                          : 'border-dashed'} {raceLevelPreview === lvl
                          ? 'border-[#c65f3c] shadow-[0_0_0_2px_#c65f3c]'
                          : 'border-[#34251c]/25'}"
                        style="aspect-ratio: 5 / 7; {raceLevelFrames[lvl - 1]
                          ?.frameImage
                          ? `background-image:url('${raceLevelFrames[lvl - 1]?.frameImage}')`
                          : ''}"
                      ></span>
                      <!-- Только число: слово «уровень» под каждой из пяти
                           плиток переносилось на вторую строку и повторяло
                           название панели пять раз подряд. -->
                      <span
                        class="text-[11px] tabular-nums {raceLevelPreview === lvl
                          ? 'text-[#c65f3c]'
                          : 'text-[#8a6a55]'}">{lvl}</span
                      >
                    </button>
                  {/each}
                </div>

                <div class="flex flex-wrap items-center gap-2 mt-3">
                  <button
                    onclick={() => uploadRaceLevelFrame(raceLevelPreview - 1)}
                    disabled={uploading}
                    class="px-3 py-1.5 text-[10px] uppercase tracking-[0.16em] border border-[#34251c]/20 hover:bg-[#34251c]/5 disabled:opacity-40"
                    >{$t("adminBattlesFrameArtUpload")}</button
                  >
                  {#if raceLevelFrames[raceLevelPreview - 1]}
                    <button
                      onclick={() => clearRaceLevelFrame(raceLevelPreview - 1)}
                      class="px-3 py-1.5 text-[10px] uppercase tracking-[0.16em] border border-[#34251c]/20 hover:bg-[#34251c]/5"
                      >{$t("adminBattlesFrameArtClear")}</button
                    >
                  {/if}
                </div>

                <!-- Наряд без окна. Картинка приехала, врезки остались от
                     ранга — и содержимое ложится поверх чужой резьбы. Где у
                     ЭТОЙ картинки дыра, знает только тот, кто её рисовал,
                     поэтому стол говорит словами, а не догадывается. -->
                {#if dressWindowMissing(raceLevelFrames[raceLevelPreview - 1])}
                  <p
                    class="mt-3 max-w-[62ch] text-[11px] leading-relaxed italic text-[#8f2f22]"
                  >
                    {$t("adminBattlesDressNoWindow")}
                  </p>
                {/if}

                <!-- Или взять готовое из ящика — целиком, а не одной картинкой:
                     рамка, собранная из частей, иначе на расу бы не переехала. -->
                {#if presets.length}
                  <div class="mt-5 pt-4 border-t border-dashed border-[#34251c]/12">
                    <p
                      class="mb-2 text-[9px] uppercase tracking-[0.16em] text-[#8a6a55]"
                    >
                      {$t("adminBattlesPresetChoose")}
                    </p>
                    <BattleFramePicker
                      {presets}
                      bind:chosen={presetChosen}
                      allowNone
                      layout="rack"
                      label={$t("adminBattlesPresetChoose")}
                    />
                    <div class="flex flex-wrap items-center gap-2 mt-3">
                      <button
                        onclick={() => wearPresetOnLevel(raceLevelPreview - 1)}
                        disabled={!presetTaken}
                        class="px-3 py-1.5 text-[10px] uppercase tracking-[0.16em] border border-[#34251c]/20 hover:bg-[#34251c]/5 disabled:opacity-40"
                        >{$t("adminBattlesPresetWearLevel")}</button
                      >
                      <button
                        onclick={wearPresetOnAllLevels}
                        disabled={!presetTaken}
                        class="px-3 py-1.5 text-[10px] uppercase tracking-[0.16em] border border-[#34251c]/20 hover:bg-[#34251c]/5 disabled:opacity-40"
                        >{$t("adminBattlesPresetWearAll")}</button
                      >
                    </div>
                  </div>
                {/if}
              </SheetPanel>

              <!-- Движения расы. Стоят рядом с нарядом, а не в отдельном месте:
                   и то и другое — то, что раса раздаёт всем своим картам
                   сразу, и надеваются они одним жестом. -->
              <SheetPanel wide title={$t("adminBattlesSheetMotion")}>
                <BattleMotionWear
                  wear={raceMotionWear}
                  {motions}
                  onChange={(raw) => (raceMotionWear = raw)}
                  onOpenBox={() => (view = "motions")}
                />
              </SheetPanel>
            </div>

            <!-- Сложенным столбиком карта не растягивается во всю ширину:
                 она не становится понятнее от того, что стала с ладонь. -->
            <aside
              class="w-full max-w-[360px] flex-shrink-0 @4xl:w-[360px] @4xl:max-w-none"
            >
              <div class="pt-1 @4xl:sticky @4xl:top-0">
                <BattleCard
                  card={raceSample}
                  {frames}
                  owned={true}
                  level={raceLevelPreview}
                  transition={false}
                  interactive={false}
                  raceIconEditable={true}
                  frameEditable={!!raceLevelFrames[raceLevelPreview - 1]}
                  frameEditTarget={raceLevelFrames[raceLevelPreview - 1]}
                  onIconUpload={(url) => (raceIconUrl = url)}
                  onError={(e) => flash(e, 6000)}
                />
                <p
                  class="mt-3 text-[9px] uppercase tracking-[0.16em] text-[#8a6a55]"
                >
                  {$t("adminBattlesRaceIcon")}
                </p>
                <details class="mt-1">
                  <summary
                    class="text-[10px] uppercase tracking-[0.16em] text-[#8a6a55] cursor-pointer"
                    >{$t("adminBattlesHintOpen")}</summary
                  >
                  <p
                    class="mt-2 text-[11px] leading-relaxed italic text-[#8a6a55]"
                  >
                    {$t("adminBattlesRaceIconHint")}
                  </p>
                </details>
                {#if raceIconUrl.trim()}
                  <button
                    onclick={() => (raceIconUrl = "")}
                    class="mt-2 px-3 py-1.5 text-[10px] uppercase tracking-[0.16em] border border-[#34251c]/20 hover:bg-[#34251c]/5"
                    >{$t("adminBattlesFrameArtClear")}</button
                  >
                {/if}
              </div>
            </aside>
          </div>
        </div>

        <div
          class="sticky bottom-0 z-10 border-t border-[#34251c]/12 bg-[#f8f1e7]"
        >
          <div
            class="w-full max-w-[1320px] mx-auto px-8 py-3 flex items-center gap-4"
          >
            <button
              onclick={saveRace}
              disabled={saving}
              class="px-4 py-2 text-[10px] uppercase tracking-[0.16em] bg-[#34251c] text-[#f8f1e7] disabled:opacity-40"
              >{$t("adminBattlesSaveRace")}</button
            >
            {#if raceDirty}
              <span class="text-[11px] text-[#8f2f22]">{$t("adminRaceNotSaved")}</span>
            {/if}
            {#if raceDraftId}
              <button
                onclick={() => openRace(null)}
                class="px-4 py-2 text-[10px] uppercase tracking-[0.16em] border border-[#34251c]/20"
                >{$t("adminBattlesRaceNew")}</button
              >
            {:else}
              <span class="text-[11px] italic text-[#8a6a55]"
                >{$t("adminBattlesSheetRaceNone")}</span
              >
            {/if}
          </div>
        </div>
        {/if}
      </div>
    </div>
  {:else}
    <div class="flex-1 flex min-h-0">
      <!-- ── The shelf ──────────────────────────────────────────────────── -->
      <aside class="w-64 flex flex-col border-r border-[#34251c]/10">
        <div class="p-3 space-y-2 border-b border-[#34251c]/10">
          <button
            onclick={blank}
            class="w-full px-3 py-1.5 text-[10px] uppercase tracking-[0.16em] border border-[#34251c]/20 hover:bg-[#34251c]/5"
            >{$t("adminBattlesNew")}</button
          >
          <input
            bind:value={listQuery}
            placeholder={$t("adminBattlesSearch")}
            class="w-full px-2 py-1.5 text-xs bg-transparent border border-[#34251c]/15 outline-none focus:border-[#34251c]/35"
          />
          <!-- Отбор по расе. Число у каждой — сколько карт она даст, чтобы не
               выбирать вслепую ту, под которой пусто. -->
          <select
            bind:value={listRace}
            aria-label={$t("adminBattlesFilterRace")}
            class="w-full px-2 py-1.5 text-xs bg-transparent border outline-none {listRace
              ? 'border-[#c65f3c]/60 text-[#6f3b24]'
              : 'border-[#34251c]/15'}"
          >
            <option value="">{$t("adminBattlesFilterRaceAll")} · {cards.length}</option>
            {#each races as r (r.id)}
              <option value={r.id}
                >{localized(r, "name", $lang)} · {cards.filter((c) => c.raceId === r.id)
                  .length}</option
              >
            {/each}
            <option value="none">{$t("adminRacesWithout")} · {cardsWithoutRace}</option>
          </select>
          <!-- Проверка полки. Карт десятки, и главная беда описи в том, что
               переполнение НЕВИДИМО: не влезшее уезжает в прокрутку, которой
               на карте никто не ищет. Кнопка ставит на стол невидимую стопку
               настоящих карт на двух ширинах и слушает, что они скажут. -->
          <button
            onclick={() => (fitProbe = !fitProbe)}
            disabled={loading || !cards.length}
            class="w-full px-3 py-1.5 text-[10px] uppercase tracking-[0.16em] border {fitProbe
              ? 'bg-[#34251c] text-[#f8f1e7] border-[#34251c]'
              : 'border-[#34251c]/20 hover:bg-[#34251c]/5'} disabled:opacity-40"
            >{$t("adminBattlesFitCheck")}</button
          >
          {#if fitProbe}
            {#if fitTrouble.length}
              <p class="text-[10px] uppercase tracking-[0.16em] text-[#8f2f22]">
                {$t("adminBattlesFitTitle")}
              </p>
              <ul class="space-y-0.5">
                {#each fitTrouble as row (row.card.id)}
                  <li>
                    <button
                      onclick={() => openCard(row.card)}
                      class="w-full text-left text-[11px] leading-snug text-[#6f3b24] hover:underline"
                      >{titleOf(row.card)} —
                      {row.where.map((one) => $t(one.label)).join(", ")}</button
                    >
                  </li>
                {/each}
              </ul>
            {:else}
              <p class="text-[11px] italic text-[#8a6a55]">
                {$t("adminBattlesFitNone")}
              </p>
            {/if}
            <details class="mt-2">
              <summary
                class="text-[10px] uppercase tracking-[0.16em] text-[#8a6a55] cursor-pointer"
                >{$t("adminBattlesHintOpen")}</summary
              >
              <p
                class="mt-2 text-[10px] leading-relaxed italic text-[#8a6a55]"
              >
                {$t("adminBattlesFitHint")}
              </p>
            </details>
          {/if}
        </div>
        <div class="flex-1 overflow-y-auto">
          {#if loading}
            <p class="p-3 text-xs text-[#5f4636]">…</p>
          {:else if visible.length === 0}
            <p class="p-3 text-xs italic text-[#5f4636]">
              {$t("adminBattlesEmpty")}
            </p>
          {:else}
            <p
              class="px-3 py-2 text-[9px] uppercase tracking-[0.16em] text-[#8a6a55]"
            >
              {$t("adminBattlesDragHint")}
            </p>
            <ul class="pb-4">
              {#each visible as card, i (card.id)}
                <li
                  draggable={!listFiltered}
                  ondragstart={() => (dragFrom = i)}
                  ondragover={(e) => {
                    e.preventDefault();
                    dragOver = i;
                  }}
                  ondragleave={() => {
                    if (dragOver === i) dragOver = null;
                  }}
                  ondrop={(e) => {
                    e.preventDefault();
                    onDrop(i);
                  }}
                  ondragend={() => {
                    dragFrom = null;
                    dragOver = null;
                  }}
                  class="border-b border-[#34251c]/5 {dragOver === i
                    ? 'bg-[#c65f3c]/10'
                    : ''} {dragFrom === i ? 'opacity-40' : ''}"
                >
                  <button
                    onclick={() => openCard(card)}
                    class="w-full text-left px-3 py-2.5 flex gap-2 items-start hover:bg-[#34251c]/[0.04] {selectedId ===
                    card.id
                      ? 'bg-[#34251c]/[0.06]'
                      : ''}"
                  >
                    <span
                      class="mt-1.5 w-1.5 h-1.5 rounded-full flex-shrink-0 {STATUS_TONE[
                        card.status
                      ]}"
                    ></span>
                    <span class="min-w-0">
                      <span
                        class="block text-[13px] leading-snug truncate"
                        style="font-family: 'Cormorant Garamond', Georgia, serif;"
                      >
                        {titleOf(card)}
                      </span>
                      {#if card.figurineName || card.raceId}
                        <span class="block text-[10px] text-[#8a6a55] truncate"
                          >{#if card.raceId}<span class="text-[#6f3b24]"
                              >{localized(card, "raceName", $lang)}</span
                            >{#if card.figurineName}{" · "}{/if}{/if}{card.figurineName ?? ""}</span
                        >
                      {/if}
                    </span>
                    <span class="ml-auto text-[10px] text-[#8a6a55]"
                      >{card.tier}</span
                    >
                  </button>
                </li>
              {/each}
            </ul>
          {/if}
        </div>
      </aside>

      <!-- Невидимая стопка. Настоящие `BattleCard` на настоящих ширинах:
           замер, считающий переполнение по-своему, — это вторая правда о том,
           что влезает, и однажды она разойдётся с комнатой. Стоит за краем
           окна, а не под `display: none`: у скрытого нет ни ширины, ни
           укладки, и мерить в нём нечего. -->
      {#if fitProbe}
        <div
          aria-hidden="true"
          class="fixed top-0 left-[-99999px] pointer-events-none"
        >
          {#each cards as one (one.id)}
            {#each FIT_WIDTHS as size (size.px)}
              <div style="width:{size.px}px">
                <BattleCard
                  card={one}
                  {frames}
                  owned={true}
                  interactive={false}
                  transition={false}
                  onfit={(over) => noteFit(one.id, size.px, over)}
                />
              </div>
            {/each}
          {/each}
        </div>
      {/if}

      <!-- ── Лист карты ──────────────────────────────────────────────────
           Была карта посередине и колонка в двадцать пять блоков справа: всё,
           что не поместилось на лицо, лежало одной лентой, разделённой
           пунктиром, и найти в ней «дальность» можно было только чтением
           подряд. Лист называет области и даёт им край, поэтому глаз находит
           нужную до того, как разберёт слова.

           Карта переехала вправо и прибита к верху: правят её саму, и она
           должна быть видна с любого места листа, а не только с начала. -->
      <!-- Лист меряет СЕБЯ, а не окно. Перелом сперва стоял на `lg:` — и это
           было неверно с первой минуты: до листа окно доходит уже без боковины
           администратора и без полки карт, четырьмя сотнями пикселей меньше. На
           окне в тысячу «широкая» раскладка включалась, а листу доставалось
           шестьсот, и колонка панелей схлопывалась в щепку рядом с картой в
           треть тысячи. Контейнерный запрос спрашивает ровно то, что нужно
           знать, — сколько места у листа, — и так же меряет себя сама карта. -->
      <div class="flex-1 flex flex-col min-h-0 overflow-y-auto @container">
        <div class="flex-1 w-full max-w-[1320px] mx-auto px-8 pt-7 pb-6">
          <SheetHead
            title={titleOf(draft) || $t("adminBattlesSheetUntitled")}
            tag={`${$t("adminBattlesTier")} ${draft.tier}`}
            lead={$t("adminBattlesSheetLead")}
          >
            <div
              class="flex border border-[#34251c]/15 text-[10px] uppercase tracking-[0.16em]"
            >
              {#each LANGS as code (code)}
                <button
                  onclick={() => (editLang = code)}
                  class="px-2.5 py-1 {editLang === code
                    ? 'bg-[#34251c] text-[#f8f1e7]'
                    : ''}"
                  title={`${$t("adminBattlesEditLang")}: ${LANG_META[code].native}`}
                  >{code.toUpperCase()}</button
                >
              {/each}
            </div>
            <label
              class="flex items-center gap-2 text-[10px] uppercase tracking-[0.16em] text-[#8a6a55]"
            >
              <input type="checkbox" bind:checked={facedown} />
              {$t("adminBattlesPreviewDown")}
            </label>
          </SheetHead>

          <!-- ── Панели по важности ──────────────────────────────────────
               Порядок не по устройству карты, а по тому, в каком порядке её
               заводят. Сперва чьё лицо она носит — карта заводится ОТ работы,
               и «Работа» стояла седьмой сверху только потому, что в прежней
               ленте блоки лежали в том порядке, в каком их дописывали. Дальше
               то, что на карте написано, чем она одета, и лишь затем числа,
               которыми она играет. Учёт — последним, у самой кнопки: статус
               решают, когда решено всё остальное. -->
          <!-- Узкое окно ломает лист двумя способами сразу, и оба надо
               закрыть: две колонки панелей на восьмистах пикселях — это две
               узкие колонки ни для чего, а прибитая карта, встав НАД панелями
               вместо того, чтобы стоять сбоку, снова начнёт их накрывать.
               Поэтому до xl панели идут одной колонкой, а до lg карта
               поднимается наверх и перестаёт быть прибитой. -->
          <div class="flex flex-col-reverse gap-7 @4xl:flex-row">
            <div
              class="flex-1 min-w-0 grid grid-cols-1 items-start gap-x-6 gap-y-7 @6xl:grid-cols-2"
            >
              <SheetPanel
                wide
                title={$t("adminBattlesSheetWork")}
                lead={$t("adminBattlesSheetWorkLead")}
              >
                <!-- Без подписи: панель уже названа «Работой», и второе то же
                     слово строчкой ниже сообщает только о том, что его забыли
                     убрать. -->
                <SheetField>
                  <input
                    bind:value={workQuery}
                    placeholder={$t("adminBattlesSearch")}
                    class="mb-1.5"
                  />
                  <select
                    value={draft.figurineId ?? ""}
                    onchange={(e) => {
                      const id = e.currentTarget.value || null;
                      draft.figurineId = id;
                      // The work's catalogue name is the link under the card,
                      // never the card's own title. Filling titleEn from it is
                      // how "Small doll Baba Yaga" sat where the card's name
                      // should have been.
                    }}
                  >
                    <option value="">{$t("adminBattlesWorkNone")}</option>
                    {#each visibleFigurines as fig (fig.id)}
                      <option value={fig.id}>{fig.name}</option>
                    {/each}
                  </select>
                </SheetField>

                {#if workTaken}
                  <p class="mt-2 text-[11px] leading-relaxed text-[#c65f3c]">
                    {$t("adminBattlesWorkTaken")}
                  </p>
                {/if}

                {#if draft.artUrlOverride}
                  <p class="mt-2 text-[11px] leading-relaxed italic text-[#8a6a55]">
                    {$t("adminBattlesArtOwn")}
                    <button
                      onclick={() => (draft.artUrlOverride = null)}
                      class="ml-1 not-italic underline decoration-dotted hover:text-[#c65f3c]"
                      >{$t("adminBattlesArtClear")}</button
                    >
                  </p>
                {:else}
                  <p class="mt-2 text-[11px] leading-relaxed italic text-[#8a6a55]">
                    {$t("adminBattlesArtFromWork")}
                  </p>
                {/if}

                <div class="mt-4 pt-3 border-t border-dashed border-[#34251c]/12">
                  <p class="mb-1 text-[9px] uppercase tracking-[0.16em] text-[#8a6a55]">
                    {$t("adminBattlesAim")}
                  </p>
                  <details class="mb-3">
                    <summary
                      class="text-[10px] uppercase tracking-[0.16em] text-[#8a6a55] cursor-pointer"
                      >{$t("adminBattlesHintOpen")}</summary
                    >
                    <p
                      class="mt-2 text-[11px] leading-relaxed italic text-[#8a6a55]"
                    >
                      {draftFreeform
                        ? $t("adminBattlesAimHintFreeform")
                        : $t("adminBattlesAimHint")}
                    </p>
                  </details>
                  <div class="grid grid-cols-3 gap-3">
                    <label class="block">
                      <span
                        class="block mb-1 text-[9px] uppercase tracking-[0.16em] text-[#8a6a55]"
                        >{$t("adminBattlesFocusX")} · {(focal.x * 100).toFixed(
                          0,
                        )}%</span
                      >
                      <input
                        type="range"
                        min="0"
                        max="1"
                        step="0.01"
                        value={focal.x}
                        oninput={(e) =>
                          setFocal({ x: Number(e.currentTarget.value) })}
                        class="w-full accent-[#c65f3c]"
                      />
                    </label>
                    <label class="block">
                      <span
                        class="block mb-1 text-[9px] uppercase tracking-[0.16em] text-[#8a6a55]"
                        >{$t("adminBattlesFocusY")} · {(focal.y * 100).toFixed(
                          0,
                        )}%</span
                      >
                      <input
                        type="range"
                        min="0"
                        max="1"
                        step="0.01"
                        value={focal.y}
                        oninput={(e) =>
                          setFocal({ y: Number(e.currentTarget.value) })}
                        class="w-full accent-[#c65f3c]"
                      />
                    </label>
                    <label class="block">
                      <span
                        class="block mb-1 text-[9px] uppercase tracking-[0.16em] text-[#8a6a55]"
                        >{$t("adminBattlesZoom")} · {focal.zoom.toFixed(2)}</span
                      >
                      <input
                        type="range"
                        min={draftFreeform ? FOCAL_ZOOM_MIN : 1}
                        max="3"
                        step="0.05"
                        value={focal.zoom}
                        oninput={(e) =>
                          setFocal({ zoom: Number(e.currentTarget.value) })}
                        class="w-full accent-[#c65f3c]"
                      />
                    </label>
                  </div>
                  <button
                    onclick={() => setFocal({ x: 0.5, y: 0.5, zoom: 1 })}
                    class="mt-3 px-3 py-1.5 text-[10px] uppercase tracking-[0.16em] border border-[#34251c]/20 hover:bg-[#34251c]/5"
                    >{$t("adminBattlesAimReset")}</button
                  >
                </div>
              </SheetPanel>

              <!-- ── Готовая карта (§ 9.10) ─────────────────────────────────
                   Сразу за работой: карту заводят от фигурки, и следующий шаг
                   — её лицо. Картинка несёт всё; поверх неё стоят слова и
                   числа карты, и ставят их мышью на самой карте справа. Здесь
                   — только загрузка и выбор того, что напечатать. -->
              <SheetPanel
                wide
                title={$t("adminBattlesReady")}
                lead={$t("adminBattlesReadyLead")}
              >
                <div class="flex flex-wrap items-center gap-2">
                  <button
                    type="button"
                    onclick={uploadReadyCard}
                    disabled={readyBusy}
                    class="px-3 py-1.5 text-[10px] uppercase tracking-[0.16em] {draftBaked
                      ? 'border border-[#34251c]/20 hover:bg-[#34251c]/5'
                      : 'bg-[#34251c] text-[#f8f1e7]'} disabled:opacity-40"
                    >{readyBusy
                      ? $t("adminBattlesReadyUploading")
                      : draftBaked
                        ? $t("adminBattlesReadyReplace")
                        : $t("adminBattlesReadyUpload")}</button
                  >
                  {#if draftBaked}
                    <button
                      type="button"
                      onclick={inkReadyCard}
                      disabled={readyBusy}
                      class="px-3 py-1.5 text-[10px] uppercase tracking-[0.16em] border border-[#34251c]/20 hover:bg-[#34251c]/5 disabled:opacity-40"
                      >{$t("adminBattlesReadyInkByPicture")}</button
                    >
                    <button
                      type="button"
                      onclick={readyHome}
                      class="px-3 py-1.5 text-[10px] uppercase tracking-[0.16em] border border-[#34251c]/20 hover:bg-[#34251c]/5"
                      >{$t("adminBattlesReadyHome")}</button
                    >
                    <button
                      type="button"
                      onclick={dropReadyCard}
                      class="px-3 py-1.5 text-[10px] uppercase tracking-[0.16em] border border-[#34251c]/20 text-[#6f3b24] hover:bg-[#c65f3c]/10"
                      >{$t("adminBattlesReadyDrop")}</button
                    >
                  {/if}
                </div>

                {#if draftBaked}
                  {#if readyAspect?.off}
                    <p class="mt-3 text-[11px] leading-relaxed text-[#8f2f22]">
                      {$t("adminBattlesReadyAspectOff")
                        .replace("{w}", String(readyAspect.width))
                        .replace("{h}", String(readyAspect.height))}
                    </p>
                  {/if}

                  <p class="mt-3 text-[11px] leading-relaxed italic text-[#8a6a55]">
                    {$t("adminBattlesReadyHowTo")}
                  </p>

                  <!-- Что напечатано. Слова и числа порознь: числа значков
                       (стоимость, сила, здоровье) живут своим слоем и носят
                       свою форму и жетон, но включаются здесь же. -->
                  <div class="mt-4 grid grid-cols-1 gap-4 @2xl:grid-cols-2">
                    <fieldset>
                      <legend
                        class="mb-1.5 text-[9px] uppercase tracking-[0.16em] text-[#8a6a55]"
                        >{$t("adminBattlesReadyWords")}</legend
                      >
                      {#each FREE_TEXT_SLOTS as slot (slot)}
                        <!-- Галочка — печатать ли; имя — открыть панель этой
                             вещи на карте. Включает, если была снята. -->
                        <div class="flex items-center gap-2 py-0.5 text-[12px]">
                          <input
                            type="checkbox"
                            aria-label={$t(freeMarkLabel(slot))}
                            checked={readyShown(slot)}
                            onchange={(e) => setReadyShown(slot, e.currentTarget.checked)}
                          />
                          <button
                            type="button"
                            onclick={() => openReadyMark(slot)}
                            class="text-left underline decoration-dotted decoration-[#34251c]/30 underline-offset-2 hover:text-[#c65f3c] {readyHeld ===
                            slot
                              ? 'text-[#c65f3c]'
                              : ''}">{$t(freeMarkLabel(slot))}</button
                          >
                        </div>
                      {/each}
                    </fieldset>
                    <fieldset>
                      <legend
                        class="mb-1.5 text-[9px] uppercase tracking-[0.16em] text-[#8a6a55]"
                        >{$t("adminBattlesReadyNumbers")}</legend
                      >
                      {#each FREE_SLOTS.filter((one) => !(FREE_TEXT_SLOTS as readonly FreeSlot[]).includes(one)) as slot (slot)}
                        <!-- Галочка — печатать ли; имя — открыть панель этой
                             вещи на карте. Включает, если была снята. -->
                        <div class="flex items-center gap-2 py-0.5 text-[12px]">
                          <input
                            type="checkbox"
                            aria-label={$t(freeMarkLabel(slot))}
                            checked={readyShown(slot)}
                            onchange={(e) => setReadyShown(slot, e.currentTarget.checked)}
                          />
                          <button
                            type="button"
                            onclick={() => openReadyMark(slot)}
                            class="text-left underline decoration-dotted decoration-[#34251c]/30 underline-offset-2 hover:text-[#c65f3c] {readyHeld ===
                            slot
                              ? 'text-[#c65f3c]'
                              : ''}">{$t(freeMarkLabel(slot))}</button
                          >
                        </div>
                      {/each}
                    </fieldset>
                  </div>
                {:else if draft.frameOverride}
                  <p class="mt-3 text-[11px] leading-relaxed italic text-[#8a6a55]">
                    {$t("adminBattlesReadyOwnDress")}
                  </p>
                {/if}
              </SheetPanel>

              <!-- ── What the card says: typed here at a normal size, read live
                   on the card beside it — same `draft`, no second copy. ─────── -->
              <SheetPanel
                wide
                title={$t("adminBattlesSheetPrint")}
                lead={$t("adminBattlesSheetPrintLead")}
                fault={["titleEn", "titleRu", "effectEn", "effectRu"].some((f) =>
                  faults.has(f),
                )}
              >
                <div class="grid grid-cols-2 gap-3">
                  <SheetField
                    label={$t("adminBattlesTitle")}
                    wide
                    required
                    langs={langsOf("title")}
                    onlang={(side) => (editLang = side)}
                    anchor="fault-title"
                    fault={lacks("title", "en") || lacks("title", "ru")}
                    faultNote={lackNote("title")}
                  >
                    <input
                      maxlength="80"
                      value={said(draft, "title")}
                      oninput={(e) => say(draft, "title", e.currentTarget.value)}
                    />
                    <!-- Русские буквы в английском поле карта молча не
                         печатает (`lineInLang`): имя «не появлялось на карте»,
                         и причину приходилось угадывать. -->
                    {#if editLang === "en" && mostlyCyrillic(draft.titleEn ?? "")}
                      <p class="mt-1 text-[11px] leading-snug text-[#8f2f22]">
                        {$t("adminBattlesReadyCyrillicHint")}
                      </p>
                    {/if}
                  </SheetField>
                  <SheetField label={$t("adminBattlesRace")}>
                    <select
                      value={draft.raceId ?? ""}
                      onchange={(e) => selectRace(e.currentTarget.value)}
                    >
                      <option value="">{$t("adminBattlesRaceNone")}</option>
                      {#each races as race (race.id)}
                        <option value={race.id}
                          >{localized(race, "name", editLang)}</option
                        >
                      {/each}
                    </select>
                  </SheetField>
                  <SheetField label={$t("battlesTypeLabel")}>
                    <input
                      maxlength="40"
                      value={said(draft, "type")}
                      oninput={(e) => say(draft, "type", e.currentTarget.value)}
                    />
                  </SheetField>
                  <SheetField
                    label={$t("adminBattlesEffect")}
                    wide
                    required
                    langs={langsOf("effect")}
                    onlang={(side) => (editLang = side)}
                    anchor="fault-effect"
                    fault={lacks("effect", "en") || lacks("effect", "ru")}
                    faultNote={lackNote("effect")}
                  >
                    <textarea
                      maxlength="400"
                      rows="3"
                      value={said(draft, "effect")}
                      oninput={(e) =>
                        say(draft, "effect", e.currentTarget.value, true)}
                    ></textarea>
                    {#if editLang === "en" && mostlyCyrillic(draft.effectEn ?? "")}
                      <p class="mt-1 text-[11px] leading-snug text-[#8f2f22]">
                        {$t("adminBattlesReadyCyrillicHint")}
                      </p>
                    {/if}
                  </SheetField>
                  <!-- Приписка. Карта её печатает, сервер принимает — а поля
                       ввода не было нигде, и задать её можно было только
                       запросом к API. -->
                  <SheetField label={$t("adminBattlesLore")} wide>
                    <textarea
                      maxlength="400"
                      rows="2"
                      value={said(draft, "lore")}
                      oninput={(e) =>
                        say(draft, "lore", e.currentTarget.value, true)}
                    ></textarea>
                  </SheetField>
                </div>
              </SheetPanel>

              <SheetPanel
                title={$t("adminBattlesTraits")}
                anchor="fault-traits"
                fault={faults.has("traitsWithoutAbilities") ||
                  faults.has("traitName") ||
                  faults.has("traitText")}
              >
                {#if !(draft.traits ?? []).length}
                  <p class="mb-2 text-[11px] italic text-[#8a6a55]">
                    {$t("adminBattlesTraitsEmpty")}
                  </p>
                {/if}
                <div class="space-y-2">
                  {#each draft.traits ?? [] as trait, i (i)}
                    <div
                      class="flex items-start gap-1.5 p-2 border border-[#34251c]/10"
                    >
                      <div class="flex-1 min-w-0 space-y-1.5">
                        <input
                          maxlength="60"
                          aria-invalid={half(trait.nameEn, trait.nameRu) &&
                            !said(trait, "name").trim()}
                          placeholder={$t("adminBattlesTraitName")}
                          value={said(trait, "name")}
                          oninput={(e) => say(trait, "name", e.currentTarget.value)}
                          class="w-full px-2 py-1 text-xs bg-transparent border border-[#34251c]/15 outline-none focus:border-[#34251c]/35 aria-[invalid=true]:border-[#8f2f22]/60 aria-[invalid=true]:bg-[#8f2f22]/5"
                        />
                        <input
                          maxlength="200"
                          aria-invalid={!!(trait.nameEn.trim() || trait.nameRu.trim()) &&
                            half(trait.textEn, trait.textRu) &&
                            !said(trait, "text").trim()}
                          placeholder={$t("adminBattlesTraitText")}
                          value={said(trait, "text")}
                          oninput={(e) => say(trait, "text", e.currentTarget.value)}
                          class="w-full px-2 py-1 text-xs bg-transparent border border-[#34251c]/15 outline-none focus:border-[#34251c]/35 aria-[invalid=true]:border-[#8f2f22]/60 aria-[invalid=true]:bg-[#8f2f22]/5"
                        />
                      </div>
                      <div class="flex flex-col gap-0.5 flex-shrink-0">
                        <button
                          type="button"
                          onclick={() => moveTrait(i, -1)}
                          disabled={i === 0}
                          class="px-1.5 text-xs border border-[#34251c]/20 disabled:opacity-30"
                          >↑</button
                        >
                        <button
                          type="button"
                          onclick={() => moveTrait(i, 1)}
                          disabled={i === (draft.traits?.length ?? 0) - 1}
                          class="px-1.5 text-xs border border-[#34251c]/20 disabled:opacity-30"
                          >↓</button
                        >
                        <button
                          type="button"
                          onclick={() => removeTrait(i)}
                          class="px-1.5 text-xs border border-[#34251c]/20 hover:bg-[#c65f3c]/10"
                          >×</button
                        >
                      </div>
                    </div>
                  {/each}
                </div>
                <button
                  type="button"
                  onclick={addTrait}
                  disabled={(draft.traits?.length ?? 0) >= TRAITS_MAX}
                  class="mt-2 px-3 py-1.5 text-[10px] uppercase tracking-[0.16em] border border-[#34251c]/20 hover:bg-[#34251c]/5 disabled:opacity-40"
                  >+ {$t("adminBattlesTraitAdd")}</button
                >
              </SheetPanel>

              <!-- Рамка только для этой карты. На лице карты есть «своя
                   картинка» — она грузит одну фотографию; здесь берут готовый
                   наряд из ящика целиком, вместе с отступами и полосами, иначе
                   собранная из частей рамка на одну карту бы не переехала. -->
              {#if presets.length}
                <SheetPanel
                  title={$t("adminBattlesSheetDress")}
                  lead={$t("adminBattlesSheetDressLead")}
                  note={$t("adminBattlesPresetCardHint")}
                >
                  <BattleFramePicker
                    {presets}
                    bind:chosen={presetChosen}
                    allowNone
                    layout="rack"
                    label={$t("adminBattlesPresetChoose")}
                  />
                  <div class="flex flex-wrap items-center gap-2 mt-2">
                    <button
                      onclick={wearPresetOnCard}
                      disabled={!presetTaken}
                      class="px-3 py-1.5 text-[10px] uppercase tracking-[0.16em] border border-[#34251c]/20 hover:bg-[#34251c]/5 disabled:opacity-40"
                      >{$t("adminBattlesPresetWearCard")}</button
                    >
                    {#if draft.frameOverride}
                      <button
                        onclick={() => (draft.frameOverride = null)}
                        class="px-3 py-1.5 text-[10px] uppercase tracking-[0.16em] border border-[#34251c]/20 hover:bg-[#34251c]/5"
                        >{$t("adminBattlesFrameResetCard")}</button
                      >
                    {/if}
                  </div>
                </SheetPanel>
              {/if}

              <!-- Медальоны, а не два выпадающих списка. Видов три, каналов
                   четыре, и оба перечня закрыты: список прячет весь выбор под
                   одно слово ровно там, где выбор можно показать целиком. -->
              <SheetPanel
                wide
                title={$t("adminBattlesSheetBlow")}
                lead={$t("adminBattlesSheetBlowLead")}
              >
                <p class="mb-2 text-[9px] uppercase tracking-[0.16em] text-[#8a6a55]">
                  {$t("adminBattlesKind")}
                </p>
                <div class="flex flex-wrap gap-x-6 gap-y-3 mb-5">
                  <Medallion
                    icon="unit"
                    caption={$t("adminBattlesKindUnit")}
                    selected={draft.kind === "unit"}
                    onclick={() => (draft.kind = "unit")}
                  />
                  <!-- Помечены, а не убраны: вид карты хранится и ждёт движка,
                       но обещать, что он играет, форма не должна. Опубликовать
                       их и сейчас нельзя — обе требуют здоровья больше нуля, а
                       со здоровьем становятся обычным телом на клетке. -->
                  <Medallion
                    icon="spark"
                    caption={$t("adminBattlesKindSpell")}
                    note={$t("adminBattlesKindDead")}
                    selected={draft.kind === "spell"}
                    onclick={() => (draft.kind = "spell")}
                  />
                  <Medallion
                    icon="relic"
                    caption={$t("adminBattlesKindRelic")}
                    note={$t("adminBattlesKindDead")}
                    selected={draft.kind === "relic"}
                    onclick={() => (draft.kind = "relic")}
                  />
                  <Medallion
                    icon="structure"
                    caption={$t("adminBattlesKindStructure")}
                    note={$t("adminBattlesKindStructureNote")}
                    selected={draft.kind === "structure"}
                    onclick={() => (draft.kind = "structure")}
                  />
                </div>

                <p class="mb-2 text-[9px] uppercase tracking-[0.16em] text-[#8a6a55]">
                  {$t("adminBattlesChannel")}
                </p>
                <div class="flex flex-wrap gap-x-6 gap-y-3">
                  {#each CHANNELS as channel (channel)}
                    <Medallion
                      icon={CHANNEL_ICON[channel]}
                      caption={$t(CHANNEL_LABELS[channel])}
                      selected={draft.attackChannel === channel}
                      onclick={() => (draft.attackChannel = channel)}
                    />
                  {/each}
                </div>

                <!-- Стрелок — отметкой, а не дальностью: дальность 2 бывает и у
                     копья, а копьём через стену города не бьют. Маг (магический
                     урон) бьёт через стены и без отметки. -->
                <label
                  class="mt-4 flex items-start gap-2 text-[11px] leading-relaxed text-[#5f4636]"
                >
                  <input type="checkbox" class="mt-0.5" bind:checked={draft.shoots} />
                  <span>
                    {$t("adminBattlesShoots")}
                    <span class="block italic text-[#8a6a55]">{$t("adminBattlesShootsHint")}</span>
                  </span>
                </label>
              </SheetPanel>

              <!--
                Тело для движка. Отделено от прозы выше не рамкой ради красоты:
                проза печатается на карте и читается человеком, эти числа читает
                только движок, и путать их — та самая ошибка, из-за которой
                правила пытаются разобрать естественный язык.

                Плашка стоит наверху панели, а не внизу листа, как на образце:
                внизу она была бы оторвана от бюджета, который эти же числа и
                судит, — а смотрят на них всегда вместе.
              -->
              <SheetPanel
                wide
                anchor="fault-body"
                title={$t("adminBattlesBody")}
                lead={$t("adminBattlesSheetBodyLead")}
                note={$t("adminBattlesBodyHint")}
                fault={faults.has("noHealth") ||
                  faults.has("costBeyondMana") ||
                  faults.has("overTierBudget")}
              >
                {#snippet aside()}
                  <!-- Живое число, а не сохранённое. Прежде здесь стояло то,
                       что вернул сервер при ПОСЛЕДНЕМ сохранении, а строчкой
                       ниже — живое: два вердикта одним словом из разных
                       моментов времени, и у новой карты первое молчало
                       навсегда. -->
                  {#if weigh}
                    <span
                      class="text-[10px] tabular-nums"
                      style="color: {verdictColour(weigh.balanceIndex)}"
                    >
                      {weigh.totalPoints.toFixed(1)} · {verdictWord(
                        weigh.balanceIndex,
                      )}
                    </span>
                  {:else}
                    <span class="text-[10px] text-[#8a6a55]"
                      >{$t("adminBattlesScalesPending")}</span
                    >
                  {/if}
                {/snippet}

                <!-- 7.4rem — не круглое число ради красоты: с ним девять
                     ячеек ложатся пятью и четырьмя, а не семью и двумя, где
                     две последние растягивались каждая на треть плашки. -->
                <StatPlate min="7.4rem">
                  <StatCell
                    icon={statMark("health")}
                    label={$t("battlesHealthLabel")}
                    anchor="fault-health"
                    fault={faults.has("noHealth")}
                    min={0}
                    max={99}
                    bind:value={draft.health}
                  />
                  <StatCell
                    icon={statMark("power")}
                    label={$t("battlesPowerLabel")}
                    min={0}
                    max={99}
                    bind:value={draft.power}
                  />
                  <StatCell
                    icon={statMark("cost")}
                    label={$t("battlesCostLabel")}
                    anchor="fault-cost"
                    fault={faults.has("costBeyondMana")}
                    min={0}
                    max={20}
                    bind:value={draft.cost}
                  />
                  <!-- Мана карты печатается на лицевой стороне и не играет.
                       Приглушена на плашке, а не убрана: число, которое ни на
                       что не влияет, должно признаваться в этом там, где его
                       набирают. -->
                  <StatCell
                    icon={statMark("mana")}
                    label={$t("battlesManaLabel")}
                    tone="quiet"
                    min={0}
                    max={99}
                    bind:value={draft.mana}
                  />
                  {#each bodyStats as stat (stat.key)}
                    <StatCell
                      icon={statMark(stat.key)}
                      label={$t(stat.label)}
                      min={stat.min}
                      max={stat.max}
                      bind:value={draft[stat.key]}
                    />
                  {/each}
                </StatPlate>
                <details class="mt-1.5">
                  <summary
                    class="text-[10px] uppercase tracking-[0.16em] text-[#8a6a55] cursor-pointer"
                    >{$t("adminBattlesHintOpen")}</summary
                  >
                  <p
                    class="mt-2 text-[10px] leading-snug italic text-[#8a6a55]"
                  >
                    {$t("adminBattlesManaHint")}
                  </p>
                </details>

                <!-- Бюджет чина. Забор, а не весы: сумма очков крупно права
                     («не больше двадцати на третий чин»), а тонко — нет, и
                     вопрос «сыграет ли это» она не решает. Поэтому полоска
                     показывает только, не вылезла ли карта за свой чин. -->
                <div class="mt-4">
                  <div
                    class="flex items-baseline justify-between text-[10px] uppercase tracking-[0.14em]"
                  >
                    <span class="text-[#8a6a55]">{$t("adminBattlesBudget")}</span
                    >
                    <span
                      class="tabular-nums"
                      style="color: {overBudget ? '#8f2f22' : '#5f4636'}"
                    >
                      {weigh ? weigh.totalPoints.toFixed(1) : "—"} / {tierBudget(
                        draft.tier,
                      )}
                    </span>
                  </div>
                  <div class="mt-1 h-1.5 bg-[#34251c]/10">
                    <div
                      class="h-full"
                      style="width: {budgetFill}%; background: {overBudget
                        ? '#8f2f22'
                        : '#4a6141'}"
                    ></div>
                  </div>
                </div>
              </SheetPanel>

              <!--
                ── Способности для движка ───────────────────────────────
                Числа справа считает сервер той же формулой, что и при
                сохранении: браузер не знает ни одного курса.
              -->
              <SheetPanel
                wide
                anchor="fault-abilities"
                title={$t("adminBattlesAbilities")}
                note={$t("adminBattlesAbilitiesHint")}
                fault={faults.has("traitsWithoutAbilities") ||
                  faults.has("abilityName")}
              >
                {#snippet aside()}
                  {#if weigh}
                    <span
                      class="text-[10px] tabular-nums"
                      style="color: {verdictColour(weigh.balanceIndex)}"
                    >
                      {$t("adminBattlesWeighTotal")}
                      {weigh.totalPoints.toFixed(1)}
                      <span class="text-[#8a6a55]"
                        >({$t("adminBattlesWeighBody")}
                        {weigh.bodyPoints.toFixed(1)})</span
                      >
                      · {verdictWord(weigh.balanceIndex)}
                      {#if weigh.suggestedCost !== draft.cost}
                        <span class="text-[#8a6a55]"
                          >· {$t("adminBattlesWeighSuggested")}
                          {weigh.suggestedCost}</span
                        >
                      {/if}
                    </span>
                  {/if}
                {/snippet}

                <!-- Один редактор на весь дом: он же стоит на столе
                     человека в студии. Два таких — это два списка глаголов,
                     которые однажды разойдутся молча. -->
                <BattleAbilities
                  bind:abilities={draft.abilities}
                  pointsOf={abilityPoints}
                  editLang={editLang}
                  shelf={cards}
                />
              </SheetPanel>

              <SheetPanel
                title={$t("adminBattlesSheetPrice")}
                lead={$t("adminBattlesSheetPriceLead")}
                note={$t("adminBattlesPriceHint")}
                anchor="fault-price"
                fault={faults.has("price")}
              >
                <!-- Обязательна цена хотя бы в одной монете, а не обе: пусто
                     значит «за эту монету не продаётся», и это законно. Поэтому
                     звёздочка стоит у обеих, а пояснение одно, под ними. -->
                <div class="grid grid-cols-2 gap-3">
                  <SheetField
                    label={$t("adminBattlesPriceDust")}
                    required
                    fault={faults.has("price")}
                  >
                    <input
                      type="number"
                      min="0"
                      value={draft.priceDust ?? ""}
                      oninput={(e) =>
                        priceInput("priceDust", e.currentTarget.value)}
                      onfocus={selectOnFocus}
                      onwheel={blurOnWheel}
                    />
                  </SheetField>
                  <SheetField
                    label={$t("adminBattlesPriceFeed")}
                    required
                    fault={faults.has("price")}
                  >
                    <input
                      type="number"
                      min="0"
                      value={draft.priceFeed ?? ""}
                      oninput={(e) =>
                        priceInput("priceFeed", e.currentTarget.value)}
                      onfocus={selectOnFocus}
                      onwheel={blurOnWheel}
                    />
                  </SheetField>
                </div>
                <p
                  class="mt-1.5 text-[10px] leading-snug italic {faults.has('price')
                    ? 'text-[#8f2f22]'
                    : 'text-[#8a6a55]'}"
                >
                  <span class="not-italic text-[#c65f3c]">*</span>
                  {$t("adminBattlesRequiredOneOf")}
                </p>

                <!-- Лестница уровней. Заводится сейчас, поднимаются по ней в 1c. -->
                <details class="mt-4 mb-2">
                  <summary
                    class="text-[10px] uppercase tracking-[0.16em] text-[#8a6a55] cursor-pointer"
                    >{$t("adminBattlesHintOpen")}</summary
                  >
                  <p
                    class="mt-2 text-[11px] leading-relaxed italic text-[#8a6a55]"
                  >
                    {$t("adminBattlesLevelPriceHint")}
                  </p>
                </details>
                <div class="grid grid-cols-4 gap-2">
                  {#each [0, 1, 2, 3] as step (step)}
                    <SheetField label={`${step + 1}→${step + 2}`}>
                      <input
                        type="number"
                        min="0"
                        value={draft.levelPriceDust?.[step] ?? ""}
                        oninput={(e) =>
                          levelPriceInput(step, e.currentTarget.value)}
                        onfocus={selectOnFocus}
                        onwheel={blurOnWheel}
                      />
                    </SheetField>
                  {/each}
                </div>

                <!-- Тираж. Стоит рядом с ценами по той же причине, по которой
                     рядом стоит заём: всё это про то, как карта попадает к
                     человеку. Пусто — печатается сколько угодно; число —
                     ограниченный тираж, и когда он кончится, лавка ответит
                     словами, а пыль останется на месте. Ниже уже
                     отпечатанного дом тираж не примет. -->
                <SheetField label={$t("adminBattlesEdition")}>
                  <input
                    type="number"
                    min="0"
                    value={draft.editionSize ?? ""}
                    oninput={(e) =>
                      (draft.editionSize =
                        e.currentTarget.value === ""
                          ? null
                          : Number(e.currentTarget.value))}
                    onfocus={selectOnFocus}
                    onwheel={blurOnWheel}
                  />
                </SheetField>
                <p class="mt-1 text-[11px] leading-relaxed italic text-[#8a6a55]">
                  {draft.minted > 0
                    ? $t("adminBattlesMinted").replace(
                        "{n}",
                        String(draft.minted),
                      )
                    : $t("adminBattlesEditionHint")}
                </p>

                <!-- Заём. Стоит рядом с ценами, потому что это тоже про то, как
                     карта попадает к человеку, — только даром и на время. Без
                     заёма стол это запертая дверь ровно для того, кто пришёл
                     впервые: партия просит шести карт, а у него ноль. -->
                <label
                  class="mt-4 flex items-start gap-2 text-[11px] leading-relaxed text-[#5f4636]"
                >
                  <input
                    type="checkbox"
                    class="mt-0.5"
                    bind:checked={draft.lendable}
                  />
                  <span>
                    {$t("adminBattlesLendable")}
                    <details class="mt-1">
                      <summary
                        class="text-[10px] uppercase tracking-[0.16em] text-[#8a6a55] cursor-pointer"
                        >{$t("adminBattlesHintOpen")}</summary
                      >
                      <p
                        class="mt-2 text-[11px] leading-relaxed italic text-[#8a6a55]"
                      >
                        {$t("adminBattlesLendableHint")}
                      </p>
                    </details>
                  </span>
                </label>
              </SheetPanel>

              <!-- Чем эта карта показывает удар, чару, лечение. Стоит рядом с
                   нарядом, а не в отдельной вкладке: и то и другое — как карта
                   ВЫГЛЯДИТ, и надеваются они одним и тем же жестом. -->
              <SheetPanel title={$t("adminBattlesSheetMotion")}>
                <BattleMotionWear
                  wear={draft.motionWear}
                  {motions}
                  inherited={raceWear}
                  onChange={(raw) => (draft.motionWear = raw)}
                  onOpenBox={() => (view = "motions")}
                />
              </SheetPanel>

              <SheetPanel
                wide
                title={$t("adminBattlesSheetRecord")}
                lead={$t("adminBattlesSheetRecordLead")}
              >
                <div class="grid grid-cols-2 gap-3">
                  <SheetField label={$t("adminBattlesStatus")}>
                    <select bind:value={draft.status}>
                      <option value="draft"
                        >{$t("adminBattlesStatusDraft")}</option
                      >
                      <option value="published"
                        >{$t("adminBattlesStatusPublished")}</option
                      >
                      <option value="retired"
                        >{$t("adminBattlesStatusRetired")}</option
                      >
                      <option value="etude"
                        >{$t("adminBattlesStatusEtude")}</option
                      >
                    </select>
                  </SheetField>
                  <SheetField label={$t("adminBattlesSlug")}>
                    <input bind:value={draft.slug} />
                  </SheetField>
                </div>

                <!-- А вот это НЕ переезжает: снятая карта просто исчезает с
                     доски у всех, кто её называет, и этюд остаётся без тела. -->
                {#if willEmptyEtudes}
                  <p class="mt-2 text-[11px] leading-snug text-[#8f2f22]">
                    {$t("adminBattlesEtudesWillEmpty")}
                    {etudesUsing.map(etudeTitleOf).join(", ")}
                  </p>
                {/if}
                <!-- Слуг — это то, чем карту называют этюды. Раньше правка
                     этого поля осиротила бы их молча; теперь переименование
                     переезжает в них само, и сказать об этом надо здесь, где
                     печатают, а не в примечании к выпуску. -->
                {#if etudesUsing.length}
                  <p class="mt-2 text-[11px] leading-snug text-[#5f4636]">
                    {$t("adminBattlesInEtudes")}
                    {etudesUsing.length}: {etudesUsing
                      .map(etudeTitleOf)
                      .join(", ")}.
                    <span class="italic text-[#8a6a55]"
                      >{$t("adminBattlesSlugCarried")}</span
                    >
                  </p>
                {/if}
              </SheetPanel>
            </div>

            <!-- ── Сама карта ──────────────────────────────────────────────
                 Прибита к верху и стоит в колонке ОДНА. Под ней были наряд и
                 движения, и это не работало ни дня: прибитое не двигает
                 соседей, оно их накрывает, — а у карты посреди рамки дыра, и
                 сквозь неё было видно, как под карту въезжают чужие панели.
                 Колонка тянется во всю высоту листа (потому ряд и не
                 `items-start`), и прибивать внутри неё больше нечего. -->
            <!-- Сложенным столбиком карта не растягивается во всю ширину:
                 она не становится понятнее от того, что стала с ладонь. -->
            <aside
              class="w-full max-w-[360px] flex-shrink-0 @4xl:w-[360px] @4xl:max-w-none"
            >
              <div class="pt-1 @4xl:sticky @4xl:top-0">
                <BattleCard
                  bind:card={draft}
                  {frames}
                  editable={true}
                  frameEditable={true}
                  dressTarget={cardDress}
                  bind:markHeld={readyHeld}
                  {editLang}
                  owned={!facedown}
                  level={previewLevel}
                  interactive={false}
                  transition={false}
                  onEditRace={jumpToRace}
                  onError={(e) => flash(e, 6000)}
                  onfit={(over) => (draftFit = over)}
                />

                <!-- Лампа «не влезло». Полоса свойств не выливается, а
                     прокручивается, и не влезшее просто пропадает: полосы
                     прокрутки на карте никто не видит и не ищет. Мерит сама
                     карта — после укладки и на той ширине, на которой стоит,
                     потому что без ширины у вопроса «влезло ли» ответа нет. -->
                {#if draftFit > 0}
                  <p
                    class="mt-2 flex items-center gap-1.5 text-[10px] uppercase tracking-[0.16em] text-[#8f2f22]"
                  >
                    <span class="w-1.5 h-1.5 rounded-full bg-[#c65f3c]"></span>
                    {$t("adminBattlesFitOver")}
                    {Math.round(draftFit)}px
                  </p>
                {/if}

                <!-- Наряд без окна. Молча это не чинится: где у ЭТОЙ картинки
                     дыра, знает только тот, кто её рисовал. -->
                {#if draftDressBlind}
                  <p
                    class="mt-2 max-w-[42ch] text-[11px] leading-relaxed italic text-[#8f2f22]"
                  >
                    {$t("adminBattlesDressNoWindow")}
                  </p>
                {/if}
                <div class="mt-3">
                  <SheetField label={$t("adminBattlesPreviewLevel")}>
                    <select
                      value={previewLevel ?? ""}
                      onchange={(e) =>
                        (previewLevel =
                          e.currentTarget.value === ""
                            ? null
                            : Number(e.currentTarget.value))}
                    >
                      <option value="">{$t("adminBattlesPreviewNone")}</option>
                      {#each TIERS as step (step)}
                        <option value={step}>{step}</option>
                      {/each}
                    </select>
                  </SheetField>
                </div>
              </div>
            </aside>
          </div>
        </div>

        <!-- ── Годность карты и сама кнопка ────────────────────────────────
             Прибита к низу листа. Слова о годности приходят с сервера тем же
             разбором, которым он откажет, — подсказка и отказ не разойдутся, —
             и читать их надо ровно перед сохранением. Пока полоса ехала вместе
             с колонкой, до неё надо было доскроллить, а причина отказа стояла
             ещё ниже кнопки, которая от неё погасла. -->
        <div
          class="sticky bottom-0 z-10 border-t border-[#34251c]/12 bg-[#f8f1e7]"
        >
          <div
            class="w-full max-w-[1320px] mx-auto px-8 py-3 flex items-center gap-4"
          >
            <button
              onclick={save}
              disabled={saving ||
                missing.length > 0 ||
                blocking.length > 0 ||
                workTaken}
              class="px-4 py-2 text-[10px] uppercase tracking-[0.16em] bg-[#34251c] text-[#f8f1e7] disabled:opacity-40"
              >{$t("adminBattlesSave")}</button
            >
            {#if selectedId}
              <button
                onclick={remove}
                class="px-4 py-2 text-[10px] uppercase tracking-[0.16em] border border-[#34251c]/20 text-[#6f3b24] hover:bg-[#c65f3c]/10"
                >{$t("adminBattlesDelete")}</button
              >
              <ChannelRepost
                kind="card"
                id={selectedId}
                disabled={draft.status !== "published"}
              />
            {/if}
            <!-- Жалоба — кнопка, а не надпись. Пока она была надписью, отказ
                 сообщал, ЧТО не так, и ни слова о том, где это лежит: на листе
                 в восемь панелей «имя на обоих языках» отсылало искать поле
                 имени руками, и на другом языке, о котором в этот миг никто не
                 думает. Теперь она ведёт к полю, по дороге переключая язык на
                 ту сторону, где пусто. -->
            <div class="min-w-0 flex-1 space-y-1">
              <!-- Недостающее — первым и строкой меток: это не объяснение, а
                   перечень, и каждая метка ведёт к своему полю на своём
                   языке. Длинные слова годности ниже — про публикацию. -->
              {#if missing.length}
                <div class="flex flex-wrap items-baseline gap-x-2 gap-y-1">
                  <span
                    class="text-[10px] uppercase tracking-[0.14em] text-[#8f2f22]"
                    >{$t("adminBattlesMissingLead")}</span
                  >
                  {#each missing as field (field)}
                    <button
                      type="button"
                      onclick={() => goToFault(field)}
                      class="px-1.5 py-0.5 text-[11px] leading-none border border-[#8f2f22]/40 text-[#8f2f22] hover:bg-[#8f2f22]/8"
                      >{missingWord(field)}</button
                    >
                  {/each}
                </div>
              {/if}
              {#if blocking.length}
                <p class="text-[10px] uppercase tracking-[0.14em] text-[#8f2f22]">
                  {$t("adminBattlesPublishLead")}
                </p>
              {/if}
              {#each blocking as fault (fault)}
                <button
                  type="button"
                  onclick={() => goToFault(fault)}
                  class="block w-full text-left text-[11px] leading-snug text-[#8f2f22] hover:text-[#c65f3c]"
                >
                  <span class="underline decoration-dotted underline-offset-2"
                    >{faultWord(fault)}</span
                  >
                  <span class="whitespace-nowrap text-[10px] uppercase tracking-[0.14em]"
                    >→ {$t("adminBattlesFaultGo")}</span
                  >
                </button>
              {/each}
              {#each notes as note (note)}
                <p class="text-[11px] leading-snug italic text-[#8a6a55]">
                  {$t(
                    `adminBattlesNote${note[0].toUpperCase()}${note.slice(1)}` as TranslationKey,
                  )}
                </p>
              {/each}
            </div>
            <span
              class="ml-auto flex-shrink-0 text-[10px] uppercase tracking-[0.14em] text-[#8a6a55]"
              ><span class="text-[#c65f3c]">*</span> {$t("adminBattlesRequiredLegend")}</span
            >
          </div>
        </div>
      </div>
    </div>
  {/if}

  {#if picker}
    <BattleAssetPicker
      role={picker.role}
      onPick={(asset) => {
        picker?.apply(asset.url);
        picker = null;
      }}
      onClose={() => (picker = null)}
    />
  {/if}
</div>

<!-- ── Фрагменты этюда ──────────────────────────────────────────────────────
     Одни и те же на «Столе» и на «Поле боя»: этюд один, и два его редактора
     обязаны показывать одно и то же, а не две копии разметки, которые
     однажды разойдутся. -->
{#snippet etudeMeta(inField: boolean)}
        <!-- ── Чем расстановка подписана, если её оставить ────────────────
             Поля стоят над столом, а расстановки не хранят: её всегда даёт
             `benchSetup`. Сохранить можно только то, что стоит на столе
             сейчас, — и только когда на обеих половинах кто-то есть, ровно
             как проверяет сервер. -->
        <div class="mb-6 pb-5 border-b border-[#34251c]/10">
          <p
            class="mb-1 text-[10px] uppercase tracking-[0.16em] text-[#8a6a55]"
          >
            {etudeId ? $t("adminBattlesEtude") : $t("adminBattlesEtudeNew")}
          </p>
          <details class="mb-3">
            <summary
              class="text-[10px] uppercase tracking-[0.16em] text-[#8a6a55] cursor-pointer"
              >{$t("adminBattlesHintOpen")}</summary
            >
            <p
              class="max-w-[62ch] mt-2 text-[11px] leading-relaxed italic text-[#8a6a55]"
            >
              {$t("adminBattlesEtudeHint")}
            </p>
          </details>

          <div class="flex flex-wrap gap-x-4 gap-y-3 items-end">
            {#each [{ label: $t("adminBattlesEtudeTitle") + " · RU", get: () => etudeTitleRu, set: (v: string) => (etudeTitleRu = v), wide: true }, { label: $t("adminBattlesEtudeTitle") + " · EN", get: () => etudeTitleEn, set: (v: string) => (etudeTitleEn = v), wide: true }, { label: $t("adminBattlesEtudeNote") + " · RU", get: () => etudeNoteRu, set: (v: string) => (etudeNoteRu = v), wide: false }, { label: $t("adminBattlesEtudeNote") + " · EN", get: () => etudeNoteEn, set: (v: string) => (etudeNoteEn = v), wide: false }, { label: $t("adminBattlesEtudeTitle") + " · UK", get: () => etudeTitleUk, set: (v: string) => (etudeTitleUk = v), wide: true }, { label: $t("adminBattlesEtudeNote") + " · UK", get: () => etudeNoteUk, set: (v: string) => (etudeNoteUk = v), wide: false }, { label: $t("adminBattlesEtudeTitle") + " · ES", get: () => etudeTitleEs, set: (v: string) => (etudeTitleEs = v), wide: true, desk: false }, { label: $t("adminBattlesEtudeNote") + " · ES", get: () => etudeNoteEs, set: (v: string) => (etudeNoteEs = v), wide: false }, { label: $t("adminBattlesEtudeTitle") + " · DE", get: () => etudeTitleDe, set: (v: string) => (etudeTitleDe = v), wide: true, desk: false }, { label: $t("adminBattlesEtudeNote") + " · DE", get: () => etudeNoteDe, set: (v: string) => (etudeNoteDe = v), wide: false }, { label: $t("adminBattlesEtudeTitle") + " · IT", get: () => etudeTitleIt, set: (v: string) => (etudeTitleIt = v), wide: true, desk: false }, { label: $t("adminBattlesEtudeNote") + " · IT", get: () => etudeNoteIt, set: (v: string) => (etudeNoteIt = v), wide: false }] as field (field.label)}
              <!-- На вкладке поля названия RU / EN / UK стоят над доской; ES / DE / IT — только здесь. -->
              {#if !(inField && field.wide && (field as { desk?: boolean }).desk !== false)}
              <label class="block {field.wide ? 'w-52' : 'w-64'}">
                <span
                  class="block mb-1 text-[9px] uppercase tracking-[0.16em] text-[#8a6a55]"
                  >{field.label}</span
                >
                <input
                  value={field.get()}
                  oninput={(e) => field.set(e.currentTarget.value)}
                  class="w-full px-2 py-1 text-xs bg-transparent border border-[#34251c]/15 outline-none focus:border-[#34251c]/35 aria-[invalid=true]:border-[#8f2f22]/60 aria-[invalid=true]:bg-[#8f2f22]/5"
                />
              </label>
              {/if}
            {/each}

            <label class="block w-44">
              <span
                class="block mb-1 text-[9px] uppercase tracking-[0.16em] text-[#8a6a55]"
                >{$t("adminBattlesEtudeDepth")}</span
              >
              <select
                bind:value={etudeDepth}
                class="w-full px-2 py-1 text-xs bg-transparent border border-[#34251c]/15 outline-none focus:border-[#34251c]/35 aria-[invalid=true]:border-[#8f2f22]/60 aria-[invalid=true]:bg-[#8f2f22]/5"
              >
                {#each BOT_HANDS as hand (hand.depth)}
                  <option value={hand.depth}>{$t(hand.label)}</option>
                {/each}
              </select>
            </label>

            <label class="block w-32">
              <span
                class="block mb-1 text-[9px] uppercase tracking-[0.16em] text-[#8a6a55]"
                >{$t("adminBattlesEtudeReward")}</span
              >
              <input
                type="number"
                min="0"
                max="1000"
                bind:value={etudeReward}
                class="w-full px-2 py-1 text-xs bg-transparent border border-[#34251c]/15 outline-none focus:border-[#34251c]/35 aria-[invalid=true]:border-[#8f2f22]/60 aria-[invalid=true]:bg-[#8f2f22]/5"
              />
            </label>

            <!-- За доведённое до конца. Платится и проигравшему: до сих пор
                 новичок, проигравший первую партию, не получал ровно ничего —
                 худший из возможных ответов на первую же попытку сыграть.
                 Ключ у неё свой, так что фермы это не открывает. -->
            <label class="block w-32">
              <span
                class="block mb-1 text-[9px] uppercase tracking-[0.16em] text-[#8a6a55]"
                >{$t("adminBattlesEtudeFinish")}</span
              >
              <input
                type="number"
                min="0"
                max="1000"
                bind:value={etudeFinish}
                class="w-full px-2 py-1 text-xs bg-transparent border border-[#34251c]/15 outline-none focus:border-[#34251c]/35 aria-[invalid=true]:border-[#8f2f22]/60 aria-[invalid=true]:bg-[#8f2f22]/5"
              />
            </label>

            <label class="block w-44">
              <span
                class="block mb-1 text-[9px] uppercase tracking-[0.16em] text-[#8a6a55]"
                >{$t("adminBattlesEtudeSide")}</span
              >
              <select
                bind:value={etudeSide}
                class="w-full px-2 py-1 text-xs bg-transparent border border-[#34251c]/15 outline-none focus:border-[#34251c]/35 aria-[invalid=true]:border-[#8f2f22]/60 aria-[invalid=true]:bg-[#8f2f22]/5"
              >
                <option value="scripted"
                  >{$t("adminBattlesEtudeSideScripted")}</option
                >
                <option value="deck">{$t("adminBattlesEtudeSideDeck")}</option>
              </select>
            </label>

            <label class="block w-32">
              <span
                class="block mb-1 text-[9px] uppercase tracking-[0.16em] text-[#8a6a55]"
                >{$t("adminBattlesStatus")}</span
              >
              <select
                bind:value={etudeStatus}
                class="w-full px-2 py-1 text-xs bg-transparent border border-[#34251c]/15 outline-none focus:border-[#34251c]/35 aria-[invalid=true]:border-[#8f2f22]/60 aria-[invalid=true]:bg-[#8f2f22]/5"
              >
                <option value="draft">{$t("adminBattlesStatusDraft")}</option>
                <option value="published"
                  >{$t("adminBattlesStatusPublished")}</option
                >
                <option value="retired"
                  >{$t("adminBattlesStatusRetired")}</option
                >
              </select>
            </label>

            <div class="flex gap-2">
              {#if !inField}
              <button
                type="button"
                disabled={!etudeReady || saving}
                onclick={saveEtude}
                class="px-3 py-1.5 text-[10px] uppercase tracking-[0.16em] bg-[#34251c] text-[#f8f1e7] disabled:opacity-40"
                >{$t("adminBattlesEtudeSave")}</button
              >
              {/if}
              {#if etudeId}
                <button
                  type="button"
                  onclick={removeEtude}
                  class="px-3 py-1.5 text-[10px] uppercase tracking-[0.16em] border border-[#34251c]/20"
                  >{$t("adminBattlesEtudeDelete")}</button
                >
              {/if}
            </div>
          </div>

          <!-- Пыль за этюд, а не за победу: переигрывать можно сколько угодно,
               заплатят однажды. Сказано здесь, чтобы число ставили осознанно. -->
          <p
            class="mt-3 max-w-[62ch] text-[11px] leading-relaxed text-[#8a6a55]"
          >
            {$t("adminBattlesEtudeRewardNote")}
          </p>

          <!-- ── Правила этюда ──────────────────────────────────────────────
               Вторая половина замысла: расстановка говорит, кто стоит, правила
               — во что играют. Стол ниже играет ими же, поэтому проверяется
               именно тот этюд, который потом достанется гостю. -->
          <div class="mt-4 pt-4 border-t border-[#34251c]/10">
            <label class="inline-flex items-center gap-2 cursor-pointer">
              <input type="checkbox" bind:checked={etudeOwnRules} />
              <span class="text-[10px] uppercase tracking-[0.16em] text-[#8a6a55]"
                >{$t("adminBattlesRulesOwn")}</span
              >
            </label>
            <details class="mt-1">
              <summary
                class="text-[10px] uppercase tracking-[0.16em] text-[#8a6a55] cursor-pointer"
                >{$t("adminBattlesHintOpen")}</summary
              >
              <p
                class="mt-2 max-w-[62ch] text-[11px] leading-relaxed italic text-[#8a6a55]"
              >
                {$t("adminBattlesRulesHint")}
              </p>
            </details>

            {#if etudeOwnRules}
              <div class="mt-3 flex flex-wrap gap-x-5 gap-y-3 items-end">
                {#each RULE_DIALS as dial (dial.key)}
                  {#if dial.kind === "flag"}
                    <label
                      class="inline-flex items-center gap-2 w-56 cursor-pointer"
                    >
                      <input
                        type="checkbox"
                        checked={!!etudeRules[dial.key]}
                        onchange={(e) =>
                          tune(dial.key, e.currentTarget.checked)}
                      />
                      <span class="text-[11px] text-[#5f4636]"
                        >{$t(dial.label)}</span
                      >
                    </label>
                  {:else}
                    <label class="block w-40">
                      <span
                        class="block mb-1 text-[9px] uppercase tracking-[0.16em] text-[#8a6a55]"
                        >{$t(dial.label)}</span
                      >
                      <input
                        type="number"
                        min={dial.min}
                        max={dial.max}
                        value={etudeRules[dial.key]}
                        oninput={(e) =>
                          tune(dial.key, Number(e.currentTarget.value))}
                        class="w-full px-2 py-1 text-xs bg-transparent border border-[#34251c]/15 outline-none focus:border-[#34251c]/35 aria-[invalid=true]:border-[#8f2f22]/60 aria-[invalid=true]:bg-[#8f2f22]/5"
                      />
                    </label>
                  {/if}
                {/each}
              </div>

              <!-- То же самое, что прочтёт гость на полке. Хранитель, видящий
                   другую строку, правит вслепую. -->
              <p
                class="mt-3 max-w-[62ch] text-[11px] leading-relaxed text-[#5f4636]"
              >
                {#if etudeApart.length}
                  {$t("adminBattlesRulesApart")}:
                  {#each etudeApart as line, i (line.key)}{i > 0
                      ? " · "
                      : " "}{$t(line.key)}{line.amount === null
                      ? ""
                      : ` — ${line.amount}`}{/each}
                {:else}
                  {$t("adminBattlesRulesSame")}
                {/if}
              </p>
              <button
                type="button"
                onclick={() => (etudeRules = { ...HOUSE_RULES })}
                class="mt-2 px-2 py-1 text-[10px] uppercase tracking-[0.16em] border border-[#34251c]/20"
                >{$t("adminBattlesRulesReset")}</button
              >
            {/if}
          </div>
          {#if etudeSide === "deck"}
            <p
              class="mt-2 max-w-[62ch] text-[11px] leading-relaxed text-[#8a6a55]"
            >
              {$t("adminBattlesEtudeSideDeckNote")}
            </p>
          {/if}

          {#if benchGone.length}
            <p
              class="mt-2 max-w-[62ch] text-[11px] leading-relaxed text-[#8f2f22]"
            >
              {$t("adminBattlesEtudeGone")}: {benchGone
                .map(benchTitle)
                .join(", ")}
            </p>
          {/if}
        </div>

{/snippet}

{#snippet etudeHands()}
          <!-- Руки обеих сторон. -->
          <div class="w-64 flex flex-col gap-4">
            {#each [{ side: "keeper" as const, label: $t("adminBattlesBenchKeeperHalf") }, { side: "player" as const, label: $t("adminBattlesBenchGuestHalf") }] as row (row.side)}
              <div>
                <p
                  class="mb-1 text-[10px] uppercase tracking-[0.16em] text-[#8a6a55]"
                >
                  {$t("adminBattlesBenchHand")} · {row.label}
                </p>
                <select
                  value=""
                  onchange={(e) => {
                    benchAddToHand(row.side, e.currentTarget.value);
                    e.currentTarget.value = "";
                  }}
                  class="w-full px-2 py-1 text-xs bg-transparent border border-[#34251c]/15 outline-none focus:border-[#34251c]/35 aria-[invalid=true]:border-[#8f2f22]/60 aria-[invalid=true]:bg-[#8f2f22]/5"
                >
                  <option value="">+</option>
                  {#each benchable as c (c.id)}
                    <option value={c.slug}>{localized(c, "title", $lang)}</option>
                  {/each}
                </select>
                <div class="mt-1 flex flex-wrap gap-1">
                  {#each benchHands[row.side] as slug, i (i)}
                    <button
                      type="button"
                      onclick={() => benchDropFromHand(row.side, i)}
                      class="px-1.5 py-0.5 text-[11px] border hover:bg-[#c65f3c]/10 {gone(
                        slug,
                      )
                        ? 'border-[#8f2f22]/40 text-[#8f2f22]'
                        : 'border-[#34251c]/15'}">{benchTitle(slug)} ×</button
                    >
                  {:else}
                    <span class="text-[11px] italic text-[#8a6a55]"
                      >{$t("adminBattlesBenchEmpty")}</span
                    >
                  {/each}
                </div>
              </div>
            {/each}

            <label class="flex items-center gap-2 text-[11px] text-[#5f4636]">
              <input type="checkbox" bind:checked={benchBoth} />
              {$t("adminBattlesBenchBothSides")}
            </label>

            <div class="flex flex-wrap gap-2">
              <button
                type="button"
                disabled={!benchReady || benchBusy}
                onclick={benchStart}
                class="px-3 py-1.5 text-[10px] uppercase tracking-[0.16em] bg-[#34251c] text-[#f8f1e7] disabled:opacity-40"
                >{$t("adminBattlesBenchStart")}</button
              >
              <button
                type="button"
                disabled={!benchReady || benchBusy}
                onclick={() => benchCall(null, true)}
                class="px-3 py-1.5 text-[10px] uppercase tracking-[0.16em] border border-[#34251c]/25 disabled:opacity-40"
                >{$t("adminBattlesBenchPlayOut")}</button
              >
              <button
                type="button"
                disabled={!benchJournal.length || benchBusy}
                onclick={benchUndo}
                class="px-3 py-1.5 text-[10px] uppercase tracking-[0.16em] border border-[#34251c]/20 disabled:opacity-40"
                >{$t("adminBattlesBenchUndo")}</button
              >
              <button
                type="button"
                onclick={benchReset}
                class="px-3 py-1.5 text-[10px] uppercase tracking-[0.16em] border border-[#34251c]/20"
                >{$t("adminBattlesBenchReset")}</button
              >
            </div>
            {#if !benchReady}
              <p class="text-[11px] italic text-[#8a6a55]">
                {$t("adminBattlesBenchNeedsBodies")}
              </p>
            {/if}
          </div>


{/snippet}

{#snippet etudePlay()}
          <!-- Сама партия. -->
          {#if benchMatch}
            <div class="w-[24rem]">
              <!-- Исход рисует сама сцена — сургучной печатью. Второй строки
                   под доской здесь больше нет: стол должен видеть ровно то,
                   что увидит гость. -->
              <BattleScene
                match={benchMatch}
                backdrop={benchBackground}
                {cards}
                {frames}
                {motions}
                busy={benchBusy}
                control={benchBoth ? "both" : "player"}
                onact={(a) => benchCall(a)}
              />
            </div>
          {/if}
{/snippet}

{#snippet etudeLog()}
        <!-- Журнал. Ради разбора урона он и нужен: видно, почему три, а не восемь. -->
        {#if bench && bench.events.length}
          <div class="mt-8 max-w-3xl">
            <p
              class="mb-2 text-[10px] uppercase tracking-[0.16em] text-[#8a6a55]"
            >
              {$t("adminBattlesBenchLog")}
            </p>
            <ul class="text-[11px] leading-relaxed text-[#5f4636] font-mono">
              {#each bench.events as e, i (i)}
                <li>{benchLine(e)}</li>
              {/each}
            </ul>
          </div>
        {/if}
{/snippet}

<!-- Город, предупреждения штурма и проверка ботами — над доской поля. -->
{#snippet siegeTools()}
  <div class="mt-3 flex flex-col gap-2">
    <div class="flex flex-wrap items-center gap-3">
      <button
        type="button"
        onclick={makeCity}
        class="px-3 py-1.5 text-[10px] uppercase tracking-[0.16em] bg-[#6f3b24] text-[#f8f1e7] hover:bg-[#34251c]"
        >{$t("adminBattlesCityMake")}</button
      >
      <span class="max-w-[60ch] text-[11px] leading-snug text-[#8a6a55]">{$t("adminBattlesCityHint")}</span>
    </div>
    {#each siegeWarns as warning (warning)}
      <p class="flex flex-wrap items-center gap-2 text-[11px] text-[#8f2f22]">
        <span>{warning === "idleToll" ? $t("adminBattlesSiegeWarnIdle") : $t("adminBattlesSiegeWarnTime")}</span>
        <button
          type="button"
          onclick={() => fixSiege(warning)}
          class="px-2 py-0.5 text-[10px] uppercase tracking-[0.14em] border border-[#8f2f22]/40 hover:bg-[#8f2f22]/5"
          >{$t("adminBattlesSiegeFix")}</button
        >
      </p>
    {/each}
    <div class="flex flex-wrap items-center gap-3">
      <button
        type="button"
        disabled={!benchReady || (!!probe && !probe.report && !probe.failed)}
        onclick={runProbe}
        class="px-3 py-1.5 text-[10px] uppercase tracking-[0.16em] border border-[#34251c]/25 disabled:opacity-40"
        >{$t("adminBattlesProbe")}</button
      >
      {#if probe && !probe.report && !probe.failed}
        <span class="text-[11px] italic text-[#8a6a55]">{$t("adminBattlesProbeRunning")}</span>
      {:else if probe?.failed}
        <span class="text-[11px] text-[#8f2f22]">{$t("adminBattlesProbeFailed")}</span>
      {:else if probe?.report}
        <span class="text-[11px] text-[#5f4636] tabular-nums">
          {$t("adminBattlesProbeSkilled")} {probe.report.skilledTaken} {$t("adminBattlesProbeOf")}
          {probe.report.skilledPlayed}, {$t("adminBattlesProbeGreedy")} — {probe.report.greedyTaken}
          {$t("adminBattlesProbeOf")} {probe.report.greedyPlayed}{#if probeSays?.pace}
            · <b>{$t(probeSays.pace === "easy" ? "adminBattlesProbeEasy" : probeSays.pace === "hard" ? "adminBattlesProbeHard" : "adminBattlesProbeFair")}</b>{/if}{#if probeSays?.random}
            · {$t("adminBattlesProbeRandom")}{/if}{#if !probe.report.finished}
            · {$t("adminBattlesProbePartial")}{/if}
        </span>
        {#if probeStale}
          <span class="text-[11px] text-[#c65f3c]">{$t("adminBattlesProbeStale")}</span>
        {/if}
      {/if}
    </div>
    {#if probe?.report}
      <p class="text-[10px] italic text-[#8a6a55]">{$t("adminBattlesProbeNote")}</p>
    {/if}
  </div>
{/snippet}

<!-- Отметки выбранной карты — под палитрой поля, без похода на «Карты». -->
{#snippet cardMarks(card: BattleCardDto)}
  <div class="mt-2 p-2 border border-[#34251c]/12 flex flex-col gap-1.5">
    <p class="text-[9px] uppercase tracking-[0.16em] text-[#8a6a55]">{$t("adminBattlesCardMarks")}</p>
    <label class="flex items-start gap-2 text-[11px] text-[#5f4636]">
      <input
        type="checkbox"
        class="mt-0.5"
        checked={!!card.shoots}
        onchange={(e) => markCard(card, { shoots: e.currentTarget.checked })}
      />
      <span>{$t("adminBattlesShoots")}</span>
    </label>
    <label class="flex items-start gap-2 text-[11px] text-[#5f4636]">
      <input
        type="checkbox"
        class="mt-0.5"
        checked={card.kind === "structure"}
        onchange={(e) => markCard(card, { kind: e.currentTarget.checked ? "structure" : "unit" })}
      />
      <span>{$t("adminBattlesKindStructure")} — {$t("adminBattlesKindStructureNote")}</span>
    </label>
  </div>
{/snippet}
