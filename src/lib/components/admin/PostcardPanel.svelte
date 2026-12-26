<script lang="ts">
  // Открытка покупателю: одна сторона 10×15 см для фотопечати. Фото новой
  // работы — до краёв листа и сколько возможно в высоту; под ним узкая полоса:
  // обращение, пара строк благодарности, подпись, адрес сайта и QR-код.
  //
  // Весь текст набран ОДНОЙ гарнитурой (EB Garamond, прямой и курсив): у
  // Fraunces на сайте нет кириллицы, и «Dear Дуся» печаталось двумя шрифтами.
  //
  // Рисует её ОДИН холст 1200×1800 (10×15 см при 300 точках на дюйм), и он же
  // — предпросмотр: уменьшен стилем, но это те же пиксели, что уйдут в JPG.
  // Второй, «экранный» рисунок однажды разошёлся бы с напечатанным.
  //
  // Имя покупателя никуда не сохраняется. Текст и подпись, если их поправили,
  // помнятся в localStorage — это заготовка на следующие посылки.
  import { onMount, untrack } from 'svelte';
  import QRCode from 'qrcode';
  import { api, resolveMediaUrl } from '$lib/api';
  import { t } from '$lib/i18n';
  import { SITE_URL } from '$lib/site';
  import { figurineHref } from '$lib/figurineHref';
  import type { Figurine, FigurineListItem } from '$lib/types/api';
  import WorkPicker from './WorkPicker.svelte';

  const W = 1200;
  const H = 1800;
  /** 1 мм при 300 dpi. */
  const MM = 300 / 25.4;
  /** Фотосалон срезает до 2–3 мм с края: ничего важного ближе 5 мм. */
  const SAFE = Math.round(5 * MM);
  /** Поля текстовой полосы: чуть дальше безопасной границы. */
  const LEFT = SAFE + 6;
  const RIGHT = W - SAFE - 6;
  /** Базовая линия нижней строки (подпись, адрес) и низ QR. */
  const BASE = H - SAFE - 4;
  /** 2 см: меньше этого телефоны читают QR с бумаги не всегда с первого раза. */
  const QR_SIZE = Math.round(20 * MM);
  /** Колонка текста — до QR с просветом. */
  const COL_RIGHT = RIGHT - QR_SIZE - 40;
  const SERIF = `'EB Garamond', Georgia, serif`;
  /** Кегли при 300 dpi: 35 px ≈ 8,4 пт, 25 px ≈ 6 пт. */
  const BODY_SIZES = [35, 33, 31];
  const BODY_MAX_LINES = 3;

  const INK = '#34251c';
  const DEEP = '#6f3b24';
  const PAPER = '#f8f1e7';
  const RULE = '#d8c6b1';

  const VARIANTS = [
    'thank you for giving my work a home. While it was travelling to you, a new one was born at my workbench — here it is.',
    'thank you. Something from my workbench now lives with you. This is the one that came after it.',
    'thank you for letting one of my figures travel so far. The old house keeps making new ones — this is the latest.',
  ];
  const TEXT_KEY = 'gotiga_postcard_text';
  const SIGN_KEY = 'gotiga_postcard_signature';
  /** Работа, фото и кадр: одна новая работа уходит во много посылок, и от
   *  открытки к открытке меняется только имя. */
  const SETUP_KEY = 'gotiga_postcard_setup';
  type Setup = { workId: string; photoId: string | null; ownName: string; zoom: number; panX: number; panY: number };

  let figurines = $state<FigurineListItem[]>([]);
  let workId = $state('');
  let work = $state<Figurine | null>(null);
  let photoUrl = $state('');
  /** id фото работы, или 'own' — своё с диска. */
  let photoId = $state<string | null>(null);
  let ownFileName = $state('');
  /** Пока прошлый выбор не восстановлен, сохранять нечего: иначе пустое
   *  начальное состояние затёрло бы его. */
  let restored = false;
  let restorePhotoId: string | null = null;
  let pendingCrop: { photoId: string | null; zoom: number; panX: number; panY: number } | null = null;

  let buyer = $state('');
  let body = $state(VARIANTS[0]);
  let signature = $state('');
  let authorName = '';

  let zoom = $state(1);
  let panX = $state(0);
  let panY = $state(0);

  let canvas = $state<HTMLCanvasElement | null>(null);
  let image = $state<HTMLImageElement | null>(null);
  let imageTainted = $state(false);
  let imageError = $state('');
  let qrImage = $state<HTMLImageElement | null>(null);
  let fontsReady = $state(0);
  let overflow = $state(false);
  let downloadError = $state('');

  // Адрес короче — QR реже и читается с 14 мм. Есть работы, у которых адрес
  // собран из ссылки Etsy (200+ знаков): им — по номеру, страница откроется так же.
  let qrTarget = $derived(
    work
      ? `${SITE_URL}${figurineHref((work.slug ?? '').length > 48 ? { id: work.id, slug: null } : work)}`
      : SITE_URL,
  );
  let workHidden = $derived(!!workId && figurines.find((f) => f.id === workId)?.isVisible === false);
  let workPhotos = $derived(
    (work?.images ?? []).map((img) => ({
      id: img.id,
      thumb: resolveMediaUrl(img.thumbUrl ?? img.url) ?? '',
      full: resolveMediaUrl(img.originalUrl ?? img.url) ?? '',
    })),
  );

  // ── Данные ────────────────────────────────────────────────────────────

  onMount(async () => {
    let setup: Setup | null = null;
    try {
      const saved = localStorage.getItem(TEXT_KEY);
      if (saved) body = saved;
      const sign = localStorage.getItem(SIGN_KEY);
      if (sign) signature = sign;
      setup = JSON.parse(localStorage.getItem(SETUP_KEY) ?? 'null');
    } catch { /* приватное окно или испорченная запись */ }

    // Своё фото ставится раньше работы: выбранная работа иначе подложила бы
    // своё первое фото поверх него.
    if (setup) {
      pendingCrop = { photoId: setup.ownName ? 'own' : setup.photoId, zoom: setup.zoom, panX: setup.panX, panY: setup.panY };
      if (setup.ownName) {
        const blob = await ownPhoto('get').catch(() => undefined);
        if (blob) {
          ownFileName = setup.ownName;
          choosePhoto(URL.createObjectURL(blob), 'own');
        }
      } else {
        restorePhotoId = setup.photoId;
      }
      workId = setup.workId ?? '';
    }
    restored = true;

    const [figs, profile] = await Promise.all([
      api.getAllFigurinesAdmin().catch(() => [] as FigurineListItem[]),
      api.getAuthorProfile().catch(() => null),
    ]);
    figurines = figs;
    authorName = profile?.name?.trim() ?? '';
    if (!signature) signature = authorName;

  });

  // Шрифты сайта разбиты по алфавитам, и браузер грузит кусок только тогда,
  // когда его попросили с нужными буквами. Холст сам не просит — поэтому
  // просим за него тем текстом, который сейчас на открытке, и перерисовываем.
  $effect(() => {
    const sample = `Dear ${buyer} ${body} ${signature} RITUNIA.COM`;
    let alive = true;
    Promise.all([
      document.fonts.load(`400 35px 'EB Garamond'`, sample),
      document.fonts.load(`italic 400 48px 'EB Garamond'`, sample),
      document.fonts.load(`500 25px 'EB Garamond'`, sample),
    ]).catch(() => {}).then(() => { if (alive) fontsReady += 1; });
    return () => { alive = false; };
  });

  // Выбрали работу — подтянуть её фото и поставить первое.
  $effect(() => {
    const id = workId;
    if (!id) { work = null; return; }
    let alive = true;
    api.getFigurine(id).then((f) => {
      if (!alive) return;
      work = f;
      if (!untrack(() => ownFileName)) {
        const remembered = restorePhotoId ? f?.images?.find((i) => i.id === restorePhotoId) : undefined;
        restorePhotoId = null;
        const first = remembered ?? f?.images?.find((i) => i.imageType === 'face') ?? f?.images?.[0];
        if (first) choosePhoto(resolveMediaUrl(first.originalUrl ?? first.url) ?? '', first.id);
      }
    }).catch(() => { if (alive) work = null; });
    return () => { alive = false; };
  });

  // QR пересобирается, когда меняется адрес.
  $effect(() => {
    const target = qrTarget;
    let alive = true;
    QRCode.toDataURL(target, {
      errorCorrectionLevel: 'M',
      margin: 0,
      width: QR_SIZE * 2,
      color: { dark: INK, light: '#00000000' },
    }).then((url) => {
      const img = new Image();
      img.onload = () => { if (alive) qrImage = img; };
      img.src = url;
    });
    return () => { alive = false; };
  });

  // Работа, фото и кадр сохраняются на каждое изменение.
  $effect(() => {
    const setup: Setup = { workId, photoId: photoId === 'own' ? null : photoId, ownName: ownFileName, zoom, panX, panY };
    if (!restored) return;
    try { localStorage.setItem(SETUP_KEY, JSON.stringify(setup)); } catch { /* приватное окно */ }
  });

  // Своё фото с диска — в IndexedDB браузера: в localStorage снимок в
  // несколько мегабайт не помещается, а ссылка blob: умирает с вкладкой.
  function ownPhoto(op: 'get'): Promise<Blob | undefined>;
  function ownPhoto(op: 'put', file: Blob): Promise<unknown>;
  function ownPhoto(op: 'get' | 'put', file?: Blob): Promise<unknown> {
    return new Promise((resolve, reject) => {
      const open = indexedDB.open('gotiga_postcard', 1);
      open.onupgradeneeded = () => open.result.createObjectStore('photo');
      open.onerror = () => reject(open.error);
      open.onsuccess = () => {
        const db = open.result;
        const store = db.transaction('photo', op === 'get' ? 'readonly' : 'readwrite').objectStore('photo');
        const req = op === 'get' ? store.get('own') : store.put(file, 'own');
        req.onsuccess = () => { resolve(req.result); db.close(); };
        req.onerror = () => { reject(req.error); db.close(); };
      };
    });
  }

  function choosePhoto(url: string, id: string | null) {
    if (!url) return;
    ownFileName = url.startsWith('blob:') ? ownFileName : '';
    photoUrl = url;
    photoId = id;
    zoom = 1; panX = 0; panY = 0;
    imageError = '';
    downloadError = '';
    loadImage(url, true);
  }

  // Сначала с запросом CORS: тогда холст можно выгрузить в файл. Если сервер
  // картинку так не отдаёт — загрузить как есть, чтобы хотя бы видеть, и
  // честно сказать, что скачать не выйдет.
  function loadImage(url: string, cors: boolean) {
    const img = new Image();
    if (cors && !url.startsWith('blob:')) img.crossOrigin = 'anonymous';
    img.onload = () => {
      if (photoUrl !== url) return;
      image = img;
      // Кадр прошлого раза — тому же фото, что тогда.
      if (pendingCrop && pendingCrop.photoId === photoId) {
        zoom = pendingCrop.zoom || 1;
        panX = pendingCrop.panX || 0;
        panY = pendingCrop.panY || 0;
      }
      pendingCrop = null;
      imageTainted = !cors && !url.startsWith('blob:') && isForeign(url);
    };
    img.onerror = () => {
      if (photoUrl !== url) return;
      if (cors && !url.startsWith('blob:')) loadImage(url, false);
      else { image = null; imageError = $t('adminPostcardPhotoFailed'); }
    };
    img.src = url;
  }

  function isForeign(url: string): boolean {
    try { return new URL(url, location.href).origin !== location.origin; } catch { return false; }
  }

  function onOwnFile(e: Event) {
    const file = (e.currentTarget as HTMLInputElement).files?.[0];
    if (!file) return;
    if (photoUrl.startsWith('blob:')) URL.revokeObjectURL(photoUrl);
    ownFileName = file.name;
    choosePhoto(URL.createObjectURL(file), 'own');
    ownPhoto('put', file).catch(() => { /* не сохранилось — останется до закрытия вкладки */ });
    (e.currentTarget as HTMLInputElement).value = '';
  }

  function pickVariant(i: number) {
    body = VARIANTS[i];
    rememberText();
  }

  function rememberText() {
    try { localStorage.setItem(TEXT_KEY, body); } catch { /* приватное окно */ }
  }

  function rememberSignature() {
    try {
      if (signature.trim() && signature.trim() !== authorName) localStorage.setItem(SIGN_KEY, signature);
      else localStorage.removeItem(SIGN_KEY);
    } catch { /* приватное окно */ }
  }

  // ── Кадр фото ─────────────────────────────────────────────────────────

  /** Место фото: вся ширина листа, от верха до текстовой полосы. Высота
   *  зависит от того, сколько строк занял текст, и обновляется в draw(). */
  const PHOTO = { x: 0, y: 0, w: W, h: 1500 };

  /** Масштаб, при котором фото закрывает рамку целиком, умноженный на zoom. */
  function scaleFor(img: HTMLImageElement): number {
    return Math.max(PHOTO.w / img.naturalWidth, PHOTO.h / img.naturalHeight) * zoom;
  }

  /** Сдвиг не даёт открыть край фото внутри рамки. */
  function clampPan(img: HTMLImageElement, x: number, y: number): [number, number] {
    const s = scaleFor(img);
    const mx = Math.max(0, (img.naturalWidth * s - PHOTO.w) / 2);
    const my = Math.max(0, (img.naturalHeight * s - PHOTO.h) / 2);
    return [Math.min(mx, Math.max(-mx, x)), Math.min(my, Math.max(-my, y))];
  }

  let drag: { id: number; x: number; y: number; px: number; py: number; k: number } | null = null;

  function toCanvas(e: PointerEvent): { x: number; y: number; k: number } {
    const r = canvas!.getBoundingClientRect();
    const k = W / r.width;
    return { x: (e.clientX - r.left) * k, y: (e.clientY - r.top) * k, k };
  }

  function onDown(e: PointerEvent) {
    if (!image || !canvas) return;
    const p = toCanvas(e);
    if (p.x < PHOTO.x || p.x > PHOTO.x + PHOTO.w || p.y < PHOTO.y || p.y > PHOTO.y + PHOTO.h) return;
    canvas.setPointerCapture(e.pointerId);
    drag = { id: e.pointerId, x: e.clientX, y: e.clientY, px: panX, py: panY, k: p.k };
  }

  function onMove(e: PointerEvent) {
    if (!drag || e.pointerId !== drag.id || !image) return;
    [panX, panY] = clampPan(image, drag.px + (e.clientX - drag.x) * drag.k, drag.py + (e.clientY - drag.y) * drag.k);
  }

  function onUp(e: PointerEvent) {
    if (drag && e.pointerId === drag.id) drag = null;
  }

  function onWheel(e: WheelEvent) {
    if (!image) return;
    e.preventDefault();
    zoom = Math.min(3, Math.max(1, +(zoom - e.deltaY * 0.0015).toFixed(3)));
  }

  // Изменился масштаб — сдвиг мог вывести край фото в рамку.
  $effect(() => {
    void zoom;
    const img = image;
    if (img) untrack(() => { [panX, panY] = clampPan(img, panX, panY); });
  });

  // ── Рисунок ───────────────────────────────────────────────────────────

  function wrap(ctx: CanvasRenderingContext2D, text: string, width: number): string[] {
    const lines: string[] = [];
    for (const para of text.split('\n')) {
      let line = '';
      for (const word of para.split(/\s+/).filter(Boolean)) {
        const next = line ? `${line} ${word}` : word;
        if (line && ctx.measureText(next).width > width) { lines.push(line); line = word; }
        else line = next;
      }
      lines.push(line);
    }
    return lines;
  }

  /** Те же строки, но ровные: самая узкая ширина, при которой их столько же.
   *  Иначе выходит «длинная, длинная, хвост из двух слов» — висячая строка,
   *  которую в наборе считают браком. */
  function wrapBalanced(ctx: CanvasRenderingContext2D, text: string, width: number): string[] {
    const lines = wrap(ctx, text, width);
    if (lines.length < 2) return lines;
    let lo = width * 0.4;
    let hi = width;
    while (hi - lo > 2) {
      const mid = (lo + hi) / 2;
      if (wrap(ctx, text, mid).length > lines.length) lo = mid;
      else hi = mid;
    }
    return wrap(ctx, text, hi);
  }

  type Ctx = CanvasRenderingContext2D & { letterSpacing: string };

  /** Кегль, при котором строка влезает в ширину; не больше заданного. */
  function fitSize(ctx: Ctx, text: string, font: (px: number) => string, size: number, width: number): number {
    ctx.font = font(size);
    const w = ctx.measureText(text).width;
    return w > width ? Math.floor(size * width / w) : size;
  }

  function draw(target: HTMLCanvasElement | null = canvas) {
    const ctx = target?.getContext('2d') as Ctx | null | undefined;
    if (!ctx) return;
    ctx.textBaseline = 'alphabetic';
    ctx.textAlign = 'left';
    ctx.letterSpacing = '0px';
    const colWidth = COL_RIGHT - LEFT;

    // ── Сначала текст: от его высоты зависит, сколько места останется фото.
    // Снизу вверх: нижняя строка (подпись · адрес), тонкая линия, текст,
    // обращение. Текст ужимается до трёх строк; не влез и мелко — растёт
    // вверх за счёт фото, и панель говорит об этом лампой.
    const italic = (px: number) => `italic 400 ${px}px ${SERIF}`;
    const roman = (px: number) => `400 ${px}px ${SERIF}`;
    const caps = (px: number) => `500 ${px}px ${SERIF}`;

    let size = BODY_SIZES[0];
    let lines: string[] = [];
    for (size of BODY_SIZES) {
      ctx.font = roman(size);
      lines = wrapBalanced(ctx, body.trim(), colWidth);
      if (lines.length <= BODY_MAX_LINES) break;
    }
    overflow = lines.length > BODY_MAX_LINES;
    const lead = Math.round(size * 1.27);

    // Блок текста равняется по QR: верх заглавной «D» (≈0,66 кегля над
    // базовой линией) — по верху QR, нижняя строка — по его низу. Короткий
    // текст ниже QR — недостающее добирается просветами: треть между
    // обращением и текстом, остальное перед линией. Длинный — выше QR, и
    // тогда QR стоит по нижней строке.
    const greetGap = Math.round(lead * 1.18);
    const natural = 72 + (lines.length - 1) * lead + greetGap + 32;
    const extra = Math.max(0, QR_SIZE - natural);
    const footBase = BASE;
    const ruleY = footBase - 44;
    const lastBodyBase = footBase - 72 - Math.round(extra * 2 / 3);
    const firstBodyBase = lastBodyBase - (lines.length - 1) * lead;
    const greetBase = firstBodyBase - greetGap - Math.round(extra / 3);
    const textTop = greetBase - 32;
    const qrSize = QR_SIZE;
    const qrTop = footBase - qrSize;
    // Просвет над текстом — как поле под ним, чтобы полоса не казалась
    // прижатой к фото.
    PHOTO.h = Math.min(textTop, qrTop) - 58;

    // ── Бумага и фото до краёв листа.
    ctx.fillStyle = PAPER;
    ctx.fillRect(0, 0, W, H);
    ctx.save();
    ctx.beginPath();
    ctx.rect(PHOTO.x, PHOTO.y, PHOTO.w, PHOTO.h);
    ctx.clip();
    if (image) {
      const s = scaleFor(image);
      const w = image.naturalWidth * s;
      const h = image.naturalHeight * s;
      const [px, py] = clampPan(image, panX, panY);
      ctx.drawImage(image, PHOTO.x + (PHOTO.w - w) / 2 + px, PHOTO.y + (PHOTO.h - h) / 2 + py, w, h);
    } else {
      ctx.fillStyle = '#e9dccb';
      ctx.fillRect(PHOTO.x, PHOTO.y, PHOTO.w, PHOTO.h);
      ctx.fillStyle = DEEP;
      ctx.font = roman(40);
      ctx.textAlign = 'center';
      ctx.fillText($t('adminPostcardNoPhoto'), PHOTO.x + PHOTO.w / 2, PHOTO.y + PHOTO.h / 2);
      ctx.textAlign = 'left';
    }
    ctx.restore();

    // ── Обращение.
    const greeting = `Dear ${buyer.trim() || 'friend'},`;
    ctx.fillStyle = DEEP;
    ctx.font = italic(fitSize(ctx, greeting, italic, 48, colWidth));
    ctx.fillText(greeting, LEFT, greetBase);

    // ── Текст.
    ctx.fillStyle = INK;
    ctx.font = roman(size);
    lines.forEach((line, i) => ctx.fillText(line, LEFT, firstBodyBase + i * lead));

    // ── Тонкая линия и нижняя строка: подпись слева, адрес справа.
    ctx.strokeStyle = RULE;
    ctx.lineWidth = 2;
    ctx.beginPath();
    ctx.moveTo(LEFT, ruleY);
    ctx.lineTo(COL_RIGHT, ruleY);
    ctx.stroke();

    ctx.fillStyle = DEEP;
    ctx.font = caps(25);
    ctx.letterSpacing = '5px';
    const site = 'RITUNIA.COM';
    // letterSpacing добавляет просвет и после последней буквы — он не нужен.
    const siteWidth = ctx.measureText(site).width - 5;
    ctx.fillText(site, COL_RIGHT - siteWidth, footBase);
    ctx.letterSpacing = '0px';

    const sign = signature.trim();
    if (sign) {
      const text = `— ${sign}`;
      ctx.font = italic(fitSize(ctx, text, italic, 42, colWidth - siteWidth - 40));
      ctx.fillText(text, LEFT, footBase);
    }

    // ── QR: низ — по нижней строке, правый край — по полю.
    // Без сглаживания: квадратики QR остаются с резкими краями.
    if (qrImage) {
      ctx.imageSmoothingEnabled = false;
      ctx.drawImage(qrImage, RIGHT - qrSize, qrTop, qrSize, qrSize);
      ctx.imageSmoothingEnabled = true;
    }
  }

  $effect(() => {
    // Всё, от чего зависит рисунок, читается здесь явно.
    void [canvas, image, qrImage, fontsReady, buyer, body, signature, zoom, panX, panY, $t];
    draw();
  });

  // ── Файл ──────────────────────────────────────────────────────────────

  function fileName(): string {
    const part = (s: string) => s.trim().toLowerCase().replace(/[^\p{L}\p{N}]+/gu, '-').replace(/^-|-$/g, '');
    const title = work ? part(work.name).slice(0, 40).replace(/-$/, '') : '';
    return ['postcard', part(buyer), title].filter(Boolean).join('-') + '.jpg';
  }

  // Холст пишет в JPEG 72 точки на дюйм. Пикселей хватает и так, но часть
  // программ фотосалонов по этой записи пугает «низким качеством». Запись
  // лежит в заголовке JFIF (байты 13–17) — правим её на месте; если
  // заголовок не JFIF (браузер записал иначе), файл уходит как есть.
  async function withDpi(blob: Blob, dpi: number): Promise<Blob> {
    const bytes = new Uint8Array(await blob.arrayBuffer());
    const jfif = bytes[2] === 0xff && bytes[3] === 0xe0
      && String.fromCharCode(...bytes.slice(6, 10)) === 'JFIF' && bytes[10] === 0;
    if (!jfif) return blob;
    bytes[13] = 1; // точки на дюйм
    bytes[14] = dpi >> 8; bytes[15] = dpi & 0xff;
    bytes[16] = dpi >> 8; bytes[17] = dpi & 0xff;
    return new Blob([bytes], { type: 'image/jpeg' });
  }

  // Файл рисуется на НОВОМ холсте тем же draw(): холст, на котором хоть раз
  // побывало фото с чужого адреса, браузер не отдаёт в файл уже никогда — даже
  // когда потом поставили своё фото с диска.
  function download() {
    downloadError = '';
    const sheet = document.createElement('canvas');
    sheet.width = W;
    sheet.height = H;
    draw(sheet);
    try {
      sheet.toBlob(async (made) => {
        if (!made) { downloadError = $t('adminPostcardDownloadFailed'); return; }
        const blob = await withDpi(made, 300);
        const a = document.createElement('a');
        a.href = URL.createObjectURL(blob);
        a.download = fileName();
        a.click();
        setTimeout(() => URL.revokeObjectURL(a.href), 2000);
      }, 'image/jpeg', 0.95);
    } catch {
      downloadError = $t('adminPostcardTainted');
    }
  }
</script>

<div class="h-full flex gap-6 overflow-hidden">
  <!-- Настройки -->
  <div class="w-80 shrink-0 overflow-y-auto pr-2 flex flex-col gap-5 text-sm">
    <div>
      <h2 class="text-lg font-gothic text-[#6f3b24]">{$t('adminPostcardHeading')}</h2>
      <p class="text-xs text-[#5f4636] mt-1 leading-relaxed">{$t('adminPostcardLead')}</p>
    </div>

    <div>
      <span class="lbl">{$t('adminPostcardWork')}</span>
      <WorkPicker {figurines} bind:value={workId} />
      {#if workHidden}
        <p class="note">{$t('adminPostcardWorkHidden')}</p>
      {/if}
      <p class="text-[11px] text-[#5f4636] mt-1 break-all">QR → {qrTarget.replace(/^https?:\/\//, '')}</p>
    </div>

    <div>
      <span class="lbl">{$t('adminPostcardPhoto')}</span>
      <div class="flex flex-wrap gap-2">
        {#each workPhotos as p (p.id)}
          <button
            type="button"
            class="thumb"
            class:on={photoUrl === p.full}
            onclick={() => { ownFileName = ''; choosePhoto(p.full, p.id); }}
          ><img src={p.thumb} alt="" /></button>
        {/each}
        <label class="thumb upload" class:on={!!ownFileName} title={$t('adminPostcardUpload')}>
          <input type="file" accept="image/*" class="sr-only" onchange={onOwnFile} />
          <span>＋</span>
        </label>
      </div>
      {#if ownFileName}<p class="text-[11px] text-[#5f4636] mt-1 truncate">{ownFileName}</p>{/if}
      {#if imageError}<p class="note">{imageError}</p>{/if}
      {#if image}
        <label class="flex items-center gap-2 mt-3">
          <span class="text-[11px] text-[#5f4636] w-16">{$t('adminPostcardZoom')}</span>
          <input type="range" min="1" max="3" step="0.01" bind:value={zoom} class="flex-1 accent-[#c65f3c]" />
        </label>
        <p class="text-[11px] text-[#5f4636] mt-1">{$t('adminPostcardDragHint')}</p>
      {/if}
    </div>

    <label class="block">
      <span class="lbl">{$t('adminPostcardBuyer')}</span>
      <input class="field" bind:value={buyer} placeholder="Anna" autocomplete="off" />
    </label>

    <div>
      <span class="lbl">{$t('adminPostcardText')}</span>
      <div class="flex gap-1 mb-2">
        {#each VARIANTS as v, i}
          <button type="button" class="chip" class:on={body === v} onclick={() => pickVariant(i)}>{i + 1}</button>
        {/each}
      </div>
      <textarea class="field" rows="5" bind:value={body} onchange={rememberText}></textarea>
      <p class="text-[11px] text-[#5f4636] mt-1">{$t('adminPostcardTextHint')}</p>
      {#if overflow}<p class="note">{$t('adminPostcardOverflow')}</p>{/if}
    </div>

    <label class="block">
      <span class="lbl">{$t('adminPostcardSignature')}</span>
      <input class="field" bind:value={signature} onchange={rememberSignature} />
    </label>

    <div>
      <button type="button" class="btn" onclick={download} disabled={imageTainted}>{$t('adminPostcardDownload')}</button>
      {#if imageTainted}<p class="note">{$t('adminPostcardTainted')}</p>{/if}
      {#if downloadError}<p class="note">{downloadError}</p>{/if}
      <p class="text-[11px] text-[#5f4636] mt-2 leading-relaxed">{$t('adminPostcardPrintHint')}</p>
    </div>
  </div>

  <!-- Открытка -->
  <div class="flex-1 min-w-0 flex items-center justify-center bg-[#34251c]/5 border border-[#34251c]/10 p-6 overflow-hidden">
    <div class="sheet">
      <canvas
        bind:this={canvas}
        width={W}
        height={H}
        class:grab={!!image}
        onpointerdown={onDown}
        onpointermove={onMove}
        onpointerup={onUp}
        onpointercancel={onUp}
        onwheel={onWheel}
      ></canvas>
      <!-- Граница, которую фотосалон может срезать. На печать не идёт. -->
      <div class="safe" style="inset: {(SAFE / H) * 100}% {(SAFE / W) * 100}%;"></div>
    </div>
  </div>
</div>

<style>
  .lbl {
    display: block;
    font-size: 10px;
    text-transform: uppercase;
    letter-spacing: 0.06em;
    color: #5f4636;
    font-weight: 700;
    margin-bottom: 0.4rem;
  }
  .field {
    width: 100%;
    background: #fff9f0;
    border: 1px solid rgba(198, 95, 60, 0.2);
    padding: 0.55rem 0.7rem;
    color: #34251c;
    font-size: 0.875rem;
    font-family: 'EB Garamond', Georgia, serif;
    outline: none;
    resize: vertical;
  }
  .field:focus { border-color: rgba(198, 95, 60, 0.55); }
  .note { margin-top: 0.35rem; font-size: 11px; color: #9a3412; }
  .thumb {
    width: 56px;
    height: 56px;
    border: 1px solid rgba(52, 37, 28, 0.2);
    overflow: hidden;
    cursor: pointer;
    background: #fff9f0;
    display: flex;
    align-items: center;
    justify-content: center;
    color: #6f3b24;
    font-size: 20px;
  }
  .thumb img { width: 100%; height: 100%; object-fit: cover; }
  .thumb.on { outline: 2px solid #c65f3c; outline-offset: 1px; }
  .upload { border-style: dashed; }
  .chip {
    min-width: 2rem;
    padding: 0.2rem 0.6rem;
    border: 1px solid rgba(198, 95, 60, 0.3);
    font-size: 12px;
    color: #34251c;
  }
  .chip.on { background: rgba(198, 95, 60, 0.12); border-color: #c65f3c; }
  .btn {
    width: 100%;
    padding: 0.6rem 1rem;
    border: 1px solid rgba(198, 95, 60, 0.45);
    background: rgba(198, 95, 60, 0.08);
    color: #34251c;
    font-size: 11px;
    text-transform: uppercase;
    letter-spacing: 0.08em;
  }
  .btn:hover { background: rgba(198, 95, 60, 0.16); }
  .btn:disabled { opacity: 0.4; cursor: not-allowed; }
  .sheet {
    position: relative;
    max-width: 100%;
    box-shadow: 0 10px 30px rgba(52, 37, 28, 0.18);
  }
  /* Холст сам держит пропорцию 2:3; высота — по экрану, а не по родителю. */
  canvas {
    display: block;
    width: auto;
    height: auto;
    max-width: 100%;
    max-height: calc(100vh - 7.5rem);
    touch-action: none;
  }
  canvas.grab { cursor: grab; }
  canvas.grab:active { cursor: grabbing; }
  .safe {
    position: absolute;
    border: 1px dashed rgba(198, 95, 60, 0.55);
    pointer-events: none;
  }
</style>
