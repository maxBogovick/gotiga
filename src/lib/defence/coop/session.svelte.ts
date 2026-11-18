// «Оборона работы» вместе: соединение с партией, описание партии, склеивание кадров.
// Правил боя здесь нет: сервер гоняет движок сам, страница шлёт ввод и команды и рисует снимки
// (`src-tauri/server/src/coop.rs`, `TASKS-DEFENCE-MULTIPLAYER.md`).

import { api } from '$lib/api';
import type { CoopLobby, DefenceCommand, DefenceEvent, DefenceState } from '../types';
import { setRoom } from '../engine';

/** Экономика места: то же, что поля партии у одиночной (`defence-core/src/coop.rs`, `Econ`). */
const ECON = [
  'dust',
  'dustEarned',
  'mods',
  'quick',
  'bought',
  'shop',
  'offer',
  'rewards',
  'repairs',
  'retakes',
  'moreUsed',
  'bannedRewards',
  'bannedItems',
  'extraPoints',
  'freePoints',
  'offerSeed',
] as const;

export type CoopLink = 'idle' | 'connecting' | 'open' | 'closed';

export class CoopSession {
  link = $state<CoopLink>('idle');
  lobby = $state<CoopLobby | null>(null);
  /** Своё место (из первого сообщения). Места на этом экране добавляются позже и берутся из описания партии. */
  private ownKey = $state<string | null>(null);
  private watchOnly = false;
  /** Слова отказа, после которых соединение не возобновляется: повтор ничего не изменит. */
  private static readonly FATAL = new Set(['unauthorized', 'coopNoRoom', 'coopNotSeated', 'coopBadPassword', 'coopWatchFull', 'coopStarted']);
  private static readonly RETRY_MAX = 12;
  /** Слово отказа или обрыва, для строки состояния. */
  error = $state<string | null>(null);
  /** Голосование: за что, сколько «за» и сколько нужно. */
  vote = $state<{ kind: string; yes: number; of: number } | null>(null);
  /** Состояние партии: склеено из кадров, с числами баланса. */
  game = $state.raw<DefenceState | null>(null);
  /** Состояние кадром раньше и миг, когда пришло новое: между ними рисуется сглаживание. */
  prev = $state.raw<DefenceState | null>(null);
  frameAt = 0;
  frameGap = 66;
  /** События последних кадров: поле читает и забывает. */
  events: DefenceEvent[] = [];

  private ws: WebSocket | null = null;
  private room = '';
  private token = '';
  private password: string | undefined;
  private raw: Record<string, unknown> = {};
  private balance: unknown = null;
  private retry = 0;
  private timer = 0;
  private closedOnPurpose = false;
  /** Что последним ушло по каждому месту: повторы не шлём. */
  private lastInput = new Map<number, { key: string; at: number }>();

  /** Места на этом экране: своё и добавленные здесь; ввод и «Подготовка» у каждого свои. */
  readonly you = $derived(this.lobby && this.ownKey ? this.lobby.seats.filter((s) => s.key === this.ownKey).map((s) => s.seat) : []);
  /** Моё место (первое из своих). */
  readonly seat = $derived(this.you[0] ?? 0);
  readonly isOrganizer = $derived(!!this.lobby && this.you.includes(this.lobby.organizer));
  readonly playing = $derived(this.lobby?.phase === 'playing');

  connect(room: string, token: string, opts: { watch?: boolean; password?: string } = {}) {
    this.close();
    this.reset();
    this.room = room;
    this.token = token;
    this.password = opts.password;
    this.watchOnly = !!opts.watch;
    this.closedOnPurpose = false;
    this.open(this.watchOnly);
  }

  private open(watch: boolean) {
    this.link = 'connecting';
    const ws = new WebSocket(api.coopSocketUrl(this.room, watch));
    this.ws = ws;
    ws.onopen = () => {
      if (this.ws !== ws) return;
      // Ключ входа — первым сообщением: в адрес он не попадает.
      ws.send(JSON.stringify({ t: 'hello', token: this.token, password: this.password }));
      this.link = 'open';
      // Сервер мог перезапуститься: прежний ввод и голосование недействительны.
      this.lastInput.clear();
      this.vote = null;
    };
    ws.onmessage = (m) => {
      if (this.ws === ws) this.onMessage(String(m.data));
    };
    ws.onclose = () => {
      // Закрытый нами сокет или сокет прежней партии ничего не меняет.
      if (this.ws !== ws) return;
      this.link = 'closed';
      if (this.closedOnPurpose || this.lobby?.phase === 'won' || this.lobby?.phase === 'lost') return;
      if (this.retry >= CoopSession.RETRY_MAX) {
        this.error ??= 'unreachable';
        return;
      }
      // Обрыв: возвращаемся на то же место, пока сервер держит партию. Пауза растёт, пока соединение не доказало себя.
      const wait = Math.min(8000, 500 * 2 ** this.retry++);
      this.timer = window.setTimeout(() => this.open(watch), wait);
    };
  }

  close() {
    this.closedOnPurpose = true;
    window.clearTimeout(this.timer);
    const ws = this.ws;
    // Сначала снимаем сокет с сессии: его запоздалый `onclose` уже ничего не изменит.
    this.ws = null;
    ws?.close();
    this.link = 'idle';
  }

  /** Всё, что осталось от прошлой партии, — прочь. */
  reset() {
    this.lobby = null;
    this.game = null;
    this.prev = null;
    this.frameAt = 0;
    this.vote = null;
    this.error = null;
    this.events = [];
    this.raw = {};
    this.balance = null;
    this.ownKey = null;
    this.retry = 0;
    this.lastInput.clear();
  }

  private onMessage(text: string) {
    let m: any;
    try {
      m = JSON.parse(text);
    } catch {
      return;
    }
    switch (m.t) {
      case 'lobby':
        this.lobby = m;
        if (typeof m.youKey === 'string') this.ownKey = m.youKey;
        // Соединение доказало себя: паузы переподключения начинаются заново.
        this.retry = 0;
        break;
      case 'balance':
        this.balance = m.balance;
        break;
      case 'frame':
        this.onFrame(m);
        break;
      case 'vote':
        this.vote = { kind: m.kind, yes: m.yes, of: m.of };
        break;
      case 'voteEnd':
        this.vote = null;
        break;
      case 'err':
        this.error = String(m.why);
        if (CoopSession.FATAL.has(String(m.why))) this.closedOnPurpose = true;
        break;
      case 'closed':
        this.closedOnPurpose = true;
        this.error = 'closed';
        break;
    }
  }

  private onFrame(m: { tick: number; full: boolean; state: Record<string, unknown>; gone: string[]; events: DefenceEvent[] }) {
    if (m.full) this.raw = {};
    Object.assign(this.raw, m.state);
    for (const k of m.gone ?? []) delete this.raw[k];
    // Нет числа баланса — нельзя рисовать цены; ждём сообщение `balance` (оно идёт вместе с полным кадром).
    const next = { ...this.raw, balance: this.balance } as unknown as DefenceState;
    setRoom(next.room);
    const now = performance.now();
    if (this.frameAt) this.frameGap = Math.max(16, Math.min(200, now - this.frameAt));
    this.prev = this.game;
    this.frameAt = now;
    this.game = next;
    if (m.events?.length) this.events.push(...m.events);
    if (this.events.length > 400) this.events.splice(0, this.events.length - 400);
  }

  private send(v: unknown) {
    if (this.ws?.readyState === WebSocket.OPEN) this.ws.send(JSON.stringify(v));
  }

  /** Вид состояния для места: его экономика в верхних полях — как у одиночной партии (панели читают их). */
  viewFor(seat: number): DefenceState | null {
    const g = this.game;
    if (!g) return null;
    const own = (g as unknown as { players?: Record<string, unknown>[] }).players?.[seat];
    if (!own) return g;
    const out: Record<string, unknown> = { ...g };
    for (const k of ECON) if (k in own) out[k] = own[k];
    return out as unknown as DefenceState;
  }

  /** Ввод места: движение, нажатия и прицел. Не чаще 30 раз в секунду, без повторов. `drop` — выбросить оружие: 1 — последнее, 2 и дальше — слот (номер минус два). */
  input(held: number, pressed: number, aimX: number, aimY: number, auto: boolean, seat = this.seat, force = false, drop = 0) {
    const key = `${held}:${Math.round(aimX / 50)}:${Math.round(aimY / 50)}:${auto}`;
    const now = performance.now();
    const last = this.lastInput.get(seat);
    if (!pressed && !drop && !force && last && (key === last.key || now - last.at < 33)) return;
    this.lastInput.set(seat, { key, at: now });
    this.send({ t: 'input', seat, held, pressed, aimX: Math.round(aimX), aimY: Math.round(aimY), auto, ...(drop ? { drop } : {}) });
  }

  command(cmd: DefenceCommand, seat = this.seat) {
    this.send({ t: 'cmd', seat, cmd });
  }

  /** Место на этом экране — без своей учётной записи: карта гостя, награды нет. */
  async addLocal(token: string) {
    if (!this.lobby) return;
    await api.coopLocal(token, this.lobby.id);
  }

  async removeLocal(token: string, seat: number) {
    if (this.lobby) await api.coopLocalRemove(token, this.lobby.id, seat);
  }

  async renameLocal(token: string, seat: number, name: string) {
    if (this.lobby) await api.coopLocalName(token, this.lobby.id, seat, name);
  }

  /** Сменить карту места этого экрана (`seat` — его номер); `card` — слаг. */
  async setCard(token: string, card: string, seat: number, local: boolean) {
    if (this.lobby) await api.coopCard(token, this.lobby.id, { card, local, ...(local ? { seat } : {}) });
  }

  ready(ready: boolean) {
    this.send({ t: 'ready', seat: this.seat, ready });
  }

  start() {
    this.send({ t: 'start' });
  }

  nextWave() {
    this.send({ t: 'nextWave' });
  }

  voteFor(kind: 'pause' | 'giveUp', yes = true) {
    this.send({ t: 'vote', kind, yes });
  }

  resume() {
    this.send({ t: 'resume' });
  }

  leave() {
    // Зритель ничего не шлёт: любое сообщение сервер считает нарушением.
    if (!this.watchOnly) this.send({ t: 'leave' });
    this.close();
  }

  /** Ввод всех мест остановить сразу: вкладка ушла в фон, окно потеряло фокус. */
  stopAll(aim: { x: number; y: number }) {
    for (const seat of this.you) this.input(0, 0, aim.x, aim.y, true, seat, true);
  }
}
