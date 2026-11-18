// src/lib/api.ts
import { formOutcome, reportApiFailure } from '$lib/analytics';
import type {
    AdminDefenceWork,
    BalanceNumbers,
    BalancePreset,
    BalanceSaveResult,
    BalanceView,
    BatchSummary,
    CoopRoomSummary,
    DefenceCommand,
    DefenceHome,
    DefenceChange,
    DefenceProbe,
    DefenceRun,
    DefenceSettings,
    DefenceWaveLog,
    Group,
    PageStats,
    ProtocolOneByOne,
    ProtocolRecords,
    ProtocolRecordsQuery,
    ProtocolReport,
    ProtocolRun,
} from './defence/types';
import type {
    FigurineListItem,
    MissingTranslations,
    SectionMissing,
    TranslationSectionCount,
    TranslationImportItem,
    TranslationImportReport,
    Figurine,
    AuthorText,
    WorkshopItem,
    ShowingRoom,
    AppSettings,
    ServerRelease,
    AuthorProfile,
    HomeContent,
    OrderRequest,
    OrderMode,
    OrderStatus,
    ReserveStatus,
    MediaInventory,
    MediaCleanupReport,
    MediaReplaceResult,
    FigurineSchedule,
    CreateBookingRequest,
    BookingsPage,
    ShowingDto,
    SaveShowingRequest,
    LoginChallengeResponse,
    LoginVerifyResponse,
    RegisterResponse,
    OwnSessionDto,
    UserDto,
    UserBookingDto,
    UserOrderDto,
    CollectorCertificateDto,
    PublicCertificateDto,
    AdminUsersPage,
    AdminUserDetail,
    ResetTokenResponse,
    CommentDto,
    AdminCommentsPage,
    SubmitCommentRequest,
    ModerateCommentRequest,
    AdminCommentDto,
    ImpressionDto,
    AdminImpressionDto,
    AdminImpressionsPage,
    SubmitImpressionRequest,
    ModerateImpressionRequest,
    AdminLogsPage,
    AdminLogsQuery,
    SmtpSettings,
    ContactSettings,
    ProgrammeSettings,
    BookingRules,
    RescheduleBookingRequest,
    CreateWaitlistRequest,
    WaitlistEntryDto,
    CreateSubscriptionRequest,
    SubscriberDto,
    CreateContactMessageRequest,
    ContactMessageDto,
    MessageThreadDto,
    ThreadMessageDto,
    ThreadDetailDto,
    ThemeConfig,
    BattleCard,
    BattleFrames,
    BattleMotions,
    BattleFramePresets,
    BattleMe,
    BattleDustRates,
    BattleEnter,
    BattleErrand,
    AdminBattleErrand,
    SaveBattleErrandRequest,
    BattleWelcomeGift,
    BattleClock,
    BattleAttentionResponse,
    BuyBattleCardRequest,
    BuyBattleCardResponse,
    RaiseBattleCardRequest,
    RaiseBattleCardResponse,
    BattleAsset,
    BattleAssetPick,
    BattleAssetRole,
    BattleAssetSheet,
    BattleRace,
    BattleSheetCut,
    BattleSheetPartFull,
    BattleSliceSettings,
    BattleSplitRect,
    SaveBattleRaceRequest,
    BattleKeyword,
    SaveBattleKeywordRequest,
    BattleWeigh,
    BattleChallenge,
    BattleMatches,
    MatchReplay,
    BattleDeck,
    BattleLineup,
    GrantBattleCoinRequest,
    GrantBattleCoinResponse,
    GiveBattleCardsRequest,
    RevokeBattleCardsRequest,
    GiveBattleCardsResponse,
    SaveBattleDeckRequest,
    SaveBattleChallengeRequest,
    BattleMatch,
    BattleRoute,
    BattleDaily,
    BattleRun,
    RunWaveLog,
    AdminRoute,
    RouteProbeState,
    RunSettings,
    Foresight,
    BattleAction,
    BenchRequest,
    Bench,
    SaveBattleCardRequest,
    StudioState,
    StudioFrame,
    BattleFrame,
    StudioAsset,
    StudioSettings,
    SaveStudioFrameRequest,
    StudioSheet,
    StudioSeason,
    StudioSeasonPage,
    StudioEntry,
    StudioReport,
    StudioWaiting,
    Motion,
    StudioCard,
    StudioMotion,
    StudioMotionWaiting,
    StudioCardWaiting,
    StudioRace,
    StudioRaceWaiting,
    SaveStudioRaceRequest,
    ApproveStudioCardRequest,
    Auction,
    CopyListing,
    Trade,
    MyCopy,
    StudioLicence,
    StudioListing,
    StudioGallery,
    StudioShown,
    StudioAuthor,
    BattleAsset as BattleAssetRow,
    CopyOverrides,
    HomeLayoutConfig,
    HomeLayoutPreset,
    ReelTheme,
    ReelThemePreset,
    HeaderDecor,
    HeaderPortrait,
    HeaderPortraitShown,
    NavSealImage,
    NavSeals,
    DisplayConfigPreset,
    CommissionRequest,
    CommissionDto,
    CommissionCreatedResponse,
    CommissionsPage,
    EditCommissionRequest,
    AttachmentInput,
    DepthGenSummary,
    SemanticHit,
    SiteHit,
    EmbedIndexSummary,
    BulkOpResult,
    AdminFigurineAnalyticsListPage,
    AdminFigurineAnalyticsDetail,
    AdminAnalyticsOverview,
    CommissionFunnel,
    AnalyticsAnnotation,
    CreateAnnotationRequest,
    LifeOfHouseTrend,
    BackfillAnalyticsRequest,
    BackfillAnalyticsResponse,
    CutoutStatus,
    AdminAnalyticsQuery,
    AnalyticsEventPayload,
    GazetteKind,
    GazetteStatus,
    GazetteLeaf,
    GazetteLeavesPage,
    SectionCounts,
    SiteLocale,
    GazetteHome,
    GazetteRoom,
    GazetteCutting,
    GazetteCuttingsPage,
    GazetteFeed,
    SaveGazetteLeafRequest,
    SaveGazetteFeedRequest,
    GazetteRefreshReport,
    WatchGazetteLeafRequest,
    GazetteWatchCreatedResponse,
    GazetteWatchInfo,
    GazetteWatchDto,
    BattleProbeState,
    ChallengeSetup,
} from './types/api';
import { isGazetteReservedSlug } from './gazette';
import { get as readStore } from 'svelte/store';
import { lang as langStore } from './i18n';

/** Язык страницы в момент отправки: на нём сервер отвечает посетителю
 *  (письма, ветка переписки). Явно названный в запросе язык не трогается. */
function withLang<T extends { lang?: string | null }>(req: T): T {
    return { ...req, lang: req.lang || readStore(langStore) };
}

export type { AppSettings };
export type ImportedMedia = {
    url: string;
    originalUrl?: string | null;
    thumbUrl?: string | null;
};

// --- Web helpers ---
// Cached read of the configured server origin. resolveMediaUrl() reads it once per media
// URL, and AppImage resolves ~8 URLs per image (srcset × jpeg/webp), so an archive grid hit
// localStorage hundreds of times per render for a value that changes only when the user
// saves server settings. Cache it; invalidate on that save (invalidateServerUrlCache) and
// on a cross-tab `storage` event. `null` = not read yet; '' = read, but unset.
let serverUrlCache: string | null = null;
let serverUrlCached = false;
let serverUrlListenerBound = false;
function cachedServerUrl(): string {
    if (typeof localStorage === 'undefined') return '';
    if (!serverUrlCached) {
        serverUrlCache = localStorage.getItem('gotiga_server_url');
        serverUrlCached = true;
        if (typeof window !== 'undefined' && !serverUrlListenerBound) {
            serverUrlListenerBound = true;
            window.addEventListener('storage', (e) => {
                if (e.key === 'gotiga_server_url' || e.key === null) serverUrlCached = false;
            });
        }
    }
    return serverUrlCache ?? '';
}

/** Drop the cached server URL so the next read re-reads localStorage. Call after
 *  writing `gotiga_server_url` in this tab (cross-tab writes invalidate via `storage`). */
export function invalidateServerUrlCache(): void {
    serverUrlCached = false;
}

function getWebSettings(): AppSettings {
    if (typeof localStorage === 'undefined') return { serverUrl: '', apiKey: '' };
    // Admin token may live in sessionStorage when "remember me" is off — it must not
    // outlive the tab. Fall back to it so API calls stay authorized either way.
    const sessionKey = typeof sessionStorage !== 'undefined'
        ? sessionStorage.getItem('gotiga_api_key')
        : null;
    return {
        serverUrl: cachedServerUrl(),
        apiKey: localStorage.getItem('gotiga_api_key') ?? sessionKey ?? '',
    };
}

function getWebHomeContent(): HomeContent {
    if (typeof localStorage === 'undefined') {
        return {
            title: null,
            kicker: null,
            lead: null,
            heroFigurineId: null,
            heroCaptionTitle: null,
            heroCaptionMeta: null,
            heroCaptionCta: null,
            heroMode: null,
            vitrineFigurineId: null,
        };
    }
    return {
        title: localStorage.getItem('gotiga_home_title'),
        kicker: localStorage.getItem('gotiga_home_kicker'),
        lead: localStorage.getItem('gotiga_home_lead'),
        heroFigurineId: localStorage.getItem('gotiga_home_hero_figurine_id'),
        heroCaptionTitle: localStorage.getItem('gotiga_home_hero_caption_title'),
        heroCaptionMeta: localStorage.getItem('gotiga_home_hero_caption_meta'),
        heroCaptionCta: localStorage.getItem('gotiga_home_hero_caption_cta'),
        heroMode: (localStorage.getItem('gotiga_home_hero_mode') as HomeContent['heroMode']) || null,
        vitrineFigurineId: localStorage.getItem('gotiga_home_vitrine_figurine_id'),
    };
}

function webApiBase(): string {
    const { serverUrl } = getWebSettings();
    if (serverUrl) return `${serverUrl}/api/v1`;
    // In the browser always use a same-origin relative path so requests go through the
    // nginx /api proxy. Only during prerender/SSR (Node — no window, no localStorage)
    // do we need an absolute origin, injected at build time via VITE_API_BASE.
    if (typeof window === 'undefined') {
        const buildBase = import.meta.env.VITE_API_BASE;
        if (buildBase) return `${buildBase.replace(/\/$/, '')}/api/v1`;
        // Falling through to the relative path here cannot work: Node's fetch has no
        // origin to resolve it against, so it dies with `Failed to parse URL from
        // /api/v1/…` — thrown from inside undici, surfacing as an unhandled rejection
        // with no hint of the actual cause. Prerender is the ONLY thing that reaches
        // this line, so say what is missing instead.
        throw new Error(
            'VITE_API_BASE is not set. The web build prerenders routes in Node, which ' +
            'needs an absolute API origin to read the catalogue from (a relative ' +
            '/api/v1 path has nothing to resolve against). Set VITE_API_BASE to the ' +
            'API origin, e.g. VITE_API_BASE=https://ritunia.com npm run build:web — or ' +
            'build the SPA target (npm run build) if you did not want prerendering.'
        );
    }
    return '/api/v1';
}

function isLoopbackHost(hostname: string): boolean {
    return hostname === 'localhost' || hostname === '127.0.0.1' || hostname === '0.0.0.0' || hostname === '[::1]';
}

function isAppMediaPath(pathname: string): boolean {
    return pathname.startsWith('/static/') || pathname.startsWith('/api/v1/assets/');
}

/**
 * Resolve a media path (avatar, image, …) to a loadable URL.
 * Relative `/static/` paths are prefixed with the configured server origin in web mode.
 * Shared helper — previously duplicated across SiteHeader/OrderModal/etc.
 *
 * Absolute media URLs (`/static/…`, `/api/v1/assets/…`) are rewritten onto the
 * origin the page can actually load: `gotiga_server_url` when it points at a
 * remote API; a same-origin relative path when both the page and the URL (or
 * the configured server) are loopback. Vite already proxies `/static` to the
 * Rust API, so `http://localhost:3000/static/foo.jpg` on a :1420 UI becomes
 * `/static/foo.jpg`. Production hosts (ritunia.com) are left untouched — the
 * dump may still point there, and the visible photograph does not need CORS
 * to display a foreign image.
 */
export function resolveMediaUrl(url: string | null | undefined): string | null {
    if (!url) return null;
    const value = url.trim();
    if (!value) return null;

    const serverUrl = cachedServerUrl().replace(/\/$/, '');

    if (
        value.startsWith('http://') ||
        value.startsWith('https://')
    ) {
        try {
            const parsed = new URL(value);
            if (isAppMediaPath(parsed.pathname)) {
                const suffix = `${parsed.pathname}${parsed.search}${parsed.hash}`;
                if (serverUrl) {
                    try {
                        const dest = new URL(serverUrl);
                        if (
                            typeof window !== 'undefined'
                            && isLoopbackHost(window.location.hostname)
                            && isLoopbackHost(dest.hostname)
                        ) {
                            return suffix;
                        }
                    } catch {
                        /* prefix as written */
                    }
                    return `${serverUrl}${suffix}`;
                }
                if (
                    typeof window !== 'undefined'
                    && parsed.origin !== window.location.origin
                    && isLoopbackHost(parsed.hostname)
                ) {
                    return suffix;
                }
            }
        } catch {
            return value;
        }
        return value;
    }
    if (value.startsWith('data:') || value.startsWith('blob:') || value.startsWith('file:')) {
        return value;
    }

    if (value.startsWith('//') && typeof location !== 'undefined') {
        return `${location.protocol}${value}`;
    }

    if (value.startsWith('/static/')) {
        return serverUrl ? `${serverUrl}${value}` : value;
    }

    if (value.startsWith('static/')) {
        return serverUrl ? `${serverUrl}/${value}` : `/${value}`;
    }

    if (value.startsWith('/api/v1/assets/')) {
        return serverUrl ? `${serverUrl}${value}` : value;
    }

    // Legacy/local stored media paths, e.g. "images/original/x.jpg" or
    // "backgrounds/x.jpg". In web mode those are served from the API server's
    // static mount, not from the Svelte route.
    if (/^(images|backgrounds|avatars|profile-uploads|uploads)\//.test(value)) {
        return serverUrl ? `${serverUrl}/static/${value}` : `/static/${value}`;
    }

    return value;
}

/**
 * Every uploaded image is written out at three widths — thumb (420px), medium (900px) and
 * preview (1800px) — each as a JPEG and a lossy WebP, all under the SAME uuid
 * (`save_image_variants` in handlers.rs). Only the preview and thumb JPEG paths are ever
 * persisted on the image record, so the rest are derived here by rewriting the directory
 * segment and the extension. That is deliberate: it means adding a rendition costs a
 * directory, not a database migration.
 *
 * The medium rendition is the one that matters on a phone. With only 420 and 1800 to pick
 * from, a device at DPR 2-3 needs ~500-1200 physical pixels, so srcset rightly rejected the
 * 420 thumb as too small and pulled the full 1800 preview — ~390 KB to paint a 390 px-wide
 * screen. 900px lands in that gap.
 */
const VARIANT_DIRS = ['thumb', 'medium', 'preview'] as const;
type Variant = (typeof VARIANT_DIRS)[number];

/** Rewrite an images/{thumb,medium,preview}/{id}.jpg URL to another rendition. */
function resolveVariantUrl(url: string | null | undefined, variant: Variant): string | null {
    const resolved = resolveMediaUrl(url);
    if (!resolved) return null;
    // Only figurine renditions live under images/<variant>/. Anything else (bundled art,
    // avatars, remote URLs) has no siblings here. The main background has its own
    // 900px pair — see resolveBackgroundSrcset.
    const re = new RegExp(`/images/(${VARIANT_DIRS.join('|')})/`);
    if (!re.test(resolved)) return null;
    return resolved.replace(re, `/images/${variant}/`);
}

/**
 * The widest rendition (1800px) of an uploaded image, when the URL is one of the
 * three siblings; null for anything without them.
 *
 * A share card and Google Images both want the big photograph, and what is
 * stored on a gazette leaf is the 420px thumb — enough for a spine on the shelf,
 * and far under the 1200px the card networks ask for. Derived here rather than
 * spelled out at the call site so the rendition layout stays known in one place.
 */
export function resolveLargestImageUrl(url: string | null | undefined): string | null {
    return resolveVariantUrl(url, 'preview');
}

/**
 * WebP sibling of a JPEG rendition. These are now encoded LOSSY (q80) via libwebp and
 * come in ~25-30% under the JPEG.
 *
 * They were previously encoded losslessly (`WebPEncoder::new_lossless` — the only mode
 * `image` can do), which made them 6-7x LARGER than the JPEG they were meant to undercut:
 * 2480 KB vs 392 KB for a preview, measured on this server's own uploads. Serving those
 * was handing phones megabytes per photograph.
 */
export function resolveWebpUrl(url: string | null | undefined): string | null {
    const resolved = resolveMediaUrl(url);
    if (!resolved) return null;
    if (!/\.jpe?g(\?.*)?$/i.test(resolved)) return null;
    if (!WEBP_SIBLING_PATHS.test(resolved)) return null;
    return resolved.replace(/\.jpe?g(\?.*)?$/i, (_m, q) => `.webp${q ?? ''}`);
}

/**
 * Where a WebP sibling is actually GUARANTEED to exist on disk: the three figurine
 * renditions (save_image_variants) and the main background (process_background_image /
 * backfill_background_image). Nothing else.
 *
 * This guard is not belt-and-braces, it is load-bearing. A `<source type="image/webp">`
 * inside a `<picture>` is chosen on type alone — if the file behind it 404s, the browser
 * does NOT fall back to the `<img>`, it renders a broken image. So a rewrite that guesses
 * at a sibling which was never written (a legacy flat `images/{uuid}.jpg` predating the
 * variant pipeline, a raw file under uploads/, a bundled asset in static/) does not
 * degrade gracefully — it blanks the photo outright.
 */
const WEBP_SIBLING_PATHS = /\/(images\/(thumb|medium|preview)|backgrounds)\//;

/**
 * The full responsive candidate set for an image, or null when the URL is not a figurine
 * rendition (bundled art, avatars, remote) and therefore has no siblings to offer.
 * Widths must match the encoder's constants in handlers.rs.
 */
export function resolveSrcset(url: string | null | undefined): { jpeg: string; webp: string } | null {
    const thumb = resolveVariantUrl(url, 'thumb');
    const medium = resolveVariantUrl(url, 'medium');
    const preview = resolveVariantUrl(url, 'preview');
    if (!thumb || !medium || !preview) return null;

    const jpeg = `${thumb} 420w, ${medium} 900w, ${preview} 1800w`;
    const w = [thumb, medium, preview].map(resolveWebpUrl);
    const webp = w.every(Boolean) ? `${w[0]} 420w, ${w[1]} 900w, ${w[2]} 1800w` : '';
    return { jpeg, webp };
}

/**
 * The admin background is a stable URL (`/static/backgrounds/cabinet-bg.jpg`, or
 * `.jpeg` from older uploads) plus a WebP sibling. It used to be one size — the
 * 1359×822 file was the home LCP element, ~104 KB to paint a ~422×230 phone
 * frame. `process_background_image` now also writes `cabinet-bg-900.{jpg,webp}`
 * (never upscaled). Width descriptors match the encoder caps (900 / 1800).
 *
 * Returns null for the bundled fallback (`/images/cabinet-bg.jpeg`) and for any
 * URL that is not the main background — those have no 900 sibling on disk, and
 * a `<source>` pointing at a 404 blanks the photo (see resolveWebpUrl).
 */
export function resolveBackgroundSrcset(
    url: string | null | undefined,
): { jpeg: string; webp: string } | null {
    const resolved = resolveMediaUrl(url);
    if (!resolved) return null;
    const m = resolved.match(/^(.*\/backgrounds\/)cabinet-bg\.(jpe?g)(\?.*)?$/i);
    if (!m) return null;
    const [, dir, , query = ''] = m;
    const fullWebp = resolveWebpUrl(resolved);
    if (!fullWebp) return null;
    const mediumJpeg = `${dir}cabinet-bg-900.jpg${query}`;
    const mediumWebp = `${dir}cabinet-bg-900.webp${query}`;
    return {
        jpeg: `${mediumJpeg} 900w, ${resolved} 1800w`,
        webp: `${mediumWebp} 900w, ${fullWebp} 1800w`,
    };
}

export function webPublicUrl(url: unknown): string | null {
    if (typeof url !== 'string') return null;
    return resolveMediaUrl(url);
}

/** Both of these carry a `/static/…` path from the server; the desk needs a
 *  URL a browser can load, which differs between the packaged app and the web
 *  build. Same treatment as every other stored picture. */
function webBattleAssetSheet<T extends { sourceUrl: string }>(row: T): T {
    return { ...row, sourceUrl: webPublicUrl(row.sourceUrl) ?? row.sourceUrl };
}

function webBattleAsset<T extends { url: string }>(row: T): T {
    return { ...row, url: webPublicUrl(row.url) ?? row.url };
}

/** Запрос забега: тело JSON, ключ — имя или гостевой. */
function runCall<T>(sessionToken: string, path: string, body: unknown): Promise<T> {
    return webFetch(path, {
        method: 'POST',
        headers: { 'Content-Type': 'application/json', Authorization: `Bearer ${sessionToken}` },
        body: JSON.stringify(body),
    });
}

export class ApiError extends Error {
    status: number;

    constructor(status: number, body: string) {
        super(`API ${status}: ${body}`);
        this.name = 'ApiError';
        this.status = status;
    }
}

function isNotFoundError(err: unknown): boolean {
    return err instanceof ApiError && (err.status === 404 || err.status === 410);
}

// fetch selection is architecture-critical (see [[sveltekit-load-global-fetch]] reasoning):
//  • In the BROWSER, prefer the SvelteKit `load` fetch when one is passed — it silences the
//    framework's "window.fetch in load" dev warning and lets SvelteKit dedupe.
//  • During SSR/PRERENDER (no `window`), ALWAYS use the global fetch. The API is a SEPARATE
//    backend reached via the absolute VITE_API_BASE; SvelteKit's server fetch would try to
//    resolve the same-origin /api/v1/* path INTERNALLY → 404 → prerender build abort. The
//    global fetch hits the real backend and a 404 is swallowed by each loader's `.catch()`.
async function webFetch<T>(path: string, options?: RequestInit, loadFetch?: typeof fetch): Promise<T> {
    const doFetch = typeof window !== 'undefined' && loadFetch ? loadFetch : fetch;
    let res: Response;
    try {
        res = await doFetch(`${webApiBase()}${path}`, options);
    } catch (err) {
        // The network itself failed. A request cancelled on purpose is not a
        // failure, and leaving the page cancels the ones in flight.
        if ((err as { name?: string })?.name !== 'AbortError') {
            reportApiFailure(options?.method ?? 'GET', path, 'network');
        }
        throw err;
    }
    if (!res.ok) {
        // Only what the visitor can feel as the house's fault: a 4xx is the
        // visitor's own request being refused, and has its own screens.
        if (res.status >= 500) reportApiFailure(options?.method ?? 'GET', path, res.status);
        const text = await res.text().catch(() => '');
        throw new ApiError(res.status, text);
    }
    const ct = res.headers.get('content-type') ?? '';
    if (!ct.includes('json') || res.status === 204) return undefined as T;
    const text = await res.text();
    if (!text) return undefined as T;
    return JSON.parse(text);
}

function authHeaders(): Record<string, string> {
    const { apiKey } = getWebSettings();
    return apiKey ? { Authorization: `Bearer ${apiKey}` } : {};
}

// A handful of read endpoints (main background, author profile) get called
// independently by more than one component on the same page — e.g. SiteHeader
// and the page's own init() both want the author profile. Without this, a
// single page view fires the same GET twice, back-to-back. Short TTL: long
// enough to absorb near-simultaneous callers, short enough that an admin edit
// is never stale for more than a beat.
const readCache = new Map<string, { promise: Promise<unknown>; expires: number }>();

function dedupeRead<T>(key: string, ttlMs: number, fetcher: () => Promise<T>): Promise<T> {
    const cached = readCache.get(key);
    if (cached && cached.expires > Date.now()) return cached.promise as Promise<T>;

    const promise = fetcher();
    readCache.set(key, { promise, expires: Date.now() + ttlMs });
    promise.catch(() => readCache.delete(key));
    return promise;
}

function invalidateRead(key: string): void {
    readCache.delete(key);
}

/** Drop every deduped read whose key starts with `prefix` (e.g. all figurine pages). */
function invalidateReadPrefix(prefix: string): void {
    for (const key of readCache.keys()) {
        if (key.startsWith(prefix)) readCache.delete(key);
    }
}

/**
 * One page of the visible collection, plus the honest `total` behind it. Module-level
 * so the `api` object's own methods can reuse it without going through `this` (callers
 * do destructure `api`).
 */
// The public catalogue is the same for every visitor and changes only on an admin
// edit — which calls invalidateReadPrefix('figurines:') and drops this immediately.
// So the dedupe window can safely match the server's own Cache-Control (max-age=60)
// instead of 4s: every consumer reads the WHOLE catalogue as a lookup table (hero,
// vitrine, marks, prev/next, profile references, the archive), and each route did its
// own fetch, so a 4s window re-pulled the entire collection on essentially every
// navigation. 60s dedups those across a browsing session with no staleness beyond
// what the HTTP layer already permits.
const FIGURINES_PAGE_TTL_MS = 60_000;
async function fetchFigurinesPage(perPage?: number, loadFetch?: typeof fetch): Promise<{ items: FigurineListItem[]; total: number }> {
    return dedupeRead(`figurines:${perPage ?? 'all'}`, FIGURINES_PAGE_TTL_MS, async () => {
        const url = perPage != null
            ? `/figurines?visible=true&perPage=${perPage}`
            : '/figurines?visible=true';
        const res = await webFetch<{ items: FigurineListItem[]; total?: number } | FigurineListItem[]>(url, undefined, loadFetch);
        if (Array.isArray(res)) return { items: res, total: res.length };
        return { items: res.items, total: res.total ?? res.items.length };
    });
}

export function authenticatedApiUrl(path: string): string {
    return `${webApiBase()}${path}`;
}

export function currentAuthHeaders(): Record<string, string> {
    return authHeaders();
}

export const api = {
    // === AUTH ===
    async adminLogin(login: string, password: string): Promise<string> {
        const data = await webFetch<{ token: string }>('/admin/login', {
            method: 'POST',
            headers: { 'Content-Type': 'application/json' },
            body: JSON.stringify({ login, password }),
        });
        return data.token;
    },

    async adminListLogs(opts?: AdminLogsQuery): Promise<AdminLogsPage> {
        const p = new URLSearchParams();
        const setNumber = (key: string, value: number | null | undefined) => {
            if (value != null && Number.isFinite(value)) p.set(key, String(value));
        };
        setNumber('before_id', opts?.beforeId);
        setNumber('offset', opts?.offset);
        if (opts?.sortBy) p.set('sort_by', opts.sortBy);
        if (opts?.sortDir) p.set('sort_dir', opts.sortDir);
        if (opts?.from) p.set('from', opts.from);
        if (opts?.to) p.set('to', opts.to);
        if (opts?.level) p.set('level', opts.level);
        if (opts?.requestId) p.set('request_id', opts.requestId);
        if (opts?.route) p.set('route', opts.route);
        if (opts?.method) p.set('method', opts.method);
        setNumber('status', opts?.status);
        setNumber('status_class', opts?.statusClass);
        setNumber('min_latency_ms', opts?.minLatencyMs);
        setNumber('max_latency_ms', opts?.maxLatencyMs);
        if (opts?.target) p.set('target', opts.target);
        if (opts?.q) p.set('q', opts.q);
        setNumber('limit', opts?.limit);
        const qs = p.toString() ? `?${p}` : '';
        return webFetch(`/admin/logs${qs}`, { headers: authHeaders() });
    },

    /** Вырезание фигурок (CLAUDE.md § 21). Ручки есть только у локального
     *  сервера: на рабочем это 404, и админка блок не показывает. */
    async getCutoutStatus(): Promise<CutoutStatus> {
        return webFetch('/admin/cutout', { headers: authHeaders() });
    },

    async startCutout(): Promise<CutoutStatus> {
        return webFetch('/admin/cutout/start', { method: 'POST', headers: authHeaders() });
    },

    async backfillAnalytics(req?: BackfillAnalyticsRequest): Promise<BackfillAnalyticsResponse> {
        return webFetch('/admin/analytics/backfill', {
            method: 'POST',
            headers: { 'Content-Type': 'application/json', ...authHeaders() },
            body: JSON.stringify(req ?? {}),
        });
    },

    async getAnalyticsOverview(opts?: AdminAnalyticsQuery): Promise<AdminAnalyticsOverview> {
        const p = new URLSearchParams();
        if (opts?.from) p.set('from', opts.from);
        if (opts?.to) p.set('to', opts.to);
        const qs = p.toString() ? `?${p}` : '';
        return webFetch(`/admin/analytics/overview${qs}`, { headers: authHeaders() });
    },

    async getLifeOfHouseTrend(opts?: AdminAnalyticsQuery): Promise<LifeOfHouseTrend> {
        const p = new URLSearchParams();
        if (opts?.from) p.set('from', opts.from);
        if (opts?.to) p.set('to', opts.to);
        const qs = p.toString() ? `?${p}` : '';
        return webFetch(`/admin/analytics/life-of-the-house${qs}`, { headers: authHeaders() });
    },

    async listAnalyticsAnnotations(opts?: AdminAnalyticsQuery): Promise<AnalyticsAnnotation[]> {
        const p = new URLSearchParams();
        if (opts?.from) p.set('from', opts.from);
        if (opts?.to) p.set('to', opts.to);
        const qs = p.toString() ? `?${p}` : '';
        return webFetch(`/admin/analytics/annotations${qs}`, { headers: authHeaders() });
    },

    async createAnalyticsAnnotation(req: CreateAnnotationRequest): Promise<AnalyticsAnnotation> {
        return webFetch('/admin/analytics/annotations', {
            method: 'POST',
            headers: { 'Content-Type': 'application/json', ...authHeaders() },
            body: JSON.stringify(req),
        });
    },

    async deleteAnalyticsAnnotation(id: string): Promise<void> {
        await webFetch(`/admin/analytics/annotations/${id}`, {
            method: 'DELETE',
            headers: authHeaders(),
        });
    },

    async getCommissionFunnel(opts?: AdminAnalyticsQuery): Promise<CommissionFunnel> {
        const p = new URLSearchParams();
        if (opts?.from) p.set('from', opts.from);
        if (opts?.to) p.set('to', opts.to);
        const qs = p.toString() ? `?${p}` : '';
        return webFetch(`/admin/analytics/commission-funnel${qs}`, { headers: authHeaders() });
    },

    async getSitePageEngagement(opts?: AdminAnalyticsQuery): Promise<import('./types/api').SitePageEngagementResponse> {
        const p = new URLSearchParams();
        if (opts?.from) p.set('from', opts.from);
        if (opts?.to) p.set('to', opts.to);
        const qs = p.toString() ? `?${p}` : '';
        return webFetch(`/admin/analytics/pages${qs}`, { headers: authHeaders() });
    },

    async getBehaviourReport(opts?: AdminAnalyticsQuery): Promise<import('./types/api').BehaviourReport> {
        const p = new URLSearchParams();
        if (opts?.from) p.set('from', opts.from);
        if (opts?.to) p.set('to', opts.to);
        const qs = p.toString() ? `?${p}` : '';
        return webFetch(`/admin/analytics/behaviour${qs}`, { headers: authHeaders() });
    },

    /** Когда каждый фоновый проход шёл в последний раз и чем кончился. */
    async getJobs(): Promise<import('./types/api').JobStatus[]> {
        return webFetch('/admin/jobs', { headers: authHeaders() });
    },

    async getQuickExitDigests(): Promise<import('./types/api').DigestWeek[]> {
        return webFetch('/admin/analytics/digests', { headers: authHeaders() });
    },

    /** Make the last full week's digest again and send it to the owner again. */
    async rebuildQuickExitDigest(): Promise<import('./types/api').DigestWeek[]> {
        return webFetch('/admin/analytics/digests/rebuild', { method: 'POST', headers: authHeaders() });
    },

    async getHealthReport(opts?: AdminAnalyticsQuery): Promise<import('./types/api').HealthReport> {
        const p = new URLSearchParams();
        if (opts?.from) p.set('from', opts.from);
        if (opts?.to) p.set('to', opts.to);
        const qs = p.toString() ? `?${p}` : '';
        return webFetch(`/admin/analytics/health${qs}`, { headers: authHeaders() });
    },

    async getBattleReport(opts?: AdminAnalyticsQuery): Promise<import('./types/api').BattleReport> {
        const p = new URLSearchParams();
        if (opts?.from) p.set('from', opts.from);
        if (opts?.to) p.set('to', opts.to);
        const qs = p.toString() ? `?${p}` : '';
        return webFetch(`/admin/analytics/battles${qs}`, { headers: authHeaders() });
    },

    async getSceneExperiment(opts?: AdminAnalyticsQuery): Promise<import('./types/api').SceneExperimentResponse> {
        const p = new URLSearchParams();
        if (opts?.from) p.set('from', opts.from);
        if (opts?.to) p.set('to', opts.to);
        const qs = p.toString() ? `?${p}` : '';
        return webFetch(`/admin/analytics/scene-experiment${qs}`, { headers: authHeaders() });
    },

    async getVisitorSessions(opts?: { from?: string; to?: string; limit?: number; offset?: number; onlyActions?: boolean }): Promise<import('./types/api').AdminVisitorSessionsPage> {
        const p = new URLSearchParams();
        if (opts?.from) p.set('from', opts.from);
        if (opts?.to) p.set('to', opts.to);
        if (opts?.limit != null) p.set('limit', String(opts.limit));
        if (opts?.offset != null) p.set('offset', String(opts.offset));
        if (opts?.onlyActions) p.set('onlyActions', 'true');
        const qs = p.toString() ? `?${p}` : '';
        return webFetch(`/admin/analytics/visitors${qs}`, { headers: authHeaders() });
    },

    async getVisitorTimeline(visitorHash: string, opts?: AdminAnalyticsQuery): Promise<import('./types/api').AdminVisitorEvent[]> {
        const p = new URLSearchParams();
        if (opts?.from) p.set('from', opts.from);
        if (opts?.to) p.set('to', opts.to);
        const qs = p.toString() ? `?${p}` : '';
        return webFetch(`/admin/analytics/visitors/${encodeURIComponent(visitorHash)}${qs}`, { headers: authHeaders() });
    },

    async listFigurineAnalytics(opts?: AdminAnalyticsQuery): Promise<AdminFigurineAnalyticsListPage> {
        const p = new URLSearchParams();
        if (opts?.from) p.set('from', opts.from);
        if (opts?.to) p.set('to', opts.to);
        if (opts?.sort) p.set('sort', opts.sort);
        if (opts?.dir) p.set('dir', opts.dir);
        const qs = p.toString() ? `?${p}` : '';
        return webFetch(`/admin/analytics/figurines${qs}`, { headers: authHeaders() });
    },

    async getFigurineAnalytics(id: string, opts?: AdminAnalyticsQuery): Promise<AdminFigurineAnalyticsDetail> {
        const p = new URLSearchParams();
        if (opts?.from) p.set('from', opts.from);
        if (opts?.to) p.set('to', opts.to);
        if (opts?.sort) p.set('sort', opts.sort);
        if (opts?.dir) p.set('dir', opts.dir);
        const qs = p.toString() ? `?${p}` : '';
        return webFetch(`/admin/analytics/figurines/${id}${qs}`, { headers: authHeaders() });
    },

    async getFigurineGeoDaily(id: string, opts?: AdminAnalyticsQuery): Promise<import('./types/api').FigurineGeoDailyPoint[]> {
        const p = new URLSearchParams();
        if (opts?.from) p.set('from', opts.from);
        if (opts?.to) p.set('to', opts.to);
        const qs = p.toString() ? `?${p}` : '';
        return webFetch(`/admin/analytics/figurines/${id}/geo-daily${qs}`, { headers: authHeaders() });
    },

    // Admin-only ranking by mark count (incl. sold/gone pieces). Never rendered publicly.
    async getFigurineMarkStats(): Promise<import('./types/api').AdminFigurineMarkStat[]> {
        return webFetch('/admin/figurine-marks', { headers: authHeaders() });
    },

    async getNoticedByGuestsSettings(): Promise<import('./types/api').NoticedByGuestsSettings> {
        return webFetch('/admin/settings/noticed-by-guests', { headers: authHeaders() });
    },

    async saveNoticedByGuestsSettings(settings: import('./types/api').NoticedByGuestsSettings): Promise<import('./types/api').NoticedByGuestsSettings> {
        return webFetch('/admin/settings/noticed-by-guests', {
            method: 'PUT',
            headers: { 'Content-Type': 'application/json', ...authHeaders() },
            body: JSON.stringify(settings),
        });
    },

    async sendAnalyticsEvent(payload: AnalyticsEventPayload): Promise<void> {
        await fetch(`${webApiBase()}/analytics/events`, {
            method: 'POST',
            headers: { 'Content-Type': 'text/plain;charset=UTF-8' },
            body: JSON.stringify(payload),
            keepalive: true,
        }).catch(() => undefined);
    },

    // === READ (public) ===

    /**
     * One page of the visible collection, plus the honest `total` behind it.
     *
     * The cap goes out as `perPage` — the name the server's ListParams actually
     * deserializes. It used to be sent as `limit`, which serde silently dropped,
     * leaving `per_page` unset; the service defaults that to `i64::MAX`, so every
     * "limited" read was in fact pulling the ENTIRE catalogue and throwing the
     * tail away on the client. Callers that show a count ("42 pieces catalogued",
     * "26 more in the archive") must read it from `total`, not from `items.length`
     * — the latter is now capped, as it always claimed to be.
     */
    getFigurinesPage: fetchFigurinesPage,

    async getAllFigurines(limit?: number, loadFetch?: typeof fetch): Promise<FigurineListItem[]> {
        const { items } = await fetchFigurinesPage(limit, loadFetch);
        return items;
    },

    async getInProgressFigurines(loadFetch?: typeof fetch): Promise<FigurineListItem[]> {
        return webFetch('/figurines/in-progress', undefined, loadFetch);
    },

    // Works inside their "first look" early-release window — the book-holders'
    // shelf. The home page renders these only for a signed visitor.
    async getFirstLookFigurines(): Promise<FigurineListItem[]> {
        return webFetch('/figurines/first-look');
    },

    // Hybrid curated shelf: admin pins first, remaining slots auto-fill from the
    // private weighted mark ranking. Never carries counts — just the resolved list.
    async getNoticedByGuests(): Promise<FigurineListItem[]> {
        return webFetch('/figurines/noticed');
    },

    async getAllFigurinesAdmin(): Promise<FigurineListItem[]> {
        const res = await webFetch<{ items: FigurineListItem[] } | FigurineListItem[]>('/figurines?visible=false', {
            headers: authHeaders(),
            cache: 'no-store',
        });
        return Array.isArray(res) ? res : res.items;
    },

    async getFigurine(id: string, loadFetch?: typeof fetch): Promise<Figurine | null> {
        try {
            return await webFetch(`/figurines/${id}`, undefined, loadFetch);
        } catch (e: unknown) {
            if (e instanceof Error && e.message.includes('404')) return null;
            throw e;
        }
    },

    async getAuthorTexts(loadFetch?: typeof fetch): Promise<AuthorText[]> {
        return webFetch('/content/texts/author', undefined, loadFetch);
    },

    async getWorkshopContent(loadFetch?: typeof fetch): Promise<WorkshopItem[]> {
        return webFetch('/content/texts/workshop', undefined, loadFetch);
    },

    async getShowingRooms(loadFetch?: typeof fetch): Promise<ShowingRoom[]> {
        return webFetch('/showing-rooms', undefined, loadFetch);
    },

    // === WRITE (ADMIN) ===
    async saveFigurine(figurine: Figurine): Promise<void> {
        invalidateReadPrefix('figurines:');
        await webFetch('/figurines', {
            method: 'POST',
            headers: { 'Content-Type': 'application/json', ...authHeaders() },
            body: JSON.stringify(figurine),
        });
        // The public reads carry `Cache-Control: max-age=60, stale-while-revalidate=600`,
        // so this browser would keep serving the pre-save list and work (cover, second
        // angle, sort order) for minutes. `reload` refetches and overwrites those entries.
        const base = webApiBase();
        void Promise.allSettled([
            fetch(`${base}/figurines?visible=true`, { cache: 'reload' }),
            fetch(`${base}/figurines/${figurine.id}`, { cache: 'reload' }),
        ]);
    },

    /**
     * A work as it is stored right now, for the admin editor. `getFigurine` is the
     * public read and may come out of the HTTP cache (up to ~11 minutes stale), which
     * made a just-saved cover / second angle look unsaved on reopening — and, worse, let
     * the stale copy be saved back over the new one (▲▼ in the registry, bulk refresh).
     * The Authorization header keeps the server from marking it cacheable; `no-store`
     * keeps the browser from reusing an earlier copy.
     */
    async getFigurineFresh(id: string): Promise<Figurine | null> {
        try {
            return await webFetch(`/figurines/${id}`, { headers: authHeaders(), cache: 'no-store' });
        } catch (e: unknown) {
            if (e instanceof Error && e.message.includes('404')) return null;
            throw e;
        }
    },

    /**
     * Generate depth maps ("Living Daguerreotype" parallax) for a figurine's
     * images on demand. Runs Depth-Anything in the Rust API (CPU).
     */
    async generateFigurineDepth(id: string): Promise<DepthGenSummary> {
        return webFetch(`/admin/figurines/${id}/generate-depth`, {
            method: 'POST',
            headers: authHeaders(),
        });
    },

    /**
     * Hybrid search ("Хранитель"): rank the archive against a natural-language
     * query (RU or EN) — vector + BM25 + trigrams, fused with RRF. Closest first.
     * An empty array means "no match / query too short", so callers treat []
     * as "keep the current local view".
     */
    async semanticSearch(query: string, limit = 60): Promise<SemanticHit[]> {
        const q = query.trim();
        if (!q) return [];
        return webFetch(`/search?q=${encodeURIComponent(q)}&limit=${limit}`);
    },

    /**
     * Поиск по всему сайту — работы, небылицы, листы вестника и карты — одним
     * списком, ближайшее первым. Пусто: запрос пуст или не про сайт. Упал сервер —
     * `null`: поиск остаётся на словах, найденных в самом браузере.
     */
    async siteSearch(query: string, limit = 30): Promise<SiteHit[] | null> {
        const q = query.trim();
        if (!q) return [];
        try {
            return await webFetch<SiteHit[]>(`/search/site?q=${encodeURIComponent(q)}&limit=${limit}`);
        } catch {
            return null;
        }
    },

    /**
     * «Спросить сайт»: какая запись каталога отвечает на вопрос. Подбор на сервере
     * идёт по смыслу; текст вопроса там не сохраняется. Не ответил за 2,5 с или
     * упал — `null`: окно отвечает само, по словам.
     */
    async askRoute(question: string, lang: string): Promise<import('./types/api').AskRouteReply | null> {
        try {
            return await webFetch<import('./types/api').AskRouteReply>('/ask/route', {
                method: 'POST',
                headers: { 'Content-Type': 'application/json' },
                body: JSON.stringify({ question, lang }),
                signal: AbortSignal.timeout(2500),
            });
        } catch {
            return null;
        }
    },

    /** Вопросы окна «Спросить сайт» с темами и страницами. Не ответил — пустой список:
     *  окно покажет прежние вопросы. */
    async askQuestions(lang: string): Promise<import('./types/api').AskQuestion[]> {
        try {
            return await webFetch<import('./types/api').AskQuestion[]>(`/ask/questions?lang=${encodeURIComponent(lang)}`, {
                signal: AbortSignal.timeout(4000),
            });
        } catch {
            return [];
        }
    },

    /** Admin: каталог ответов «Спросить сайт», и выключенные тоже. */
    async adminListAskAnswers(): Promise<import('./types/api').AskAnswerEntry[]> {
        return webFetch('/admin/ask/answers', { headers: authHeaders(), cache: 'no-store' });
    },

    /** Admin: записать запись каталога (без `id` — новая); сервер приводит её в порядок. */
    async adminSaveAskAnswer(entry: import('./types/api').AskAnswerEntry): Promise<import('./types/api').AskAnswerEntry> {
        return webFetch('/admin/ask/answers', {
            method: 'PUT',
            headers: { 'Content-Type': 'application/json', ...authHeaders() },
            body: JSON.stringify(entry),
        });
    },

    async adminDeleteAskAnswer(id: string): Promise<void> {
        await webFetch(`/admin/ask/answers/${id}`, { method: 'DELETE', headers: authHeaders() });
    },

    /** Admin: каналы по языкам и черновик поста о релизе. */
    async adminChannelOverview(): Promise<import('./types/api').AdminChannelOverview> {
        return webFetch('/admin/channel', { headers: authHeaders(), cache: 'no-store' });
    },

    /** Admin: выпустить работу, байку или карту во все каналы ещё раз. */
    async adminChannelRepost(
        kind: 'work' | 'leaf' | 'card',
        id: string,
    ): Promise<import('./types/api').ChannelRepostResult> {
        return webFetch('/admin/channel/repost', {
            method: 'POST',
            headers: { 'Content-Type': 'application/json', ...authHeaders() },
            body: JSON.stringify({ kind, id }),
        });
    },

    /** Admin: сохранить пункты черновика (сервер приводит их в порядок). */
    async adminSaveReleaseNotes(
        id: string,
        notes: Record<string, import('./types/api').ReleaseLangNotes>,
    ): Promise<import('./types/api').AdminChannelOverview> {
        return webFetch(`/admin/channel/release/${encodeURIComponent(id)}/notes`, {
            method: 'PUT',
            headers: { 'Content-Type': 'application/json', ...authHeaders() },
            body: JSON.stringify({ notes }),
        });
    },

    /** Admin: отправить пост о релизе; `langs` пуст — во все, куда ещё не ушло. */
    async adminSendRelease(id: string, langs: string[] = []): Promise<import('./types/api').AdminChannelOverview> {
        return webFetch(`/admin/channel/release/${encodeURIComponent(id)}/send`, {
            method: 'POST',
            headers: { 'Content-Type': 'application/json', ...authHeaders() },
            body: JSON.stringify({ langs }),
        });
    },

    async adminDismissRelease(id: string): Promise<import('./types/api').AdminChannelOverview> {
        return webFetch(`/admin/channel/release/${encodeURIComponent(id)}/dismiss`, {
            method: 'POST',
            headers: authHeaders(),
        });
    },

    /** Admin: что у работ и байек не доделано (помощник админки). */
    async adminReadiness(): Promise<import('./types/api').ReadinessReport> {
        return webFetch('/admin/readiness', { headers: authHeaders(), cache: 'no-store' });
    },

    /** Admin: (re)build the "Хранитель" search embeddings for every visible work. */
    async reindexEmbeddings(): Promise<EmbedIndexSummary> {
        return webFetch('/admin/embeddings/reindex', {
            method: 'POST',
            headers: authHeaders(),
        });
    },

    /**
     * Admin: read a work's backstage visual caption (search-only, never shown to
     * visitors). Written by the offline captioner; returns null when unset.
     */
    async getFigurineCaption(id: string): Promise<string | null> {
        const res = await webFetch<{ caption: string | null }>(`/admin/figurines/${id}/caption`, {
            headers: authHeaders(),
        });
        return res?.caption ?? null;
    },

    /** Admin: works that lack texts or photo captions on the given languages. */
    async getMissingTranslations(langs: string[], limit: number, skip = 0): Promise<MissingTranslations> {
        const q = new URLSearchParams({ langs: langs.join(','), limit: String(limit), skip: String(skip) });
        return webFetch<MissingTranslations>(`/admin/translations/missing?${q}`, { headers: authHeaders() });
    },

    /** Admin: per section, how many records lack a translation on the given languages. */
    async getTranslationSections(langs: string[]): Promise<TranslationSectionCount[]> {
        const q = new URLSearchParams({ langs: langs.join(',') });
        return webFetch<TranslationSectionCount[]>(`/admin/translations/sections?${q}`, { headers: authHeaders() });
    },

    /** Admin: records of one section (tales, cards, site…) that lack texts on the given languages. */
    async getMissingSection(section: string, langs: string[], limit: number, skip = 0): Promise<SectionMissing> {
        const q = new URLSearchParams({ langs: langs.join(','), limit: String(limit), skip: String(skip) });
        return webFetch<SectionMissing>(`/admin/translations/sections/${section}/missing?${q}`, { headers: authHeaders() });
    },

    /** Admin: save translations of one section's records at once. */
    async importSection(section: string, items: TranslationImportItem[], overwrite: boolean): Promise<TranslationImportReport> {
        return webFetch<TranslationImportReport>('/admin/translations/sections/import', {
            method: 'POST',
            headers: { ...authHeaders(), 'Content-Type': 'application/json' },
            body: JSON.stringify({ section, items, overwrite }),
        });
    },

    /** Admin: save translations of many works at once (fills only the empty unless `overwrite`). */
    async importTranslations(items: TranslationImportItem[], overwrite: boolean): Promise<TranslationImportReport> {
        return webFetch<TranslationImportReport>('/admin/translations/import', {
            method: 'POST',
            headers: { ...authHeaders(), 'Content-Type': 'application/json' },
            body: JSON.stringify({ items, overwrite }),
        });
    },

    /** Admin: set (blank clears) a work's backstage visual caption; re-embeds it. */
    async setFigurineCaption(id: string, caption: string): Promise<void> {
        await webFetch(`/admin/figurines/${id}/caption`, {
            method: 'PUT',
            headers: { ...authHeaders(), 'Content-Type': 'application/json' },
            body: JSON.stringify({ caption }),
        });
    },

    /**
     * Admin: read a work's Pinterest SEO description — feeds feed.xml only,
     * never shown to visitors. Returns null when unset.
     */
    async getFigurinePinterestDescription(id: string): Promise<string | null> {
        const res = await webFetch<{ description: string | null }>(`/admin/figurines/${id}/pinterest-description`, {
            headers: authHeaders(),
        });
        return res?.description ?? null;
    },

    /** Admin: set (blank clears) a work's Pinterest SEO description. */
    async setFigurinePinterestDescription(id: string, description: string): Promise<void> {
        await webFetch(`/admin/figurines/${id}/pinterest-description`, {
            method: 'PUT',
            headers: { ...authHeaders(), 'Content-Type': 'application/json' },
            body: JSON.stringify({ description }),
        });
    },

    async deleteFigurine(id: string): Promise<void> {
        invalidateReadPrefix('figurines:');
        const res = await fetch(`${webApiBase()}/figurines/${id}`, {
            method: 'DELETE',
            headers: authHeaders(),
        });
        if (!res.ok) throw new Error(`Delete failed: ${res.status}`);
    },

    // === BULK FIGURINE OPS (ADMIN) ===

    /** Clear the manual per-image darkness override for every image, across every figurine. */
    async bulkClearDarkness(): Promise<BulkOpResult> {
        return webFetch('/admin/figurines/bulk/clear-darkness', {
            method: 'POST',
            headers: authHeaders(),
        });
    },

    /** Reset the manual parallax intensity override for every image, across every figurine. */
    async bulkResetParallax(): Promise<BulkOpResult> {
        return webFetch('/admin/figurines/bulk/reset-parallax', {
            method: 'POST',
            headers: authHeaders(),
        });
    },

    /** Set the same parallax intensity (0..1) on every image, across every figurine. */
    async bulkSetParallax(intensity: number): Promise<BulkOpResult> {
        return webFetch('/admin/figurines/bulk/set-parallax', {
            method: 'POST',
            headers: { 'Content-Type': 'application/json', ...authHeaders() },
            body: JSON.stringify({ intensity }),
        });
    },

    // === URL SLUGS (ADMIN) ===

    /** Generate a transliterated URL slug for every work still missing one.
     *  Idempotent — works that already have a slug are untouched. */
    async backfillSlugs(): Promise<BulkOpResult> {
        invalidateReadPrefix('figurines:');
        return webFetch('/admin/figurines/slugs/backfill', {
            method: 'POST',
            headers: authHeaders(),
        });
    },

    /** Set/regenerate a single work's URL slug. A blank/omitted `slug` regenerates
     *  from the work's name. Returns the slug actually stored (uniqueness-suffixed). */
    async setFigurineSlug(id: string, slug: string | null): Promise<string> {
        invalidateReadPrefix('figurines:');
        const res = await webFetch<{ slug: string }>(`/admin/figurines/${id}/slug`, {
            method: 'PATCH',
            headers: { 'Content-Type': 'application/json', ...authHeaders() },
            body: JSON.stringify({ slug }),
        });
        return res.slug;
    },

    /**
     * Regenerate depth maps for every image across the whole collection that
     * doesn't have one yet. Server build only, same restriction as
     * `generateFigurineDepth`.
     */
    async bulkRecalculateParallax(): Promise<DepthGenSummary> {
        return webFetch('/admin/figurines/bulk/recalculate-parallax', {
            method: 'POST',
            headers: authHeaders(),
        });
    },

    /**
     * For every figurine with at least two images, mark the second image
     * (by display order) as the "detail" (second angle) image.
     */
    /**
     * Save the registry's order: `ids` top to bottom become sort order 1, 2, 3, ….
     * Send the WHOLE list — works left out keep their old number and would collide.
     */
    async reorderFigurines(ids: string[]): Promise<BulkOpResult> {
        invalidateReadPrefix('figurines:');
        const res = await webFetch<BulkOpResult>('/admin/figurines/reorder', {
            method: 'POST',
            headers: { 'Content-Type': 'application/json', ...authHeaders() },
            body: JSON.stringify({ ids }),
        });
        // Same reason as saveFigurine: the public list is HTTP-cached for minutes.
        void fetch(`${webApiBase()}/figurines?visible=true`, { cache: 'reload' }).catch(() => {});
        return res;
    },

    async bulkSetSecondAngle(): Promise<BulkOpResult> {
        return webFetch('/admin/figurines/bulk/set-second-angle', {
            method: 'POST',
            headers: authHeaders(),
        });
    },

    /** Un-feature every figurine on the home page and delete every scheduled showing entry. */
    async bulkClearShowings(): Promise<BulkOpResult> {
        return webFetch('/admin/showings/bulk-clear', {
            method: 'POST',
            headers: authHeaders(),
        });
    },

    async getMediaInventory(): Promise<MediaInventory> {
        return webFetch('/admin/media', { headers: authHeaders() });
    },

    async getUnusedMediaReport(): Promise<MediaCleanupReport> {
        return webFetch('/admin/media/cleanup-report', { headers: authHeaders() });
    },

    async cleanupReportedUnusedMedia(): Promise<string[]> {
        const data = await webFetch<{ removed: string[] }>('/admin/media/cleanup', {
            method: 'POST',
            headers: authHeaders(),
        });
        return data.removed;
    },

    async replaceMediaEverywhere(oldPath: string, replacementFilePath: string | File): Promise<MediaReplaceResult> {
        const form = new FormData();
        form.append('targetPath', oldPath);
        form.append('file', replacementFilePath as File);
        const res = await fetch(`${webApiBase()}/admin/media/replace`, {
            method: 'POST',
            headers: authHeaders(),
            body: form,
        });
        if (!res.ok) throw new Error(`Replace failed: ${res.status}`);
        return res.json();
    },

    // nameHint: for a figurine photo, pass the figurine's name so the server can
    // give the file a readable, keyword-bearing filename instead of a bare UUID —
    // see image_id_with_hint in handlers.rs. Ignored for non-image uploads.
    async importMediaWithVariants(file: File, mediaType: 'images' | 'videos' | 'audio', nameHint?: string): Promise<ImportedMedia> {
        const form = new FormData();
        // Must be appended before `file` — the server reads fields in arrival order
        // and acts on `file` as soon as it sees it (see upload_file in handlers.rs).
        if (nameHint?.trim()) form.append('nameHint', nameHint.trim());
        form.append('file', file);
        const res = await fetch(`${webApiBase()}/upload`, {
            method: 'POST',
            headers: authHeaders(),
            body: form,
        });
        if (!res.ok) throw new Error(`Upload failed: ${res.status}`);
        const data = await res.json();
        return {
            url: webPublicUrl(data.url) ?? '',
            originalUrl: webPublicUrl(data.originalUrl),
            thumbUrl: webPublicUrl(data.thumbUrl),
        };
    },

    async saveShowingRoom(room: ShowingRoom): Promise<void> {
        await webFetch('/showing-rooms', {
            method: 'POST',
            headers: { 'Content-Type': 'application/json', ...authHeaders() },
            body: JSON.stringify(room),
        });
    },

    async deleteShowingRoom(id: string): Promise<void> {
        const res = await fetch(`${webApiBase()}/showing-rooms/${id}`, {
            method: 'DELETE',
            headers: authHeaders(),
        });
        if (!res.ok) throw new Error(`Delete failed: ${res.status}`);
    },

    async saveText(item: WorkshopItem | AuthorText, category: 'author' | 'workshop'): Promise<void> {
        const dto = {
            id: item.id,
            content: item.content,
            caption: (item as WorkshopItem).caption ?? null,
            imageUrl: (item as WorkshopItem).imageUrl ?? null,
        };
        await webFetch(`/content/texts/${category}`, {
            method: 'POST',
            headers: { 'Content-Type': 'application/json', ...authHeaders() },
            body: JSON.stringify(dto),
        });
    },

    async deleteText(id: string): Promise<void> {
        const res = await fetch(`${webApiBase()}/content/texts/${id}`, {
            method: 'DELETE',
            headers: authHeaders(),
        });
        if (!res.ok) throw new Error(`Delete failed: ${res.status}`);
    },

    /**
     * The admin-uploaded hero background, or `null` when there is none.
     *
     * It THROWS when the request fails, and that distinction is load-bearing: this used to
     * swallow the error and return `null`, so "there is no background" and "I could not ask"
     * were the same answer. The home page re-reads this after hydration (an admin's new
     * background must not wait for a redeploy), and a caller that cannot tell the two apart
     * responds to one flaky request by clearing the background the page is already showing.
     * Callers that just want a fallback still write `.catch(() => null)`.
     */
    async getMainBackground(loadFetch?: typeof fetch): Promise<string | null> {
        return dedupeRead('main-background', 4000, async () => {
            const data = await webFetch<{ url: string | null }>('/main-background', undefined, loadFetch);
            return data.url;
        });
    },

    // Deduped: the home page's load() and its init() both read this (load() to resolve the
    // hero and the <head> meta, init() so an admin's edit shows up without a rebuild), and
    // without this that is the same GET twice per page view.
    async getHomeContent(loadFetch?: typeof fetch): Promise<HomeContent> {
        return dedupeRead('home-content', 4000, async () => {
            try {
                return await webFetch<HomeContent>('/home-content', undefined, loadFetch);
            } catch {
                return getWebHomeContent();
            }
        });
    },

    async saveHomeContent(content: HomeContent): Promise<void> {
        invalidateRead('home-content');
        try {
            await webFetch('/home-content', {
                method: 'POST',
                headers: { 'Content-Type': 'application/json', ...authHeaders() },
                body: JSON.stringify(content),
            });
        } catch {
            if (typeof localStorage === 'undefined') return;
            localStorage.setItem('gotiga_home_title', content.title ?? '');
            localStorage.setItem('gotiga_home_kicker', content.kicker ?? '');
            localStorage.setItem('gotiga_home_lead', content.lead ?? '');
            localStorage.setItem('gotiga_home_hero_figurine_id', content.heroFigurineId ?? '');
            localStorage.setItem('gotiga_home_hero_caption_title', content.heroCaptionTitle ?? '');
            localStorage.setItem('gotiga_home_hero_caption_meta', content.heroCaptionMeta ?? '');
            localStorage.setItem('gotiga_home_hero_caption_cta', content.heroCaptionCta ?? '');
            localStorage.setItem('gotiga_home_hero_mode', content.heroMode ?? '');
            localStorage.setItem('gotiga_home_vitrine_figurine_id', content.vitrineFigurineId ?? '');
        }
    },

    async setMainBackground(fileOrPath: string | File): Promise<string> {
        try {
            const file = fileOrPath as File;
            const form = new FormData();
            form.append('file', file);
            const res = await fetch(`${webApiBase()}/main-background`, {
                method: 'POST',
                headers: authHeaders(),
                body: form,
            });
            if (!res.ok) throw new Error(`Upload failed: ${res.status}`);
            const data = await res.json();
            return data.url as string;
        } finally {
            invalidateRead('main-background');
        }
    },

    // === SYNC & SETTINGS ===
    async getSettings(): Promise<AppSettings> {
        return getWebSettings();
    },

    async saveSettings(settings: AppSettings): Promise<void> {
        localStorage.setItem('gotiga_server_url', settings.serverUrl);
        localStorage.setItem('gotiga_api_key', settings.apiKey);
        invalidateServerUrlCache(); // drop the cached origin so media URLs re-resolve
    },

    async getServerReleases(): Promise<ServerRelease[]> {
        try {
            return await webFetch('/admin/releases', { headers: authHeaders() });
        } catch {
            return [];
        }
    },

    async activateServerRelease(id: string): Promise<void> {
        await webFetch(`/admin/releases/${id}/activate`, {
            method: 'POST',
            headers: authHeaders(),
        });
    },

    async getAuthorProfile(loadFetch?: typeof fetch): Promise<AuthorProfile> {
        return dedupeRead('author-profile', 4000, async () => {
            return webFetch('/author/profile', undefined, loadFetch);
        });
    },

    async saveAuthorProfile(profile: AuthorProfile): Promise<void> {
        try {
            await webFetch('/author/profile', {
                method: 'POST',
                headers: { 'Content-Type': 'application/json', ...authHeaders() },
                body: JSON.stringify(profile),
            });
        } finally {
            invalidateRead('author-profile');
        }
    },

    async submitOrder(order: OrderRequest, sessionToken?: string | null): Promise<import('./types/api').OrderCreatedResponse> {
        const headers: Record<string, string> = { 'Content-Type': 'application/json' };
        if (sessionToken) headers.Authorization = `Bearer ${sessionToken}`;
        return webFetch('/orders', {
            method: 'POST',
            headers,
            body: JSON.stringify(withLang(order)),
        });
    },

    async getNotifyByToken(token: string): Promise<import('./types/api').NotifyInfo | null> {
        try {
            return await webFetch(`/orders/notify/${token}`);
        } catch (err) {
            if (isNotFoundError(err)) return null;
            throw err;
        }
    },

    async cancelNotifyByToken(token: string): Promise<void> {
        await webFetch(`/orders/notify/${token}`, { method: 'POST' });
    },

    async listOrders(opts?: { status?: string; mode?: OrderMode; page?: number; perPage?: number }): Promise<import('./types/api').OrdersPage> {
        const p = new URLSearchParams();
        if (opts?.status)  p.set('status',  opts.status);
        if (opts?.mode)    p.set('mode',    opts.mode);
        if (opts?.page)    p.set('page',    String(opts.page));
        if (opts?.perPage) p.set('perPage', String(opts.perPage));
        const qs = p.toString() ? `?${p}` : '';
        return webFetch(`/admin/orders${qs}`, { headers: authHeaders() });
    },

    async updateOrderStatus(
        id: string,
        status: OrderStatus,
        opts?: {
            adminNotes?: string | null;
            reserveStatus?: ReserveStatus | null;
            reserveExpiresAt?: string | null;
            adminTermsNote?: string | null;
            invoiceNote?: string | null;
        } | string
    ): Promise<void> {
        const payload = typeof opts === 'string'
            ? { status, adminNotes: opts }
            : { status, ...(opts ?? {}) };
        await webFetch(`/admin/orders/${id}`, {
            method: 'PATCH',
            headers: { 'Content-Type': 'application/json', ...authHeaders() },
            body: JSON.stringify(payload),
        });
    },

    async issueOrderCertificate(id: string): Promise<CollectorCertificateDto> {
        return webFetch(`/admin/orders/${id}/certificate`, {
            method: 'POST',
            headers: authHeaders(),
        });
    },

    async revokeOrderCertificate(id: string): Promise<CollectorCertificateDto> {
        return webFetch(`/admin/orders/${id}/certificate`, {
            method: 'DELETE',
            headers: authHeaders(),
        });
    },

    async getPublicCertificate(token: string): Promise<PublicCertificateDto> {
        return webFetch(`/certificates/${encodeURIComponent(token)}`);
    },

    // === SCHEDULE & BOOKINGS (PUBLIC) ===

    async getFigurineSchedule(figurineId: string): Promise<FigurineSchedule> {
        return webFetch(`/figurines/${figurineId}/schedule`);
    },

    async submitBooking(req: CreateBookingRequest, sessionToken?: string | null): Promise<import('./types/api').BookingCreatedResponse> {
        const headers: Record<string, string> = { 'Content-Type': 'application/json' };
        if (sessionToken) headers.Authorization = `Bearer ${sessionToken}`;
        return webFetch(`/figurines/${req.figurineId}/book`, {
            method: 'POST',
            headers,
            body: JSON.stringify(withLang(req)),
        });
    },

    async getBookingByToken(token: string): Promise<import('./types/api').BookingCancelInfo> {
        return webFetch(`/bookings/cancel/${encodeURIComponent(token)}`);
    },

    // Batch token lookup — one request for many claim tokens. Tokens not found are
    // simply absent from the returned map (same semantics as a 404 on the single GET).
    async getBookingsByTokens(tokens: string[]): Promise<Record<string, import('./types/api').BookingCancelInfo>> {
        if (tokens.length === 0) return {};
        return webFetch('/bookings/by-tokens', {
            method: 'POST',
            headers: { 'Content-Type': 'application/json' },
            body: JSON.stringify({ tokens }),
        });
    },

    async cancelBookingByToken(token: string): Promise<void> {
        await webFetch(`/bookings/cancel/${encodeURIComponent(token)}`, { method: 'POST' });
    },

    async rescheduleBookingByToken(token: string, req: RescheduleBookingRequest): Promise<import('./types/api').BookingCancelInfo> {
        return webFetch(`/bookings/cancel/${encodeURIComponent(token)}/reschedule`, {
            method: 'PATCH',
            headers: { 'Content-Type': 'application/json' },
            body: JSON.stringify(req),
        });
    },

    async setFigurineLike(figurineId: string, visitorToken: string, liked: boolean, sessionToken?: string | null): Promise<import('./types/api').LikeToggleResponse> {
        const headers: Record<string, string> = { 'Content-Type': 'application/json' };
        if (sessionToken) headers.Authorization = `Bearer ${sessionToken}`;
        return webFetch(`/figurines/${figurineId}/like`, {
            method: 'POST',
            headers,
            body: JSON.stringify({ visitorToken, liked }),
        });
    },

    // A single quiet wax-seal gesture, not a rating — no count is ever returned here.
    // `tone: null` clears the mark; the caller decides the target state explicitly.
    async toggleFigurineMark(figurineId: string, visitorToken: string, tone: import('./types/api').MarkTone | null): Promise<import('./types/api').MarkToggleResponse> {
        return webFetch(`/figurines/${figurineId}/mark`, {
            method: 'POST',
            headers: { 'Content-Type': 'application/json' },
            body: JSON.stringify({ visitorToken, tone }),
        });
    },

    async getBookingRules(): Promise<BookingRules> {
        return webFetch('/booking-rules');
    },

    async saveBookingRules(rules: BookingRules): Promise<void> {
        await webFetch('/admin/booking-rules', {
            method: 'PUT',
            headers: { 'Content-Type': 'application/json', ...authHeaders() },
            body: JSON.stringify(rules),
        });
    },

    async joinWaitlist(figurineId: string, req: CreateWaitlistRequest): Promise<import('./types/api').WaitlistCreatedResponse> {
        return webFetch(`/figurines/${figurineId}/waitlist`, {
            method: 'POST',
            headers: { 'Content-Type': 'application/json' },
            body: JSON.stringify(withLang(req)),
        });
    },

    async getWaitlistByToken(token: string): Promise<import('./types/api').WaitlistCancelInfo | null> {
        try {
            return await webFetch(`/waitlist/leave/${token}`);
        } catch (err) {
            if (isNotFoundError(err)) return null;
            throw err;
        }
    },

    async leaveWaitlistByToken(token: string): Promise<void> {
        await webFetch(`/waitlist/leave/${token}`, { method: 'POST' });
    },

    async adminListWaitlist(figurineId?: string): Promise<WaitlistEntryDto[]> {
        const qs = figurineId ? `?figurineId=${encodeURIComponent(figurineId)}` : '';
        return webFetch(`/admin/waitlist${qs}`, { headers: authHeaders() });
    },

    async adminRemoveFromWaitlist(id: string): Promise<void> {
        const res = await fetch(`${webApiBase()}/admin/waitlist/${id}`, {
            method: 'DELETE',
            headers: authHeaders(),
        });
        if (!res.ok) throw new Error(`Delete failed: ${res.status}`);
    },

    async adminNotifyWaitlist(figurineId: string): Promise<{ notified: number; total: number }> {
        return webFetch(`/admin/waitlist/${figurineId}/notify`, {
            method: 'POST',
            headers: authHeaders(),
        });
    },

    // === NEWSLETTER ("visitor book") ===

    async subscribe(req: CreateSubscriptionRequest): Promise<import('./types/api').SubscriptionCreatedResponse> {
        return webFetch('/subscribe', {
            method: 'POST',
            headers: { 'Content-Type': 'application/json' },
            body: JSON.stringify(req),
        });
    },

    // === PUSH (уведомления о новом на сайте) ===

    /** Открытый ключ сервера; `null` — уведомления на этом сервере не настроены. */
    async getPushConfig(): Promise<{ publicKey: string } | null> {
        try {
            return await webFetch('/push/config');
        } catch (err) {
            if (isNotFoundError(err)) return null;
            throw err;
        }
    },

    async pushSubscribe(req: import('./types/api').PushSubscribeRequest): Promise<void> {
        await webFetch('/push/subscribe', {
            method: 'POST',
            headers: { 'Content-Type': 'application/json' },
            body: JSON.stringify(req),
        });
    },

    async pushUnsubscribe(endpoint: string): Promise<void> {
        await webFetch('/push/unsubscribe', {
            method: 'POST',
            headers: { 'Content-Type': 'application/json' },
            body: JSON.stringify({ endpoint }),
        });
    },

    async getSubscriptionByToken(token: string): Promise<import('./types/api').SubscriberInfo | null> {
        try {
            return await webFetch(`/subscribe/leave/${token}`);
        } catch (err) {
            if (isNotFoundError(err)) return null;
            throw err;
        }
    },

    /**
     * Книга дома в Telegram — отдельный канал, а не способ подтвердить почту:
     * вести приходят в бота. Вошедшему через Telegram подписка оформляется
     * сразу (`link: null`), остальным дана ссылка нажать «Запустить».
     */
    async subscribeTelegram(
        req: { lang: string; source: string; ageConfirmed: boolean },
        sessionToken?: string | null,
    ): Promise<import('./types/api').TelegramSubscribeResponse> {
        const headers: Record<string, string> = { 'Content-Type': 'application/json' };
        if (sessionToken) headers['Authorization'] = `Bearer ${sessionToken}`;
        return webFetch('/subscribe/telegram', {
            method: 'POST',
            headers,
            body: JSON.stringify(req),
        });
    },

    /** Ссылка из письма «подтвердите адрес». 404 — ссылка неверна или остыла. */
    async confirmSubscription(token: string): Promise<void> {
        await webFetch(`/subscribe/confirm/${encodeURIComponent(token)}`, { method: 'POST' });
    },

    /** Ссылка из письма слежения за эскизом. 404 — неверна или остыла. */
    async confirmGazetteWatch(token: string): Promise<void> {
        await webFetch(`/gazette/watch/confirm/${encodeURIComponent(token)}`, { method: 'POST' });
    },

    async unsubscribeByToken(token: string): Promise<void> {
        await webFetch(`/subscribe/leave/${token}`, { method: 'POST' });
    },

    async adminListSubscribers(): Promise<SubscriberDto[]> {
        return webFetch('/admin/subscribers', { headers: authHeaders() });
    },

    async adminRemoveSubscriber(id: string): Promise<void> {
        const res = await fetch(`${webApiBase()}/admin/subscribers/${id}`, {
            method: 'DELETE',
            headers: authHeaders(),
        });
        if (!res.ok) throw new Error(`Delete failed: ${res.status}`);
    },

    // === CONTACT MESSAGES ("write to the author") ===

    async submitContactMessage(req: CreateContactMessageRequest): Promise<void> {
        await webFetch('/contact', {
            method: 'POST',
            headers: { 'Content-Type': 'application/json' },
            body: JSON.stringify(req),
        });
    },

    async adminListContactMessages(): Promise<ContactMessageDto[]> {
        return webFetch('/admin/contact-messages', { headers: authHeaders() });
    },

    async adminMarkContactMessageRead(id: string): Promise<void> {
        const res = await fetch(`${webApiBase()}/admin/contact-messages/${id}/read`, {
            method: 'POST',
            headers: authHeaders(),
        });
        if (!res.ok) throw new Error(`Mark read failed: ${res.status}`);
    },

    async adminRemoveContactMessage(id: string): Promise<void> {
        const res = await fetch(`${webApiBase()}/admin/contact-messages/${id}`, {
            method: 'DELETE',
            headers: authHeaders(),
        });
        if (!res.ok) throw new Error(`Delete failed: ${res.status}`);
    },

    // === SHOWINGS (ADMIN) ===

    async listShowings(): Promise<ShowingDto[]> {
        return webFetch('/admin/showings', { headers: authHeaders() });
    },

    async saveShowing(req: SaveShowingRequest): Promise<ShowingDto> {
        return webFetch('/admin/showings', {
            method: 'POST',
            headers: { 'Content-Type': 'application/json', ...authHeaders() },
            body: JSON.stringify(req),
        });
    },

    async deleteShowing(id: string): Promise<void> {
        const res = await fetch(`${webApiBase()}/admin/showings/${id}`, {
            method: 'DELETE',
            headers: authHeaders(),
        });
        if (!res.ok) throw new Error(`Delete failed: ${res.status}`);
    },

    // === BOOKINGS (ADMIN) ===

    async listBookings(opts?: { status?: string; figurineId?: string; page?: number; perPage?: number }): Promise<BookingsPage> {
        const p = new URLSearchParams();
        if (opts?.status)     p.set('status',     opts.status);
        if (opts?.figurineId) p.set('figurineId', opts.figurineId);
        if (opts?.page)       p.set('page',       String(opts.page));
        if (opts?.perPage)    p.set('perPage',     String(opts.perPage));
        const qs = p.toString() ? `?${p}` : '';
        return webFetch(`/admin/bookings${qs}`, { headers: authHeaders() });
    },

    async updateBookingStatus(id: string, status: string, adminNotes?: string, curatorConditions?: string): Promise<void> {
        await webFetch(`/admin/bookings/${id}/status`, {
            method: 'PUT',
            headers: { 'Content-Type': 'application/json', ...authHeaders() },
            body: JSON.stringify({ status, adminNotes: adminNotes ?? null, curatorConditions: curatorConditions ?? null }),
        });
    },

    // === USER AUTH ===

    /**
     * Завести имя.
     *
     * `pending: true` — письмо ушло, сессия придёт по ссылке (`confirmEmail`);
     * ответ на занятый адрес при этом неотличим от ответа на свободный.
     * `pending: false` — у дома не настроена почта, и сессия приходит сразу.
     */
    async userRegister(email: string, displayName: string, selections: [string, string, string, string], pool: string[][], ageConfirmed: boolean): Promise<RegisterResponse> {
        return webFetch('/auth/register', {
            method: 'POST',
            headers: { 'Content-Type': 'application/json' },
            body: JSON.stringify({ email, displayName, selections, pool, ageConfirmed }),
        });
    },

    async userLoginChallenge(email: string): Promise<LoginChallengeResponse> {
        return webFetch('/auth/login/challenge', {
            method: 'POST',
            headers: { 'Content-Type': 'application/json' },
            body: JSON.stringify({ email }),
        });
    },

    async userLoginVerify(challengeId: string, tokens: [string, string, string, string]): Promise<LoginVerifyResponse> {
        return webFetch('/auth/login/verify', {
            method: 'POST',
            headers: { 'Content-Type': 'application/json' },
            body: JSON.stringify({ challengeId, tokens }),
        });
    },

    /** Перешли по ссылке из письма: адрес подтверждён, человек внутри. */
    async confirmEmail(token: string): Promise<LoginVerifyResponse> {
        return webFetch('/auth/confirm', {
            method: 'POST',
            headers: { 'Content-Type': 'application/json' },
            body: JSON.stringify({ token }),
        });
    },

    /** Выслать приглашение заново — своему же адресу. */
    async resendConfirmEmail(sessionToken: string): Promise<void> {
        await webFetch('/auth/confirm/resend', {
            method: 'POST',
            headers: { Authorization: `Bearer ${sessionToken}` },
        });
    },

    /**
     * Прислать себе ключ к знакам — в любой доказанный канал: на открытую
     * почту, в привязанный Telegram или в оба сразу.
     */
    async askForSignsLetter(sessionToken: string): Promise<void> {
        await webFetch('/auth/signs/letter', {
            method: 'POST',
            headers: { Authorization: `Bearer ${sessionToken}` },
        });
    },

    /** Свои открытые двери. */
    async userSessions(sessionToken: string): Promise<OwnSessionDto[]> {
        return webFetch('/auth/sessions', {
            headers: { Authorization: `Bearer ${sessionToken}` },
        });
    },

    /** Закрыть все двери, кроме этой. */
    async userCloseOtherSessions(sessionToken: string): Promise<{ closed: number }> {
        return webFetch('/auth/sessions/others', {
            method: 'DELETE',
            headers: { Authorization: `Bearer ${sessionToken}` },
        });
    },

    // === ВХОД ЧЕРЕЗ TELEGRAM ===

    async telegramLoginConfig(): Promise<import('./types/api').TelegramLoginConfig> {
        return webFetch('/auth/telegram/config');
    },

    /**
     * Доиграть вход за Telegram — только на стенде своей машины. Маршрута
     * снаружи не существует вовсе, поэтому зовётся он лишь тогда, когда сервер
     * сам назвался местным (`TelegramLoginConfig.local`).
     */
    async telegramPlayLocally(code: string, yes = true): Promise<void> {
        await webFetch(`/auth/telegram/local/${code}${yes ? '' : '?answer=no'}`, {
            headers: { Accept: 'text/html' },
        });
    },

    /**
     * Начать вход. С `sessionToken` это привязка Telegram к уже вошедшему
     * аккаунту: ручка одна, потому что обряд один.
     */
    async telegramLoginCode(
        sessionToken?: string | null,
        ageConfirmed = false
    ): Promise<import('./types/api').TelegramCodeResponse> {
        const headers: Record<string, string> = { 'Content-Type': 'application/json' };
        if (sessionToken) headers.Authorization = `Bearer ${sessionToken}`;
        // `ageConfirmed` нужен серверу, только если заводится новое имя.
        return webFetch('/auth/telegram/code', {
            method: 'POST',
            headers,
            body: JSON.stringify({ ageConfirmed }),
        });
    },

    /**
     * Назвать почту, когда её спросило дело. Только первая: замену почты
     * сервер отклонит — она меняет личность и по дороге к заказу не делается.
     */
    async nameEmail(sessionToken: string, email: string): Promise<UserDto> {
        return webFetch('/auth/email', {
            method: 'POST',
            headers: { 'Content-Type': 'application/json', Authorization: `Bearer ${sessionToken}` },
            body: JSON.stringify({ email }),
        });
    },

    /** Снять вторую дверь. Сервер откажет, если она единственная. */
    async telegramUnlink(sessionToken: string): Promise<UserDto> {
        return webFetch('/auth/telegram/link', {
            method: 'DELETE',
            headers: { Authorization: `Bearer ${sessionToken}` },
        });
    },

    async telegramLoginStatus(code: string): Promise<import('./types/api').TelegramCodeStatus> {
        return webFetch(`/auth/telegram/code/${encodeURIComponent(code)}`);
    },

    // === ВХОД ЧЕРЕЗ GOOGLE И APPLE ===

    async oauthConfig(): Promise<import('./types/api').OauthConfig> {
        return webFetch('/auth/oauth/config');
    },

    /**
     * Начать вход. С `sessionToken` это привязка провайдера к уже вошедшему
     * имени: ручка одна, потому что обряд один. `returnOrigin` — сайт, на
     * который вернётся браузер (на стенде фронт стоит не там, где API).
     */
    async oauthStart(
        provider: import('./types/api').OauthProvider,
        sessionToken?: string | null,
        ageConfirmed = false
    ): Promise<import('./types/api').OauthStart> {
        const headers: Record<string, string> = { 'Content-Type': 'application/json' };
        if (sessionToken) headers.Authorization = `Bearer ${sessionToken}`;
        return webFetch(`/auth/oauth/${provider}/start`, {
            method: 'POST',
            headers,
            // `ageConfirmed` нужен серверу, только если заводится новое имя:
            // вернувшегося и привязку из профиля он не касается.
            body: JSON.stringify({ returnOrigin: window.location.origin, ageConfirmed }),
        });
    },

    /**
     * Забрать результат: привязка и одноразовый код вместе, в теле, а не в
     * адресе — им не место в истории. Код видит только браузер, вернувшийся от
     * провайдера, привязку знает только вкладка, просившая вход; обмен кода
     * сервер делает лишь когда пришли оба. `appleUser` — JSON с именем, который
     * Apple присылает при первом согласии.
     */
    async oauthRedeem(
        state: string,
        binder: string,
        code: string,
        appleUser?: string | null
    ): Promise<import('./types/api').OauthRedeem> {
        return webFetch('/auth/oauth/redeem', {
            method: 'POST',
            headers: { 'Content-Type': 'application/json' },
            body: JSON.stringify({ state, binder, code, user: appleUser ?? null }),
        });
    },

    /** Снять Google или Apple. Сервер откажет, если это последняя дверь. */
    async oauthUnlink(provider: import('./types/api').OauthProvider, sessionToken: string): Promise<UserDto> {
        return webFetch(`/auth/oauth/${provider}/link`, {
            method: 'DELETE',
            headers: { Authorization: `Bearer ${sessionToken}` },
        });
    },

    async userLogout(sessionToken: string): Promise<void> {
        await webFetch('/auth/logout', {
            method: 'POST',
            headers: { Authorization: `Bearer ${sessionToken}` },
        });
    },

    async userMe(sessionToken: string): Promise<UserDto> {
        return webFetch('/auth/me', {
            headers: { Authorization: `Bearer ${sessionToken}` },
        });
    },

    async userLinkBookings(sessionToken: string, cancelTokens: string[]): Promise<{ linked: number }> {
        return webFetch('/auth/link-bookings', {
            method: 'POST',
            headers: { 'Content-Type': 'application/json', Authorization: `Bearer ${sessionToken}` },
            body: JSON.stringify({ cancelTokens }),
        });
    },

    async userProfileBookings(sessionToken: string): Promise<UserBookingDto[]> {
        return webFetch('/profile/bookings', {
            headers: { Authorization: `Bearer ${sessionToken}` },
        });
    },

    async userProfileOrders(sessionToken: string): Promise<UserOrderDto[]> {
        return webFetch('/profile/orders', {
            headers: { Authorization: `Bearer ${sessionToken}` },
        });
    },

    async getWishlist(sessionToken: string): Promise<string[]> {
        return webFetch('/profile/wishlist', {
            headers: { Authorization: `Bearer ${sessionToken}` },
        });
    },

    async userProfileWaitlist(sessionToken: string): Promise<WaitlistEntryDto[]> {
        return webFetch('/profile/waitlist', {
            headers: { Authorization: `Bearer ${sessionToken}` },
        });
    },

    async setWishlist(sessionToken: string, figurineIds: string[]): Promise<string[]> {
        return webFetch('/profile/wishlist', {
            method: 'PUT',
            headers: { 'Content-Type': 'application/json', Authorization: `Bearer ${sessionToken}` },
            body: JSON.stringify({ figurineIds }),
        });
    },

    // Attach a guest request (booking / waitlist / notify / commission) to the
    // account by its secret code — for visitors who lost the localStorage receipt.
    async linkClaimByToken(sessionToken: string, token: string): Promise<import('./types/api').LinkClaimResponse> {
        return webFetch('/profile/claims/link', {
            method: 'POST',
            headers: { 'Content-Type': 'application/json', Authorization: `Bearer ${sessionToken}` },
            body: JSON.stringify({ token }),
        });
    },

    async updateProfile(sessionToken: string, displayName: string): Promise<UserDto> {
        return webFetch('/profile/me', {
            method: 'PATCH',
            headers: { 'Content-Type': 'application/json', Authorization: `Bearer ${sessionToken}` },
            body: JSON.stringify({ displayName }),
        });
    },

    async uploadAvatar(sessionToken: string, file: File): Promise<UserDto> {
        const form = new FormData();
        form.append('file', file);
        return webFetch('/profile/avatar', {
            method: 'POST',
            headers: { Authorization: `Bearer ${sessionToken}` },
            body: form,
        });
    },

    async deleteAccount(sessionToken: string): Promise<void> {
        await webFetch('/profile/me', {
            method: 'DELETE',
            headers: { Authorization: `Bearer ${sessionToken}` },
        });
    },

    // === ADMIN USER MANAGEMENT ===

    async adminListUsers(opts?: { search?: string; page?: number; perPage?: number }): Promise<AdminUsersPage> {
        const p = new URLSearchParams();
        if (opts?.search)   p.set('search',   opts.search);
        if (opts?.page)     p.set('page',     String(opts.page));
        if (opts?.perPage)  p.set('perPage',  String(opts.perPage));
        const qs = p.toString() ? `?${p}` : '';
        return webFetch(`/admin/users${qs}`, { headers: authHeaders() });
    },

    async adminGetUser(id: string): Promise<AdminUserDetail> {
        return webFetch(`/admin/users/${id}`, { headers: authHeaders() });
    },

    async adminRevokeUserSessions(id: string): Promise<{ revoked: number }> {
        return webFetch(`/admin/users/${id}/sessions`, {
            method: 'DELETE',
            headers: authHeaders(),
        });
    },

    async adminUpdateUserNotes(id: string, adminNotes: string | null): Promise<void> {
        await webFetch(`/admin/users/${id}/notes`, {
            method: 'PATCH',
            headers: { 'Content-Type': 'application/json', ...authHeaders() },
            body: JSON.stringify({ adminNotes }),
        });
    },

    async adminSetUserBlocked(id: string, blocked: boolean): Promise<void> {
        await webFetch(`/admin/users/${id}/block`, {
            method: 'PATCH',
            headers: { 'Content-Type': 'application/json', ...authHeaders() },
            body: JSON.stringify({ blocked }),
        });
    },

    async adminGenerateResetToken(id: string): Promise<ResetTokenResponse> {
        return webFetch(`/admin/users/${id}/reset-token`, {
            method: 'POST',
            headers: authHeaders(),
        });
    },

    async getUserThreads(sessionToken: string): Promise<{ threads: MessageThreadDto[]; unread: number }> {
        return webFetch('/profile/threads', { headers: { Authorization: `Bearer ${sessionToken}` } });
    },

    async getThread(sessionToken: string, threadId: string): Promise<ThreadDetailDto> {
        return webFetch(`/profile/threads/${threadId}`, { headers: { Authorization: `Bearer ${sessionToken}` } });
    },

    async createThread(sessionToken: string, subject: string, body: string, category?: string, attachmentUrls?: AttachmentInput[]): Promise<ThreadDetailDto> {
        return webFetch('/profile/threads', {
            method: 'POST',
            headers: { 'Content-Type': 'application/json', Authorization: `Bearer ${sessionToken}` },
            body: JSON.stringify({ subject, body, category, attachmentUrls }),
        });
    },

    async replyToThread(sessionToken: string, threadId: string, body: string, attachmentUrls?: AttachmentInput[]): Promise<ThreadMessageDto> {
        return webFetch(`/profile/threads/${threadId}/reply`, {
            method: 'POST',
            headers: { 'Content-Type': 'application/json', Authorization: `Bearer ${sessionToken}` },
            body: JSON.stringify({ body, attachmentUrls }),
        });
    },

    /** Upload an image as a logged-in user (commission refs, chat attachments). */
    async uploadUserMedia(sessionToken: string, file: File): Promise<AttachmentInput> {
        const form = new FormData();
        form.append('file', file);
        const res = await fetch(`${webApiBase()}/profile/uploads`, {
            method: 'POST',
            headers: { Authorization: `Bearer ${sessionToken}` },
            body: form,
        });
        if (!res.ok) throw new Error(`Upload failed: ${res.status}`);
        const data = await res.json();
        return {
            url: webPublicUrl(data.url) ?? '',
            thumbUrl: webPublicUrl(data.thumbUrl),
        };
    },

    /** Guest photo for a request: no sign-in, one file, re-encoded to WebP. Echo the result in `attachmentUrls`. */
    async uploadCommissionPhoto(file: File): Promise<AttachmentInput> {
        const form = new FormData();
        form.append('file', file);
        const res = await fetch(`${webApiBase()}/commissions/uploads`, { method: 'POST', body: form });
        if (!res.ok) throw Object.assign(new Error(`Upload failed: ${res.status}`), { status: res.status });
        const data = await res.json();
        return {
            url: webPublicUrl(data.url) ?? '',
            thumbUrl: webPublicUrl(data.thumbUrl),
        };
    },

    async adminListThreads(opts?: { category?: string; status?: string; page?: number; perPage?: number }): Promise<{ items: Array<{ thread: MessageThreadDto; user: { id: string; displayName: string; email: string } }>; total: number; page: number; perPage: number }> {
        const p = new URLSearchParams();
        if (opts?.category) p.set('category', opts.category);
        if (opts?.status)   p.set('status',   opts.status);
        if (opts?.page)     p.set('page',     String(opts.page));
        if (opts?.perPage)  p.set('perPage',  String(opts.perPage));
        const qs = p.toString() ? `?${p}` : '';
        return webFetch(`/admin/threads${qs}`, { headers: authHeaders() });
    },

    async adminGetThread(threadId: string): Promise<ThreadDetailDto> {
        return webFetch(`/admin/threads/${threadId}`, { headers: authHeaders() });
    },

    async adminCreateThreadForUser(userId: string, subject: string, body: string, category?: string, attachmentUrls?: AttachmentInput[]): Promise<ThreadDetailDto> {
        return webFetch(`/admin/users/${userId}/threads`, {
            method: 'POST',
            headers: { 'Content-Type': 'application/json', ...authHeaders() },
            body: JSON.stringify({ subject, body, category, attachmentUrls }),
        });
    },

    async adminReplyToThread(threadId: string, body: string, attachmentUrls?: AttachmentInput[]): Promise<ThreadMessageDto> {
        return webFetch(`/admin/threads/${threadId}/reply`, {
            method: 'POST',
            headers: { 'Content-Type': 'application/json', ...authHeaders() },
            body: JSON.stringify({ body, attachmentUrls }),
        });
    },

    // === COMMISSIONS ===
    async submitCommission(req: CommissionRequest, sessionToken?: string): Promise<CommissionCreatedResponse> {
        const headers: Record<string, string> = { 'Content-Type': 'application/json' };
        if (sessionToken) headers.Authorization = `Bearer ${sessionToken}`;
        return webFetch('/commissions', {
            method: 'POST',
            headers,
            body: JSON.stringify(req),
        });
    },

    async claimCommission(sessionToken: string, claimToken: string): Promise<CommissionDto> {
        return webFetch('/profile/commissions/claim', {
            method: 'POST',
            headers: { 'Content-Type': 'application/json', Authorization: `Bearer ${sessionToken}` },
            body: JSON.stringify({ claimToken }),
        });
    },

    async getUserCommissions(sessionToken: string): Promise<CommissionDto[]> {
        const data = await webFetch<{ commissions: CommissionDto[] }>('/profile/commissions', {
            headers: { Authorization: `Bearer ${sessionToken}` },
        });
        return data.commissions;
    },

    async editCommission(sessionToken: string, id: string, req: EditCommissionRequest): Promise<CommissionDto> {
        return webFetch(`/profile/commissions/${id}`, {
            method: 'PATCH',
            headers: { 'Content-Type': 'application/json', Authorization: `Bearer ${sessionToken}` },
            body: JSON.stringify(req),
        });
    },

    async deleteCommission(sessionToken: string, id: string): Promise<void> {
        await webFetch(`/profile/commissions/${id}`, {
            method: 'DELETE',
            headers: { Authorization: `Bearer ${sessionToken}` },
        });
    },

    async adminDeleteCommission(id: string): Promise<void> {
        await webFetch(`/admin/commissions/${id}`, {
            method: 'DELETE',
            headers: authHeaders(),
        });
    },

    async adminListCommissions(opts?: { status?: string; similar?: boolean; page?: number; perPage?: number }): Promise<CommissionsPage> {
        const p = new URLSearchParams();
        if (opts?.status)  p.set('status',  opts.status);
        if (opts?.similar) p.set('similar', 'true');
        if (opts?.page)    p.set('page',    String(opts.page));
        if (opts?.perPage) p.set('perPage', String(opts.perPage));
        const qs = p.toString() ? `?${p}` : '';
        return webFetch(`/admin/commissions${qs}`, { headers: authHeaders() });
    },

    async updateCommissionStatus(id: string, status: CommissionDto['status'], opts?: { adminNotes?: string; figurineId?: string }): Promise<CommissionDto> {
        return webFetch(`/admin/commissions/${id}`, {
            method: 'PATCH',
            headers: { 'Content-Type': 'application/json', ...authHeaders() },
            body: JSON.stringify({ status, adminNotes: opts?.adminNotes, figurineId: opts?.figurineId }),
        });
    },

    async issueCommissionCertificate(id: string): Promise<CollectorCertificateDto> {
        return webFetch(`/admin/commissions/${id}/certificate`, {
            method: 'POST',
            headers: authHeaders(),
        });
    },

    async revokeCommissionCertificate(id: string): Promise<CollectorCertificateDto> {
        return webFetch(`/admin/commissions/${id}/certificate`, {
            method: 'DELETE',
            headers: authHeaders(),
        });
    },

    async adminResolveThread(threadId: string): Promise<void> {
        await webFetch(`/admin/threads/${threadId}/resolve`, { method: 'POST', headers: authHeaders() });
    },

    async adminReopenThread(threadId: string): Promise<void> {
        await webFetch(`/admin/threads/${threadId}/reopen`, { method: 'POST', headers: authHeaders() });
    },

    async requestPasswordReset(email: string): Promise<void> {
        await webFetch('/auth/forgot-password', {
            method: 'POST',
            headers: { 'Content-Type': 'application/json' },
            body: JSON.stringify({ email }),
        });
    },

    async validateResetToken(token: string): Promise<{ id: string; email: string; displayName: string }> {
        return webFetch(`/auth/reset-token/${token}`);
    },

    async applyPasswordReset(
        token: string,
        selections: [string, string, string, string],
        pool: string[][]
    ): Promise<import('./types/api').ApplyPasswordResetResponse> {
        return webFetch('/auth/reset-password', {
            method: 'POST',
            headers: { 'Content-Type': 'application/json' },
            body: JSON.stringify({ token, selections, pool }),
        });
    },

    // === COMMENTS ===

    async getComments(figurineId: string, newestFirst = false): Promise<CommentDto[]> {
        try {
            const qs = newestFirst ? '?sort=newest' : '';
            return await webFetch(`/figurines/${figurineId}/comments${qs}`);
        } catch {
            return [];
        }
    },

    async submitComment(figurineId: string, req: SubmitCommentRequest, sessionToken?: string | null): Promise<void> {
        const headers: Record<string, string> = { 'Content-Type': 'application/json' };
        if (sessionToken) headers['Authorization'] = `Bearer ${sessionToken}`;
        await webFetch(`/figurines/${figurineId}/comments`, {
            method: 'POST',
            headers,
            body: JSON.stringify(withLang(req)),
        });
    },

    async adminListComments(opts?: { pending?: boolean; figurineId?: string; sort?: 'newest' | 'oldest'; page?: number; perPage?: number }): Promise<AdminCommentsPage> {
        const p = new URLSearchParams();
        if (opts?.pending)     p.set('pending',    'true');
        if (opts?.figurineId)  p.set('figurineId', opts.figurineId);
        if (opts?.sort)        p.set('sort',        opts.sort);
        if (opts?.page)        p.set('page',        String(opts.page));
        if (opts?.perPage)     p.set('perPage',     String(opts.perPage));
        const qs = p.toString() ? `?${p}` : '';
        return webFetch(`/admin/comments${qs}`, { headers: authHeaders() });
    },

    async adminModerateComment(id: string, req: ModerateCommentRequest): Promise<AdminCommentDto> {
        return webFetch(`/admin/comments/${id}`, {
            method: 'PATCH',
            headers: { 'Content-Type': 'application/json', ...authHeaders() },
            body: JSON.stringify(req),
        });
    },

    async adminDeleteComment(id: string): Promise<void> {
        const res = await fetch(`${webApiBase()}/admin/comments/${id}`, {
            method: 'DELETE',
            headers: authHeaders(),
        });
        if (!res.ok) throw new Error(`Delete failed: ${res.status}`);
    },

    // === БАЙКИ: ОТКЛИК ЧИТАТЕЛЯ ===

    async getTaleComments(taleId: string, newestFirst = false): Promise<CommentDto[]> {
        try {
            const qs = newestFirst ? '?sort=newest' : '';
            return await webFetch(`/tales/${taleId}/comments${qs}`);
        } catch {
            return [];
        }
    },

    async submitTaleComment(taleId: string, req: SubmitCommentRequest, sessionToken?: string | null): Promise<void> {
        const headers: Record<string, string> = { 'Content-Type': 'application/json' };
        if (sessionToken) headers['Authorization'] = `Bearer ${sessionToken}`;
        await webFetch(`/tales/${taleId}/comments`, {
            method: 'POST',
            headers,
            body: JSON.stringify(withLang(req)),
        });
    },

    /**
     * Назначить голос — 1, −1 или 0. Именно назначить, а не переключить:
     * удвоенный запрос не должен снимать то, что сам же поставил.
     */
    async setTaleVote(
        taleId: string,
        visitorToken: string,
        value: import('./types/api').TaleVote,
        sessionToken?: string | null,
    ): Promise<import('./types/api').TaleVoteResponse> {
        const headers: Record<string, string> = { 'Content-Type': 'application/json' };
        if (sessionToken) headers['Authorization'] = `Bearer ${sessionToken}`;
        return webFetch(`/tales/${taleId}/vote`, {
            method: 'POST',
            headers,
            body: JSON.stringify({ visitorToken, value }),
        });
    },

    /** Просмотр. Один на читателя в сутки — повтор сервер отбрасывает сам. */
    async recordTaleView(taleId: string, visitorToken: string): Promise<void> {
        try {
            await webFetch(`/tales/${taleId}/view`, {
                method: 'POST',
                headers: { 'Content-Type': 'application/json' },
                body: JSON.stringify({ visitorToken }),
            });
        } catch {
            // Счётчик — не содержимое страницы. Не сосчиталось — и ладно.
        }
    },

    async getTaleStats(taleId: string, visitorToken?: string | null): Promise<import('./types/api').TaleStats | null> {
        try {
            const qs = visitorToken ? `?visitorToken=${encodeURIComponent(visitorToken)}` : '';
            return await webFetch(`/tales/${taleId}/stats${qs}`);
        } catch {
            return null;
        }
    },

    async adminListTaleComments(opts?: {
        pending?: boolean;
        taleId?: string;
        sort?: 'newest' | 'oldest';
        page?: number;
        perPage?: number;
    }): Promise<import('./types/api').AdminTaleCommentsPage> {
        const p = new URLSearchParams();
        if (opts?.pending) p.set('pending', 'true');
        if (opts?.taleId) p.set('taleId', opts.taleId);
        if (opts?.sort) p.set('sort', opts.sort);
        if (opts?.page) p.set('page', String(opts.page));
        if (opts?.perPage) p.set('perPage', String(opts.perPage));
        const qs = p.toString() ? `?${p}` : '';
        return webFetch(`/admin/tales/comments${qs}`, { headers: authHeaders() });
    },

    async adminModerateTaleComment(id: string, req: ModerateCommentRequest): Promise<void> {
        const res = await fetch(`${webApiBase()}/admin/tales/comments/${id}`, {
            method: 'PATCH',
            headers: { 'Content-Type': 'application/json', ...authHeaders() },
            body: JSON.stringify(req),
        });
        if (!res.ok) throw new Error(`Moderate failed: ${res.status}`);
    },

    async adminDeleteTaleComment(id: string): Promise<void> {
        const res = await fetch(`${webApiBase()}/admin/tales/comments/${id}`, {
            method: 'DELETE',
            headers: authHeaders(),
        });
        if (!res.ok) throw new Error(`Delete failed: ${res.status}`);
    },

    /** Свод по всем байкам разом: просмотры, голоса, отклик. */
    async adminTaleStats(): Promise<import('./types/api').AdminTaleStat[]> {
        return webFetch('/admin/tales/stats', { headers: authHeaders() });
    },

    // === БАЙКИ: ПОСЛЕ ПОСЛЕДНЕЙ СТРОКИ ===

    /** Есть ли у дома письмо и канал. Не дозвонились — дверей нет, и это
     *  честнее, чем обещать письмо, которое не уйдёт.
     *
     *  Одно и то же для всех страниц и меняется только с настройками почты
     *  или канала, поэтому спрашивается раз в пять минут, а не на каждой
     *  байке: переход по полке иначе стоил бы лишнего запроса на страницу. */
    async getTaleDoors(lang?: string): Promise<import('./types/api').TaleDoors> {
        try {
            // Канал у каждого языка свой, поэтому и ответ запоминается по языку.
            const q = lang ? `?lang=${encodeURIComponent(lang)}` : '';
            return await dedupeRead(`tales:doors${q}`, 5 * 60_000, () =>
                webFetch<import('./types/api').TaleDoors>(`/tales/doors${q}`),
            );
        } catch {
            return { letters: false, telegram: null, telegramNotes: false };
        }
    },

    /** «Хочу продолжение». Назначается, а не переключается. */
    async setTaleSequelWish(
        taleId: string,
        req: import('./types/api').TaleSequelWishRequest,
        sessionToken?: string | null,
    ): Promise<import('./types/api').TaleSequelWishResponse> {
        const headers: Record<string, string> = { 'Content-Type': 'application/json' };
        if (sessionToken) headers['Authorization'] = `Bearer ${sessionToken}`;
        return webFetch(`/tales/${taleId}/sequel`, {
            method: 'POST',
            headers,
            body: JSON.stringify(req),
        });
    },

    /** Голосование, которое сейчас стоит на полке, или `null`. */
    async getTalePoll(visitorToken?: string | null): Promise<import('./types/api').TalePoll | null> {
        try {
            const qs = visitorToken ? `?visitorToken=${encodeURIComponent(visitorToken)}` : '';
            return await webFetch(`/tales/poll${qs}`);
        } catch {
            return null;
        }
    },

    async voteTalePoll(
        pollId: string,
        req: import('./types/api').TalePollVoteRequest,
        sessionToken?: string | null,
    ): Promise<import('./types/api').TalePollVoteResponse> {
        const headers: Record<string, string> = { 'Content-Type': 'application/json' };
        if (sessionToken) headers['Authorization'] = `Bearer ${sessionToken}`;
        return webFetch(`/tales/poll/${pollId}/vote`, {
            method: 'POST',
            headers,
            body: JSON.stringify(req),
        });
    },

    async adminTalePolls(): Promise<import('./types/api').AdminTalePoll[]> {
        return webFetch('/admin/tales/polls', { headers: authHeaders() });
    },

    async adminOpenTalePoll(figurineIds: string[]): Promise<void> {
        await webFetch('/admin/tales/polls', {
            method: 'POST',
            headers: { 'Content-Type': 'application/json', ...authHeaders() },
            body: JSON.stringify({ figurineIds }),
        });
    },

    async adminCloseTalePoll(pollId: string, winnerFigurineId: string): Promise<void> {
        await webFetch(`/admin/tales/polls/${pollId}/close`, {
            method: 'POST',
            headers: { 'Content-Type': 'application/json', ...authHeaders() },
            body: JSON.stringify({ winnerFigurineId }),
        });
    },

    async adminDeleteTalePoll(pollId: string): Promise<void> {
        await webFetch(`/admin/tales/polls/${pollId}`, {
            method: 'DELETE',
            headers: authHeaders(),
        });
    },

    /** Кто ждёт продолжения этой байки и дошло ли до него известие. */
    async adminTaleWaiting(taleId: string): Promise<import('./types/api').AdminSequelWish[]> {
        return webFetch(`/admin/tales/${taleId}/waiting`, { headers: authHeaders() });
    },

    /** Сколько писем и записок уйдёт, если выложить байку сейчас. */
    async adminTaleLettersForecast(taleId: string): Promise<import('./types/api').TaleLettersForecast> {
        return webFetch(`/admin/tales/${taleId}/letters`, { headers: authHeaders() });
    },

    /** Готовая обложка книги небылицы; `null` снимает её. */
    async adminSetTaleBookCover(taleId: string, url: string | null): Promise<void> {
        await webFetch(`/admin/tales/${taleId}/book-cover`, {
            method: 'POST',
            headers: { 'Content-Type': 'application/json', ...authHeaders() },
            body: JSON.stringify({ url }),
        });
    },

    /** Надписи на обложке книги; `null` снимает все. */
    async adminSetTaleBookCoverText(taleId: string, text: import('./types/api').BookCoverText | null): Promise<void> {
        await webFetch(`/admin/tales/${taleId}/book-cover-text`, {
            method: 'POST',
            headers: { 'Content-Type': 'application/json', ...authHeaders() },
            body: JSON.stringify({ text }),
        });
    },

    /** Какую байку продолжает эта; `null` — никакую. */
    async adminSetTaleSequel(taleId: string, of: string | null): Promise<void> {
        await webFetch(`/admin/tales/${taleId}/sequel`, {
            method: 'POST',
            headers: { 'Content-Type': 'application/json', ...authHeaders() },
            body: JSON.stringify({ of }),
        });
    },

    /** Сцена байки для читателя; `null` — сцены нет или она выключена. */
    async getTaleScene(taleId: string): Promise<import('./types/api').TaleSceneData | null> {
        return (await webFetch<import('./types/api').TaleSceneData | null>(`/tales/${taleId}/scene`)) ?? null;
    },

    /** Сцена байки для стола: и выключенная тоже. */
    async adminGetTaleScene(taleId: string): Promise<import('./types/api').TaleSceneData | null> {
        return (
            (await webFetch<import('./types/api').TaleSceneData | null>(`/admin/tales/${taleId}/scene`, {
                headers: authHeaders(),
            })) ?? null
        );
    },

    /** Записать сцену; сервер приводит её в порядок и возвращает как легла. */
    async adminPutTaleScene(
        taleId: string,
        scene: import('./types/api').TaleSceneData,
    ): Promise<import('./types/api').TaleSceneData> {
        return webFetch(`/admin/tales/${taleId}/scene`, {
            method: 'PUT',
            headers: { 'Content-Type': 'application/json', ...authHeaders() },
            body: JSON.stringify(scene),
        });
    },

    async adminDeleteTaleScene(taleId: string): Promise<void> {
        await webFetch(`/admin/tales/${taleId}/scene`, { method: 'DELETE', headers: authHeaders() });
    },

    // === IMPRESSIONS ("Book of Impressions") ===

    async submitImpression(req: SubmitImpressionRequest): Promise<void> {
        await webFetch('/impressions', {
            method: 'POST',
            headers: { 'Content-Type': 'application/json' },
            body: JSON.stringify(req),
        });
    },

    async getFeaturedImpressions(): Promise<ImpressionDto[]> {
        try {
            return await webFetch('/impressions/featured');
        } catch {
            return [];
        }
    },

    async adminListImpressions(opts?: { pending?: boolean; sort?: 'newest' | 'oldest'; page?: number; perPage?: number }): Promise<AdminImpressionsPage> {
        const p = new URLSearchParams();
        if (opts?.pending) p.set('pending', 'true');
        if (opts?.sort)    p.set('sort',    opts.sort);
        if (opts?.page)    p.set('page',    String(opts.page));
        if (opts?.perPage) p.set('perPage', String(opts.perPage));
        const qs = p.toString() ? `?${p}` : '';
        return webFetch(`/admin/impressions${qs}`, { headers: authHeaders() });
    },

    async adminModerateImpression(id: string, req: ModerateImpressionRequest): Promise<AdminImpressionDto> {
        return webFetch(`/admin/impressions/${id}`, {
            method: 'PATCH',
            headers: { 'Content-Type': 'application/json', ...authHeaders() },
            body: JSON.stringify(req),
        });
    },

    async adminDeleteImpression(id: string): Promise<void> {
        const res = await fetch(`${webApiBase()}/admin/impressions/${id}`, {
            method: 'DELETE',
            headers: authHeaders(),
        });
        if (!res.ok) throw new Error(`Delete failed: ${res.status}`);
    },

    // === SMTP SETTINGS ===

    async getSmtpSettings(): Promise<SmtpSettings> {
        return webFetch('/admin/settings/smtp', { headers: authHeaders() });
    },

    async saveSmtpSettings(s: SmtpSettings): Promise<SmtpSettings> {
        return webFetch('/admin/settings/smtp', {
            method: 'PUT',
            headers: { 'Content-Type': 'application/json', ...authHeaders() },
            body: JSON.stringify(s),
        });
    },

    // === CONTACT SETTINGS ===

    async getContactSettings(): Promise<ContactSettings> {
        return webFetch('/settings/contact');
    },

    async saveContactSettings(s: ContactSettings): Promise<ContactSettings> {
        return webFetch('/admin/settings/contact', {
            method: 'PUT',
            headers: { 'Content-Type': 'application/json', ...authHeaders() },
            body: JSON.stringify(s),
        });
    },

    // === WORKSHOP FEATURE (home page) ===

    async getProgrammeSettings(): Promise<ProgrammeSettings> {
        return webFetch('/settings/programme');
    },

    async saveProgrammeSettings(settings: ProgrammeSettings): Promise<ProgrammeSettings> {
        return webFetch('/admin/settings/programme', {
            method: 'PUT',
            headers: { 'Content-Type': 'application/json', ...authHeaders() },
            body: JSON.stringify(settings),
        });
    },

    // === THEME CONFIG ===

    async getThemeConfig(): Promise<ThemeConfig> {
        return webFetch('/settings/theme');
    },

    async saveThemeConfig(config: ThemeConfig): Promise<ThemeConfig> {
        return webFetch('/admin/settings/theme', {
            method: 'PUT',
            headers: { 'Content-Type': 'application/json', ...authHeaders() },
            body: JSON.stringify(config),
        });
    },

    // === HEADER DECOR ===

    async getHeaderDecor(): Promise<HeaderDecor> {
        return webFetch('/settings/header-decor');
    },

    async saveHeaderDecor(decor: HeaderDecor): Promise<HeaderDecor> {
        return webFetch('/admin/settings/header-decor', {
            method: 'PUT',
            headers: { 'Content-Type': 'application/json', ...authHeaders() },
            body: JSON.stringify(decor),
        });
    },

    // === HEADER PORTRAIT ===

    async getHeaderPortrait(): Promise<HeaderPortraitShown> {
        return webFetch('/settings/header-portrait');
    },

    async adminGetHeaderPortrait(): Promise<HeaderPortrait> {
        return webFetch('/admin/settings/header-portrait', { headers: authHeaders() });
    },

    async saveHeaderPortrait(body: HeaderPortrait): Promise<HeaderPortrait> {
        return webFetch('/admin/settings/header-portrait', {
            method: 'PUT',
            headers: { 'Content-Type': 'application/json', ...authHeaders() },
            body: JSON.stringify(body),
        });
    },

    // === MENU SEALS ===

    async getNavSeals(): Promise<NavSeals> {
        return webFetch('/settings/nav-seals');
    },

    async saveNavSeals(body: NavSeals): Promise<NavSeals> {
        return webFetch('/admin/settings/nav-seals', {
            method: 'PUT',
            headers: { 'Content-Type': 'application/json', ...authHeaders() },
            body: JSON.stringify(body),
        });
    },

    /** Загрузка картинки печати: сервер сам уменьшает её до двух размеров. */
    async adminUploadNavSeal(file: File): Promise<NavSealImage> {
        const form = new FormData();
        form.append('file', file);
        const res = await fetch(`${webApiBase()}/admin/nav-seals/art`, {
            method: 'POST',
            headers: authHeaders(),
            body: form,
        });
        if (!res.ok) throw new Error(`Upload failed: ${res.status}`);
        return res.json();
    },

    // === REEL THEME ===

    async getReelTheme(): Promise<ReelTheme> {
        return webFetch('/settings/reel-theme');
    },

    async saveReelTheme(config: ReelTheme): Promise<ReelTheme> {
        return webFetch('/admin/settings/reel-theme', {
            method: 'PUT',
            headers: { 'Content-Type': 'application/json', ...authHeaders() },
            body: JSON.stringify(config),
        });
    },

    async getReelThemePresets(): Promise<ReelThemePreset[]> {
        return webFetch('/admin/settings/reel-theme-presets', { headers: authHeaders() });
    },

    async saveReelThemePresets(presets: ReelThemePreset[]): Promise<ReelThemePreset[]> {
        return webFetch('/admin/settings/reel-theme-presets', {
            method: 'PUT',
            headers: { 'Content-Type': 'application/json', ...authHeaders() },
            body: JSON.stringify(presets),
        });
    },

    // === HOME LAYOUT CONFIG ===

    async getHomeLayout(): Promise<HomeLayoutConfig> {
        return webFetch('/settings/home-layout');
    },

    async saveHomeLayout(config: HomeLayoutConfig): Promise<HomeLayoutConfig> {
        return webFetch('/admin/settings/home-layout', {
            method: 'PUT',
            headers: { 'Content-Type': 'application/json', ...authHeaders() },
            body: JSON.stringify(config),
        });
    },

    async getHomeLayoutPresets(): Promise<HomeLayoutPreset[]> {
        return webFetch('/admin/settings/home-layout-presets', { headers: authHeaders() });
    },

    async saveHomeLayoutPresets(presets: HomeLayoutPreset[]): Promise<HomeLayoutPreset[]> {
        return webFetch('/admin/settings/home-layout-presets', {
            method: 'PUT',
            headers: { 'Content-Type': 'application/json', ...authHeaders() },
            body: JSON.stringify(presets),
        });
    },

    // === COPY OVERRIDES ===

    async getCopyOverrides(): Promise<CopyOverrides> {
        return webFetch('/settings/copy');
    },

    async saveCopyOverrides(overrides: CopyOverrides): Promise<CopyOverrides> {
        return webFetch('/admin/settings/copy', {
            method: 'PUT',
            headers: { 'Content-Type': 'application/json', ...authHeaders() },
            body: JSON.stringify(overrides),
        });
    },

    // === DISPLAY CONFIG PRESETS ===

    async getDisplayPresets(): Promise<DisplayConfigPreset[]> {
        return webFetch('/admin/settings/display-presets', { headers: authHeaders() });
    },

    async saveDisplayPresets(presets: DisplayConfigPreset[]): Promise<DisplayConfigPreset[]> {
        return webFetch('/admin/settings/display-presets', {
            method: 'PUT',
            headers: { 'Content-Type': 'application/json', ...authHeaders() },
            body: JSON.stringify(presets),
        });
    },

    // === CABINET GAZETTE ===

    async getGazetteHome(loadFetch?: typeof fetch): Promise<GazetteHome> {
        try {
            return await webFetch('/gazette/home', undefined, loadFetch);
        } catch {
            return { leaves: [], cuttings: [] };
        }
    },

    async getGazetteRoom(year?: number, loadFetch?: typeof fetch): Promise<GazetteRoom> {
        try {
            const q = year != null ? `?year=${year}` : '';
            return await webFetch(`/gazette/blotter${q}`, undefined, loadFetch);
        } catch {
            return {
                year: year ?? new Date().getFullYear(),
                years: [],
                leaves: [],
                cuttings: [],
            };
        }
    },

    async getGazetteForWork(figurineId: string, loadFetch?: typeof fetch): Promise<GazetteLeaf[]> {
        try {
            return await webFetch(`/gazette/for-work/${encodeURIComponent(figurineId)}`, undefined, loadFetch);
        } catch {
            return [];
        }
    },

    /**
     * The whole shelf of tall tales, in the order the keeper arranged it.
     *
     * Deliberately NOT swallowing its errors, unlike its neighbours above. The
     * shelf is prerendered, and a caught failure here is indistinguishable from
     * an empty shelf: the build then freezes "nothing has told its story yet"
     * into /tales.html AND `entries()` yields no slugs, so every /tales/<slug>
     * the (server-generated) sitemap advertises answers 404 until the next
     * deploy. That is exactly what shipped. A caller that can honestly carry on
     * without the shelf catches it itself.
     */
    /** Язык, который сайт предлагает по стране посетителя. Адрес разбирается на
     *  сервере по локальной базе; в ответ он не попадает и нигде не хранится. */
    async getSiteLocale(): Promise<SiteLocale> {
        return webFetch('/site/locale', { cache: 'no-store' });
    },

    /** Числа для шапки. `since` — метки «когда смотрел»; без метки новых не считается. */
    async getSectionCounts(
        since: { works?: string; gazette?: string; tales?: string } = {},
    ): Promise<SectionCounts> {
        const q = new URLSearchParams();
        if (since.works) q.set('worksSince', since.works);
        if (since.gazette) q.set('gazetteSince', since.gazette);
        if (since.tales) q.set('talesSince', since.tales);
        const qs = q.toString();
        return webFetch(`/site/counts${qs ? `?${qs}` : ''}`);
    },

    async getTales(loadFetch?: typeof fetch): Promise<GazetteLeaf[]> {
        return await webFetch('/tales', undefined, loadFetch);
    },

    /** Lay the shelf out top to bottom; position is the index in the array. */
    async adminReorderTales(ids: string[]): Promise<void> {
        await webFetch('/admin/gazette/tales/order', {
            method: 'POST',
            headers: { 'Content-Type': 'application/json', ...authHeaders() },
            body: JSON.stringify({ ids }),
        });
    },

    async getGazettePage(page = 1, perPage = 12, loadFetch?: typeof fetch): Promise<GazetteLeavesPage> {
        const q = new URLSearchParams({ page: String(page), perPage: String(perPage) });
        return webFetch(`/gazette?${q}`, undefined, loadFetch);
    },

    async getGazetteLeaf(slug: string, loadFetch?: typeof fetch): Promise<GazetteLeaf> {
        if (isGazetteReservedSlug(slug)) {
            throw new ApiError(404, 'not a leaf');
        }
        const leaf = await webFetch<GazetteLeaf>(`/gazette/${encodeURIComponent(slug)}`, undefined, loadFetch);
        if (typeof leaf?.titleEn !== 'string') {
            throw new ApiError(404, 'not a leaf');
        }
        return leaf;
    },

    async watchGazetteLeaf(
        slug: string,
        body: WatchGazetteLeafRequest,
        sessionToken?: string | null,
    ): Promise<GazetteWatchCreatedResponse> {
        const headers: Record<string, string> = { 'Content-Type': 'application/json' };
        if (sessionToken) headers.Authorization = `Bearer ${sessionToken}`;
        return webFetch(`/gazette/${encodeURIComponent(slug)}/watch`, {
            method: 'POST',
            headers,
            body: JSON.stringify(body),
        });
    },

    async getGazetteWatchByToken(token: string): Promise<GazetteWatchInfo | null> {
        try {
            return await webFetch(`/gazette/watch/${encodeURIComponent(token)}`);
        } catch (err) {
            if (isNotFoundError(err)) return null;
            throw err;
        }
    },

    async leaveGazetteWatchByToken(token: string): Promise<void> {
        await webFetch(`/gazette/watch/${encodeURIComponent(token)}`, { method: 'POST' });
    },

    async userGazetteWatches(sessionToken: string): Promise<GazetteWatchDto[]> {
        return webFetch('/profile/gazette-watches', {
            headers: { Authorization: `Bearer ${sessionToken}` },
        });
    },

    async adminListGazetteLeaves(opts?: {
        status?: string;
        kind?: string;
        page?: number;
        perPage?: number;
    }): Promise<GazetteLeavesPage> {
        const q = new URLSearchParams();
        if (opts?.status) q.set('status', opts.status);
        if (opts?.kind) q.set('kind', opts.kind);
        if (opts?.page) q.set('page', String(opts.page));
        if (opts?.perPage) q.set('perPage', String(opts.perPage));
        const qs = q.toString();
        return webFetch(`/admin/gazette${qs ? `?${qs}` : ''}`, { headers: authHeaders() });
    },

    async adminGetGazetteLeaf(id: string): Promise<GazetteLeaf> {
        return webFetch(`/admin/gazette/${id}`, { headers: authHeaders() });
    },

    async adminSaveGazetteLeaf(body: SaveGazetteLeafRequest, id?: string): Promise<GazetteLeaf> {
        return webFetch(id ? `/admin/gazette/${id}` : '/admin/gazette', {
            method: id ? 'PUT' : 'POST',
            headers: { 'Content-Type': 'application/json', ...authHeaders() },
            body: JSON.stringify(body),
        });
    },

    async adminDeleteGazetteLeaf(id: string): Promise<void> {
        await webFetch(`/admin/gazette/${id}`, { method: 'DELETE', headers: authHeaders() });
    },

    async adminListGazetteFeeds(): Promise<GazetteFeed[]> {
        return webFetch('/admin/gazette/feeds', { headers: authHeaders() });
    },

    async adminSaveGazetteFeed(body: SaveGazetteFeedRequest, id?: string): Promise<GazetteFeed> {
        return webFetch(id ? `/admin/gazette/feeds/${id}` : '/admin/gazette/feeds', {
            method: id ? 'PUT' : 'POST',
            headers: { 'Content-Type': 'application/json', ...authHeaders() },
            body: JSON.stringify(body),
        });
    },

    async adminDeleteGazetteFeed(id: string): Promise<void> {
        await webFetch(`/admin/gazette/feeds/${id}`, { method: 'DELETE', headers: authHeaders() });
    },

    async adminRefreshGazetteDesk(): Promise<GazetteRefreshReport> {
        return webFetch('/admin/gazette/feeds/refresh', {
            method: 'POST',
            headers: authHeaders(),
        });
    },

    async adminListGazetteCuttings(opts?: {
        bucket?: 'inbox' | 'table' | 'aside' | 'all';
        feedId?: string;
        dismissed?: boolean;
        page?: number;
        perPage?: number;
    }): Promise<GazetteCuttingsPage> {
        const q = new URLSearchParams();
        if (opts?.bucket) q.set('bucket', opts.bucket);
        if (opts?.feedId) q.set('feedId', opts.feedId);
        if (opts?.dismissed) q.set('dismissed', 'true');
        if (opts?.page) q.set('page', String(opts.page));
        if (opts?.perPage) q.set('perPage', String(opts.perPage));
        const qs = q.toString();
        return webFetch(`/admin/gazette/cuttings${qs ? `?${qs}` : ''}`, { headers: authHeaders() });
    },

    async adminDismissGazetteCutting(id: string): Promise<void> {
        await webFetch(`/admin/gazette/cuttings/${id}/dismiss`, {
            method: 'POST',
            headers: authHeaders(),
        });
    },

    async adminRestoreGazetteCutting(id: string): Promise<void> {
        await webFetch(`/admin/gazette/cuttings/${id}/restore`, {
            method: 'POST',
            headers: authHeaders(),
        });
    },

    async adminPinGazetteCutting(id: string, pin: boolean): Promise<void> {
        await webFetch(`/admin/gazette/cuttings/${id}/${pin ? 'pin' : 'unpin'}`, {
            method: 'POST',
            headers: authHeaders(),
        });
    },

    async adminPromoteGazetteCutting(id: string): Promise<GazetteLeaf> {
        return webFetch(`/admin/gazette/cuttings/${id}/promote`, {
            method: 'POST',
            headers: authHeaders(),
        });
    },

    // === СТУДИЯ ===
    //
    // Всё, кроме библиотеки, — под сессией: у склада есть владелец, и это
    // единственное, что отделяет его от склада дома.

    /** Ворота, настройки, свои рамки и ящик — одним ответом. */
    async getStudio(sessionToken: string): Promise<StudioState> {
        return webFetch('/studio', {
            headers: { Authorization: `Bearer ${sessionToken}` },
        });
    },

    /** Библиотека дома: детали, которые хозяин открыл людям. Без имени — из
     *  них собирают рамку, и увидеть их должен всякий, кто пришёл смотреть. */
    async getStudioLibrary(role?: string, loadFetch?: typeof fetch): Promise<BattleAssetRow[]> {
        const rows = await webFetch<BattleAssetRow[]>(
            `/studio/library${role ? `?role=${encodeURIComponent(role)}` : ''}`,
            undefined,
            loadFetch,
        );
        return (rows ?? []).map(webBattleAsset);
    },

    async createStudioFrame(
        sessionToken: string,
        body: SaveStudioFrameRequest,
    ): Promise<StudioFrame> {
        return webFetch('/studio/frames', {
            method: 'POST',
            headers: {
                Authorization: `Bearer ${sessionToken}`,
                'Content-Type': 'application/json',
            },
            body: JSON.stringify(body),
        });
    },

    async saveStudioFrame(
        sessionToken: string,
        id: string,
        body: SaveStudioFrameRequest,
    ): Promise<StudioFrame> {
        return webFetch(`/studio/frames/${id}`, {
            method: 'PUT',
            headers: {
                Authorization: `Bearer ${sessionToken}`,
                'Content-Type': 'application/json',
            },
            body: JSON.stringify(body),
        });
    },

    async deleteStudioFrame(sessionToken: string, id: string): Promise<void> {
        await webFetch(`/studio/frames/${id}`, {
            method: 'DELETE',
            headers: { Authorization: `Bearer ${sessionToken}` },
        });
    },

    /** Деталь в ящик. Тем же приёмом, что деталь рамы дома — WebP с альфой:
     *  обычная загрузка пишет JPEG-копии и залила бы бумагой ту самую дыру,
     *  ради которой деталь и вырезали. */
    async uploadStudioAsset(
        sessionToken: string,
        file: File,
        name: string,
        role: string,
    ): Promise<StudioAsset> {
        const form = new FormData();
        form.append('name', name);
        form.append('role', role);
        form.append('file', file);
        const res = await fetch(`${webApiBase()}/studio/assets`, {
            method: 'POST',
            headers: { Authorization: `Bearer ${sessionToken}` },
            body: form,
        });
        const text = await res.text();
        if (!res.ok) throw new ApiError(res.status, text);
        const row = JSON.parse(text) as StudioAsset;
        return { ...row, url: webPublicUrl(row.url) ?? row.url };
    },

    /**
     * Рамка одним пакетом: тело и все её картинки за один запрос.
     *
     * Не циклом загрузок: оборванный на пятнадцатой картинке цикл оставил бы
     * половину рамки на складе и никого, кто это уберёт. Сервер меняет ключи
     * `local:…` на адреса склада сам, поэтому склеивать тело из ответов
     * клиенту не приходится — и разъезжаться нечему.
     */
    async packageStudioFrame(
        sessionToken: string,
        input: {
            id?: string | null;
            name: string;
            body: BattleFrame;
            /** Файлы под своими ключами `local:…` — теми же, что в теле. */
            files: Map<string, Blob>;
            publish?: boolean;
            /** Язык, на котором человек работает: на нём с ним и заговорят,
             *  когда решение придёт — днём позже. */
            lang?: string;
        },
    ): Promise<StudioFrame> {
        const form = new FormData();
        if (input.id) form.append('id', input.id);
        form.append('name', input.name);
        form.append('body', JSON.stringify(input.body));
        form.append('publish', input.publish ? '1' : '0');
        form.append('lang', input.lang ?? 'ru');
        for (const [key, blob] of input.files) {
            form.append(key, blob, 'piece.webp');
        }
        const res = await fetch(`${webApiBase()}/studio/frames/package`, {
            method: 'POST',
            headers: { Authorization: `Bearer ${sessionToken}` },
            body: form,
        });
        const text = await res.text();
        if (!res.ok) throw new ApiError(res.status, text);
        return JSON.parse(text) as StudioFrame;
    },

    /** Принять соглашение автора. Спрашивается один раз, перед первой
     *  выкладкой, и записывается редакцией — не галочкой. */
    async acceptStudioAgreement(sessionToken: string): Promise<void> {
        await webFetch('/studio/agreement', {
            method: 'POST',
            headers: { Authorization: `Bearer ${sessionToken}` },
        });
    },

    async deleteStudioAsset(sessionToken: string, id: string): Promise<void> {
        await webFetch(`/studio/assets/${id}`, {
            method: 'DELETE',
            headers: { Authorization: `Bearer ${sessionToken}` },
        });
    },

    // ── Листы студии ────────────────────────────────────────────────────────

    async addStudioSheet(sessionToken: string, file: File, name: string): Promise<StudioSheet> {
        const form = new FormData();
        form.append('name', name);
        form.append('file', file);
        const res = await fetch(`${webApiBase()}/studio/sheets`, {
            method: 'POST',
            headers: { Authorization: `Bearer ${sessionToken}` },
            body: form,
        });
        const text = await res.text();
        if (!res.ok) throw new ApiError(res.status, text);
        const row = JSON.parse(text) as StudioSheet;
        return { ...row, url: webPublicUrl(row.url) ?? row.url };
    },

    async removeStudioSheet(sessionToken: string, id: string): Promise<void> {
        await webFetch(`/studio/sheets/${id}`, {
            method: 'DELETE',
            headers: { Authorization: `Bearer ${sessionToken}` },
        });
    },

    /** Предложить разрез. Ничего не пишет — перечитывать можно сколько угодно. */
    async sliceStudioSheet(
        sessionToken: string,
        id: string,
        settings?: BattleSliceSettings | null,
    ): Promise<BattleSheetCut> {
        // Настроек может не быть вовсе: первый разрез делается домашними, и
        // ответ приносит их с собой — крутить есть что только со второго раза.
        return webFetch(`/studio/sheets/${id}/slice`, {
            method: 'POST',
            headers: {
                Authorization: `Bearer ${sessionToken}`,
                'Content-Type': 'application/json',
            },
            body: JSON.stringify(settings ? { settings } : {}),
        });
    },

    async keepStudioCut(
        sessionToken: string,
        id: string,
        settings: BattleSliceSettings,
        picks: BattleAssetPick[],
    ): Promise<StudioAsset[]> {
        const rows = await webFetch<StudioAsset[]>(`/studio/sheets/${id}/cut`, {
            method: 'POST',
            headers: {
                Authorization: `Bearer ${sessionToken}`,
                'Content-Type': 'application/json',
            },
            body: JSON.stringify({ settings, picks }),
        });
        return (rows ?? []).map((r) => ({ ...r, url: webPublicUrl(r.url) ?? r.url }));
    },

    /** Один кусок в полный рост — для разделочной доски. */
    async studioSheetPart(
        sessionToken: string,
        id: string,
        settings: BattleSliceSettings,
        index: number,
    ): Promise<BattleSheetPartFull> {
        return webFetch(`/studio/sheets/${id}/part`, {
            method: 'POST',
            headers: {
                Authorization: `Bearer ${sessionToken}`,
                'Content-Type': 'application/json',
            },
            body: JSON.stringify({ settings, index }),
        });
    },

    async splitStudioAsset(
        sessionToken: string,
        id: string,
        rects: BattleSplitRect[],
    ): Promise<StudioAsset[]> {
        const rows = await webFetch<StudioAsset[]>(`/studio/assets/${id}/split`, {
            method: 'POST',
            headers: {
                Authorization: `Bearer ${sessionToken}`,
                'Content-Type': 'application/json',
            },
            body: JSON.stringify({ rects }),
        });
        return (rows ?? []).map((r) => ({ ...r, url: webPublicUrl(r.url) ?? r.url }));
    },

    async renameStudioAsset(
        sessionToken: string,
        id: string,
        name: string,
        role: string,
    ): Promise<void> {
        await webFetch(`/studio/assets/${id}/name`, {
            method: 'POST',
            headers: {
                Authorization: `Bearer ${sessionToken}`,
                'Content-Type': 'application/json',
            },
            body: JSON.stringify({ name, role }),
        });
    },

    // ── Сезон ───────────────────────────────────────────────────────────────

    /** Страница сезона. Токен необязателен: смотреть можно всякому. */
    async getStudioSeason(
        sessionToken?: string | null,
        number?: number,
        loadFetch?: typeof fetch,
    ): Promise<StudioSeasonPage> {
        return webFetch(
            number ? `/studio/season/${number}` : '/studio/season',
            sessionToken ? { headers: { Authorization: `Bearer ${sessionToken}` } } : undefined,
            loadFetch,
        );
    },

    async enterStudioSeason(sessionToken: string, frameId: string): Promise<void> {
        await webFetch('/studio/season/enter', {
            method: 'POST',
            headers: {
                Authorization: `Bearer ${sessionToken}`,
                'Content-Type': 'application/json',
            },
            body: JSON.stringify({ frameId }),
        });
    },

    async rateStudioEntry(sessionToken: string, id: string, value: number): Promise<void> {
        await webFetch(`/studio/entries/${id}/rate`, {
            method: 'POST',
            headers: {
                Authorization: `Bearer ${sessionToken}`,
                'Content-Type': 'application/json',
            },
            body: JSON.stringify({ value }),
        });
    },

    async reportStudioFrame(
        sessionToken: string | null,
        id: string,
        reason: string,
        note?: string,
    ): Promise<void> {
        await webFetch(`/studio/frames/${id}/report`, {
            method: 'POST',
            headers: {
                ...(sessionToken ? { Authorization: `Bearer ${sessionToken}` } : {}),
                'Content-Type': 'application/json',
            },
            body: JSON.stringify({ reason, note }),
        });
    },

    async adminStudioAdmissions(): Promise<StudioFrame[]> {
        return webFetch('/admin/studio/admissions', { headers: authHeaders() });
    },

    async adminApprovedStudioFrames(): Promise<StudioShown[]> {
        return webFetch('/admin/studio/frames/approved', { headers: authHeaders() });
    },

    async adminAdmitStudioFrame(id: string, word?: string): Promise<void> {
        await webFetch(`/admin/studio/frames/${id}/admit`, {
            method: 'POST',
            headers: { ...authHeaders(), 'Content-Type': 'application/json' },
            body: JSON.stringify({ word }),
        });
    },

    async adminDenyStudioFrame(id: string, word: string): Promise<void> {
        await webFetch(`/admin/studio/frames/${id}/deny`, {
            method: 'POST',
            headers: { ...authHeaders(), 'Content-Type': 'application/json' },
            body: JSON.stringify({ word }),
        });
    },

    /** Галерея. Без имени: это и есть страница, ради которой приходят. */
    async getStudioGallery(page = 0, loadFetch?: typeof fetch): Promise<StudioGallery> {
        return webFetch(`/studio/gallery?page=${page}`, undefined, loadFetch);
    },

    async getStudioAuthor(slug: string, loadFetch?: typeof fetch): Promise<StudioAuthor> {
        return webFetch(`/studio/authors/${encodeURIComponent(slug)}`, undefined, loadFetch);
    },

    // ── Свои движения ───────────────────────────────────────────────────────

    async getStudioMotions(sessionToken: string): Promise<StudioMotion[]> {
        return webFetch('/studio/motions', {
            headers: { Authorization: `Bearer ${sessionToken}` },
        });
    },

    /** Ящик целиком: стол правит его разом и сохраняет разом. */
    async saveStudioMotions(
        sessionToken: string,
        motions: Motion[],
        lang: string,
    ): Promise<StudioMotion[]> {
        return webFetch('/studio/motions', {
            method: 'POST',
            headers: {
                Authorization: `Bearer ${sessionToken}`,
                'Content-Type': 'application/json',
            },
            body: JSON.stringify({ motions, lang }),
        });
    },

    async showStudioMotion(sessionToken: string, id: string): Promise<void> {
        await webFetch(`/studio/motions/${id}/show`, {
            method: 'POST',
            headers: { Authorization: `Bearer ${sessionToken}` },
        });
    },

    async withdrawStudioMotion(sessionToken: string, id: string): Promise<void> {
        await webFetch(`/studio/motions/${id}/withdraw`, {
            method: 'POST',
            headers: { Authorization: `Bearer ${sessionToken}` },
        });
    },

    async adminStudioMotionQueue(): Promise<StudioMotionWaiting[]> {
        return webFetch('/admin/studio/motions', { headers: authHeaders() });
    },

    async adminDenyStudioMotion(id: string, word: string): Promise<void> {
        await webFetch(`/admin/studio/motions/${id}/deny`, {
            method: 'POST',
            headers: { ...authHeaders(), 'Content-Type': 'application/json' },
            body: JSON.stringify({ word }),
        });
    },

    async adminApproveStudioMotion(id: string): Promise<void> {
        await webFetch(`/admin/studio/motions/${id}/approve`, {
            method: 'POST',
            headers: authHeaders(),
        });
    },

    // ── Свои карты ──────────────────────────────────────────────────────────

    async getStudioCards(sessionToken: string): Promise<StudioCard[]> {
        return webFetch('/studio/cards', {
            headers: { Authorization: `Bearer ${sessionToken}` },
        });
    },

    /** Завести или сохранить. Домовые поля вырежет сервер: страница не забор. */
    async saveStudioCard(
        sessionToken: string,
        id: string | null,
        body: SaveBattleCardRequest,
        lang: string,
    ): Promise<StudioCard> {
        return webFetch(id ? `/studio/cards/${id}` : '/studio/cards', {
            method: id ? 'PUT' : 'POST',
            headers: {
                Authorization: `Bearer ${sessionToken}`,
                'Content-Type': 'application/json',
            },
            body: JSON.stringify({ body, lang }),
        });
    },

    async showStudioCard(sessionToken: string, id: string): Promise<void> {
        await webFetch(`/studio/cards/${id}/show`, {
            method: 'POST',
            headers: { Authorization: `Bearer ${sessionToken}` },
        });
    },

    async withdrawStudioCard(sessionToken: string, id: string): Promise<void> {
        await webFetch(`/studio/cards/${id}/withdraw`, {
            method: 'POST',
            headers: { Authorization: `Bearer ${sessionToken}` },
        });
    },

    async deleteStudioCard(sessionToken: string, id: string): Promise<void> {
        await webFetch(`/studio/cards/${id}`, {
            method: 'DELETE',
            headers: { Authorization: `Bearer ${sessionToken}` },
        });
    },

    /** Весы человека — та же функция, что у хозяина, за второй дверью. */
    async weighStudioCard(
        sessionToken: string,
        body: SaveBattleCardRequest,
    ): Promise<BattleWeigh> {
        return webFetch('/studio/cards/weigh', {
            method: 'POST',
            headers: {
                Authorization: `Bearer ${sessionToken}`,
                'Content-Type': 'application/json',
            },
            body: JSON.stringify(body),
        });
    },

    /** Очередь карт — одна: допуск у карт снят, решений у хозяина два. */
    // ── Свои роды ───────────────────────────────────────────────────────────

    async getStudioRaces(sessionToken: string): Promise<StudioRace[]> {
        return webFetch('/studio/races', {
            headers: { Authorization: `Bearer ${sessionToken}` },
        });
    },

    async saveStudioRace(
        sessionToken: string,
        id: string | null,
        body: SaveStudioRaceRequest,
    ): Promise<StudioRace> {
        return webFetch(id ? `/studio/races/${id}` : '/studio/races', {
            method: id ? 'PUT' : 'POST',
            headers: {
                Authorization: `Bearer ${sessionToken}`,
                'Content-Type': 'application/json',
            },
            body: JSON.stringify(body),
        });
    },

    async showStudioRace(sessionToken: string, id: string): Promise<void> {
        await webFetch(`/studio/races/${id}/show`, {
            method: 'POST',
            headers: { Authorization: `Bearer ${sessionToken}` },
        });
    },

    async withdrawStudioRace(sessionToken: string, id: string): Promise<void> {
        await webFetch(`/studio/races/${id}/withdraw`, {
            method: 'POST',
            headers: { Authorization: `Bearer ${sessionToken}` },
        });
    },

    async deleteStudioRace(sessionToken: string, id: string): Promise<void> {
        await webFetch(`/studio/races/${id}`, {
            method: 'DELETE',
            headers: { Authorization: `Bearer ${sessionToken}` },
        });
    },

    async adminStudioRaceQueue(): Promise<StudioRaceWaiting[]> {
        return webFetch('/admin/studio/races', { headers: authHeaders() });
    },

    async adminDenyStudioRace(id: string, word: string): Promise<void> {
        await webFetch(`/admin/studio/races/${id}/deny`, {
            method: 'POST',
            headers: { ...authHeaders(), 'Content-Type': 'application/json' },
            body: JSON.stringify({ word }),
        });
    },

    async adminApproveStudioRace(id: string, slug: string): Promise<BattleRace> {
        return webFetch(`/admin/studio/races/${id}/approve`, {
            method: 'POST',
            headers: { ...authHeaders(), 'Content-Type': 'application/json' },
            body: JSON.stringify({ slug }),
        });
    },

    async adminStudioCardQueue(): Promise<StudioCardWaiting[]> {
        return webFetch('/admin/studio/cards', { headers: authHeaders() });
    },

    async adminDenyStudioCard(id: string, word: string): Promise<void> {
        await webFetch(`/admin/studio/cards/${id}/deny`, {
            method: 'POST',
            headers: { ...authHeaders(), 'Content-Type': 'application/json' },
            body: JSON.stringify({ word }),
        });
    },

    async adminApproveStudioCard(
        id: string,
        add: ApproveStudioCardRequest,
    ): Promise<BattleCard> {
        return webFetch(`/admin/studio/cards/${id}/approve`, {
            method: 'POST',
            headers: { ...authHeaders(), 'Content-Type': 'application/json' },
            body: JSON.stringify(add),
        });
    },

    // ── Лавка авторов ───────────────────────────────────────────────────────

    /** Лавка. Без имени: на неё приходят смотреть. */
    async getStudioMarket(loadFetch?: typeof fetch): Promise<StudioListing[]> {
        return webFetch('/studio/market', undefined, loadFetch);
    },

    async getMyLicences(sessionToken: string): Promise<StudioLicence[]> {
        return webFetch('/studio/licences', {
            headers: { Authorization: `Bearer ${sessionToken}` },
        });
    },

    /** Выставить свою вещь: лицензию на раму или экземпляр карты. Одна дорога
     *  на оба вида — сделка у них одна. */
    async listThing(
        sessionToken: string,
        kind: 'license' | 'copy',
        subjectId: string,
        price: number,
        currency: string,
    ): Promise<void> {
        await webFetch('/studio/market/list', {
            method: 'POST',
            headers: {
                Authorization: `Bearer ${sessionToken}`,
                'Content-Type': 'application/json',
            },
            body: JSON.stringify({ kind, subjectId, price, currency }),
        });
    },

    // ── Молоток ─────────────────────────────────────────────────────────────

    /** Что сейчас на молотке. Без имени: смотреть торг приходят все. */
    async getAuctions(loadFetch?: typeof fetch): Promise<Auction[]> {
        return webFetch('/studio/auctions', undefined, loadFetch);
    },

    async startAuction(
        sessionToken: string,
        kind: 'license' | 'copy',
        subjectId: string,
        startPrice: number,
        currency: string,
        days?: number,
    ): Promise<void> {
        await webFetch('/studio/auctions', {
            method: 'POST',
            headers: {
                Authorization: `Bearer ${sessionToken}`,
                'Content-Type': 'application/json',
            },
            body: JSON.stringify({ kind, subjectId, startPrice, currency, days }),
        });
    },

    /** Поставить. Ставка ничего не списывает — платит победитель в момент
     *  удара молотком. */
    async placeBid(sessionToken: string, id: string, amount: number): Promise<void> {
        await webFetch(`/studio/auctions/${id}/bid`, {
            method: 'POST',
            headers: {
                Authorization: `Bearer ${sessionToken}`,
                'Content-Type': 'application/json',
            },
            body: JSON.stringify({ amount }),
        });
    },

    // ── Мена ────────────────────────────────────────────────────────────────

    async getTrades(sessionToken: string): Promise<Trade[]> {
        return webFetch('/studio/trades', {
            headers: { Authorization: `Bearer ${sessionToken}` },
        });
    },

    /** Предложить мену против объявления: вещь за вещь, без пыли. */
    async offerTrade(
        sessionToken: string,
        listingId: string,
        items: { kind: 'license' | 'copy'; subjectId: string }[],
    ): Promise<void> {
        await webFetch('/studio/trades', {
            method: 'POST',
            headers: {
                Authorization: `Bearer ${sessionToken}`,
                'Content-Type': 'application/json',
            },
            body: JSON.stringify({ listingId, items }),
        });
    },

    async acceptTrade(sessionToken: string, id: string): Promise<void> {
        await webFetch(`/studio/trades/${id}/accept`, {
            method: 'POST',
            headers: { Authorization: `Bearer ${sessionToken}` },
        });
    },

    /** Отказать или забрать назад — одна дорога: делают эти двое одно и то же. */
    async refuseTrade(sessionToken: string, id: string): Promise<void> {
        await webFetch(`/studio/trades/${id}/refuse`, {
            method: 'POST',
            headers: { Authorization: `Bearer ${sessionToken}` },
        });
    },

    async getMarketCopies(loadFetch?: typeof fetch): Promise<CopyListing[]> {
        return webFetch('/studio/market/copies', undefined, loadFetch);
    },

    async getMyCopies(sessionToken: string): Promise<MyCopy[]> {
        return webFetch('/studio/copies', {
            headers: { Authorization: `Bearer ${sessionToken}` },
        });
    },

    async withdrawListing(sessionToken: string, id: string): Promise<void> {
        await webFetch(`/studio/market/${id}/withdraw`, {
            method: 'POST',
            headers: { Authorization: `Bearer ${sessionToken}` },
        });
    },

    async buyListing(sessionToken: string, id: string): Promise<{ balance: number }> {
        return webFetch(`/studio/market/${id}/buy`, {
            method: 'POST',
            headers: { Authorization: `Bearer ${sessionToken}` },
        });
    },

    async adminStudioQueue(): Promise<StudioEntry[]> {
        return webFetch('/admin/studio/queue', { headers: authHeaders() });
    },

    async adminApproveStudioFrame(id: string, editionSize?: number | null): Promise<void> {
        await webFetch(`/admin/studio/frames/${id}/approve`, {
            method: 'POST',
            headers: { ...authHeaders(), 'Content-Type': 'application/json' },
            body: JSON.stringify({ editionSize }),
        });
    },

    async adminStrikeStudioFrame(id: string, word: string): Promise<void> {
        await webFetch(`/admin/studio/frames/${id}/strike`, {
            method: 'POST',
            headers: { ...authHeaders(), 'Content-Type': 'application/json' },
            body: JSON.stringify({ word }),
        });
    },

    async adminStudioReports(): Promise<StudioReport[]> {
        return webFetch('/admin/studio/reports', { headers: authHeaders() });
    },

    async adminCloseStudioReport(id: string): Promise<void> {
        await webFetch(`/admin/studio/reports/${id}/close`, {
            method: 'POST',
            headers: authHeaders(),
        });
    },

    async adminStudioWaiting(): Promise<StudioWaiting> {
        return webFetch('/admin/studio/waiting', { headers: authHeaders() });
    },

    async adminJudgeStudioSeason(): Promise<{ toKeeper: number }> {
        return webFetch('/admin/studio/season/judge', {
            method: 'POST',
            headers: { ...authHeaders(), 'Content-Type': 'application/json' },
            body: '{}',
        });
    },

    async adminSaveStudioSeason(theme?: string, themeNote?: string): Promise<StudioSeason> {
        return webFetch('/admin/studio/season', {
            method: 'POST',
            headers: { ...authHeaders(), 'Content-Type': 'application/json' },
            body: JSON.stringify({ theme, themeNote }),
        });
    },

    async adminGetStudioSettings(): Promise<StudioSettings> {
        return webFetch('/admin/studio/settings', { headers: authHeaders() });
    },

    async adminSaveStudioSettings(body: StudioSettings): Promise<StudioSettings> {
        return webFetch('/admin/studio/settings', {
            method: 'POST',
            headers: { ...authHeaders(), 'Content-Type': 'application/json' },
            body: JSON.stringify(body),
        });
    },

    // === СКРОМНЫЕ ЭПИЧЕСКИЕ БИТВЫ ===

    /** The whole shelf, in the order the keeper arranged it. Never paginated. */
    async getBattleCards(loadFetch?: typeof fetch): Promise<BattleCard[]> {
        try {
            return await webFetch('/battles/cards', undefined, loadFetch);
        } catch {
            // An empty room is a room with no cards in it yet, not a broken page.
            return [];
        }
    },

    /** Снаряжение этюдов (стены, башни, таран): не на полке, но сцене этюда
     *  нужны их картинки. */
    async getBattleEtudeCards(loadFetch?: typeof fetch): Promise<BattleCard[]> {
        try {
            return await webFetch('/battles/etude-cards', undefined, loadFetch);
        } catch {
            return [];
        }
    },

    async getBattleFrames(loadFetch?: typeof fetch): Promise<BattleFrames> {
        try {
            return await webFetch('/battles/frames', undefined, loadFetch);
        } catch {
            // The renderer falls back to its own five frames; see `frameFor`.
            return { frames: [] };
        }
    },

    /**
     * Свод движений: чем комната показывает удар, чару, выстрел и лечение.
     *
     * Пустой свод — не поломка, а обычное дело: сцена тогда играет умолчания
     * дома, то есть ровно то, что делала до движка. Поэтому и здесь отказ
     * сети — пустой список, а не исключение посреди хода.
     */
    async getBattleMotions(loadFetch?: typeof fetch): Promise<BattleMotions> {
        try {
            return await webFetch('/battles/motions', undefined, loadFetch);
        } catch {
            return { motions: [] };
        }
    },

    /** The race dictionary. Same for every visitor, so cached like the shelf. */
    async getBattleRaces(loadFetch?: typeof fetch): Promise<BattleRace[]> {
        try {
            return await webFetch('/battles/races', undefined, loadFetch);
        } catch {
            return [];
        }
    },

    // ── Кошелёк и владение ───────────────────────────────────────────────
    //
    // Всё под именем. Книга лежит на сервере ровно потому, что кошелёк в
    // localStorage — это бесконечные деньги.

    /**
     * Войти в комнату: дар первого входа и проявка.
     *
     * `seen` — работы, которые человек смотрел до того, как комната для него
     * открылась (`gotiga_viewed`). Сервер проверяет каждую по своей базе и
     * платит за неё однажды; прислать список можно сколько угодно раз.
     *
     * Не часть чтения полки намеренно: это движение пишет в книгу, а страница,
     * чтение которой печатает деньги, рано или поздно будет прочитана в цикле.
     */
    async enterBattleRoom(sessionToken: string, seen: string[]): Promise<BattleEnter> {
        return webFetch('/battles/enter', {
            method: 'POST',
            headers: { 'Content-Type': 'application/json', Authorization: `Bearer ${sessionToken}` },
            body: JSON.stringify({ seen }),
        });
    },

    /** Лист поручений. Только отчёт: платят те движения, которые и так
     *  случаются, а не чтение страницы. */
    async getBattleErrands(sessionToken: string): Promise<BattleErrand[]> {
        return webFetch('/battles/errands', {
            headers: { Authorization: `Bearer ${sessionToken}` },
        });
    },

    /** Баланс и владение одним запросом: полка рисуется целиком или мигает. */
    async getBattleMe(sessionToken: string): Promise<BattleMe> {
        return webFetch('/battles/me', {
            headers: { Authorization: `Bearer ${sessionToken}` },
        });
    },

    /** Стол гостя, с уже досчитанным заёмом: чем дом закрывает пустые места,
     *  решает сервер, а не страница. Второй реализации одного правила быть не
     *  должно — та, что в браузере, разошлась бы с той, по которой играют. */
    async getBattleDeck(sessionToken: string): Promise<BattleDeck> {
        return webFetch('/battles/deck', {
            headers: { Authorization: `Bearer ${sessionToken}` },
        });
    },

    /** Разложить стол целиком. Половина сохранённой расстановки — не
     *  расстановка, а состояние, в котором её застали. */
    async saveBattleDeck(
        sessionToken: string,
        body: SaveBattleDeckRequest,
    ): Promise<BattleDeck> {
        return webFetch('/battles/deck', {
            method: 'PUT',
            headers: {
                'Content-Type': 'application/json',
                Authorization: `Bearer ${sessionToken}`,
            },
            body: JSON.stringify(body),
        });
    },

    /**
     * Взять карту с полки.
     *
     * `expectedPrice` — цена, которую видел человек. Сервер её не берёт, а
     * сверяет со своей: карта могла подорожать, пока страница стояла открытой.
     */
    async buyBattleCard(
        sessionToken: string,
        body: BuyBattleCardRequest,
    ): Promise<BuyBattleCardResponse> {
        return webFetch('/battles/buy', {
            method: 'POST',
            headers: { 'Content-Type': 'application/json', Authorization: `Bearer ${sessionToken}` },
            body: JSON.stringify(body),
        });
    },

    /**
     * Поднять свой экземпляр на ступень.
     *
     * Ступень не называется: сервер читает уровень, который держит, и сам
     * решает, какая это ступень. Клиент, умеющий назвать ступень, умеет
     * назвать дешёвую.
     *
     * Уровень не трогает бой ни на очко (`TASKS-BATTLE-ENGINE.md` §1.6) —
     * это фольга и засечка, а не сила.
     */
    async raiseBattleCard(
        sessionToken: string,
        body: RaiseBattleCardRequest,
    ): Promise<RaiseBattleCardResponse> {
        return webFetch('/battles/raise', {
            method: 'POST',
            headers: { 'Content-Type': 'application/json', Authorization: `Bearer ${sessionToken}` },
            body: JSON.stringify(body),
        });
    },

    /** Карту посмотрели — пометка «новая» снимается. */
    async markBattleCardSeen(sessionToken: string, cardId: string): Promise<void> {
        await webFetch(`/battles/cards/${cardId}/seen`, {
            method: 'POST',
            headers: { Authorization: `Bearer ${sessionToken}` },
        });
    },

    /**
     * Внимание, за которое оседает пыль: сердечко, просмотренная работа,
     * прочитанная небылица. Однажды за каждую — ключ книги это и стережёт.
     *
     * Молчаливый: это маячок, а не просьба. Ошибку здесь показывать некому.
     */
    async grantBattleAttention(
        sessionToken: string,
        kind: 'seen' | 'read',
        id: string,
    ): Promise<BattleAttentionResponse | null> {
        try {
            return await webFetch('/battles/attention', {
                method: 'POST',
                headers: { 'Content-Type': 'application/json', Authorization: `Bearer ${sessionToken}` },
                body: JSON.stringify({ kind, id }),
            });
        } catch {
            return null;
        }
    },

    async adminGetBattleClock(): Promise<BattleClock> {
        return webFetch('/admin/battles/clock', { headers: authHeaders() });
    },

    async adminSaveBattleClock(clock: BattleClock): Promise<BattleClock> {
        return webFetch('/admin/battles/clock', {
            method: 'POST',
            headers: { 'Content-Type': 'application/json', ...authHeaders() },
            body: JSON.stringify(clock),
        });
    },

    async adminListBattleErrands(): Promise<AdminBattleErrand[]> {
        return webFetch('/admin/battles/errands', { headers: authHeaders() });
    },

    async adminSaveBattleErrand(req: SaveBattleErrandRequest): Promise<AdminBattleErrand> {
        return webFetch('/admin/battles/errands', {
            method: 'POST',
            headers: { 'Content-Type': 'application/json', ...authHeaders() },
            body: JSON.stringify(req),
        });
    },

    async adminDeleteBattleErrand(id: string): Promise<void> {
        await webFetch(`/admin/battles/errands/${id}`, {
            method: 'DELETE',
            headers: authHeaders(),
        });
    },

    async adminReorderBattleErrands(ids: string[]): Promise<void> {
        await webFetch('/admin/battles/errands/reorder', {
            method: 'POST',
            headers: { 'Content-Type': 'application/json', ...authHeaders() },
            body: JSON.stringify({ ids }),
        });
    },

    async adminGetBattleGift(): Promise<BattleWelcomeGift> {
        return webFetch('/admin/battles/gift', { headers: authHeaders() });
    },

    async adminSaveBattleGift(gift: BattleWelcomeGift): Promise<BattleWelcomeGift> {
        return webFetch('/admin/battles/gift', {
            method: 'POST',
            headers: { 'Content-Type': 'application/json', ...authHeaders() },
            body: JSON.stringify(gift),
        });
    },

    async adminGetBattleDustRates(): Promise<BattleDustRates> {
        return webFetch('/admin/battles/dust-rates', { headers: authHeaders() });
    },

    async adminSaveBattleDustRates(rates: BattleDustRates): Promise<BattleDustRates> {
        return webFetch('/admin/battles/dust-rates', {
            method: 'POST',
            headers: { 'Content-Type': 'application/json', ...authHeaders() },
            body: JSON.stringify(rates),
        });
    },

    // ── Испытания и партии ───────────────────────────────────────────────
    //
    // Клиент не знает ни одного правила боя: он показывает состояние и
    // отправляет обратно одно из присланных законных действий.

    /**
     * The shelf of studies. Visible without a name; playing needs one.
     *
     * With a token the server also marks which studies this guest has already
     * been paid for — the reward belongs to the study, not to the victory.
     */
    /** Гость боя: имя без почты и дверей, чтобы первый бой обучения шёл без
     *  формы входа. Годится только ручкам партий. */
    async startBattleGuest(): Promise<string> {
        const res = await webFetch<{ sessionToken: string }>('/auth/guest', { method: 'POST' });
        return res.sessionToken;
    },

    async getBattleChallenges(
        sessionToken?: string | null,
        loadFetch?: typeof fetch,
    ): Promise<BattleChallenge[]> {
        try {
            const init = sessionToken
                ? { headers: { Authorization: `Bearer ${sessionToken}` } }
                : undefined;
            return await webFetch('/battles/challenges', init, loadFetch);
        } catch {
            return [];
        }
    },

    /** Расстановка гостя на поле встречи, с досчитанным заёмом. */
    async getBattleLineup(sessionToken: string, challengeId: string): Promise<BattleLineup> {
        return webFetch(`/battles/challenges/${challengeId}/lineup`, {
            headers: { Authorization: `Bearer ${sessionToken}` },
        });
    },

    /** Сохранить расстановку целиком. Отвечает той же расстановкой с
     *  пересчитанным заёмом: какие временные карты и где встанут, решает
     *  сервер. */
    async saveBattleLineup(
        sessionToken: string,
        challengeId: string,
        body: SaveBattleDeckRequest,
    ): Promise<BattleLineup> {
        return webFetch(`/battles/challenges/${challengeId}/lineup`, {
            method: 'PUT',
            headers: {
                'Content-Type': 'application/json',
                Authorization: `Bearer ${sessionToken}`,
            },
            body: JSON.stringify(body),
        });
    },

    /** Begins a match — or continues the one this guest left going. */
    async beginBattleMatch(sessionToken: string, challengeId: string): Promise<BattleMatch> {
        return webFetch(`/battles/challenges/${challengeId}/begin`, {
            method: 'POST',
            headers: { Authorization: `Bearer ${sessionToken}` },
        });
    },

    /** Give the field: the open match ends as the keeper's, without a move. */
    async yieldBattleMatch(sessionToken: string, id: string): Promise<BattleMatch> {
        return webFetch(`/battles/matches/${id}/yield`, {
            method: 'POST',
            headers: { Authorization: `Bearer ${sessionToken}` },
        });
    },

    /**
     * Start this challenge from the first position. An open match is dropped,
     * not counted as a loss — they asked to play it again, they did not yield.
     */
    async restartBattleMatch(sessionToken: string, challengeId: string): Promise<BattleMatch> {
        return webFetch(`/battles/challenges/${challengeId}/restart`, {
            method: 'POST',
            headers: { Authorization: `Bearer ${sessionToken}` },
        });
    },

    // ── Забег ────────────────────────────────────────────────────────────

    async getBattleRoutes(): Promise<BattleRoute[]> {
        try {
            return await webFetch('/battles/routes');
        } catch {
            return [];
        }
    },

    // ── «Оборона работы» (§ 32) ──────────────────────────────────────────

    /** Работы режима, свои карты и уровни, открытое печатью, незаконченная
     *  партия. Без имени — работы и отряд гостя. Выключенный режим — пустой
     *  список работ. */
    async getDefenceHome(sessionToken?: string | null): Promise<DefenceHome> {
        const home = await webFetch<DefenceHome>('/battles/defence', {
            headers: sessionToken ? { Authorization: `Bearer ${sessionToken}` } : {},
        });
        // Картинки лежат на складе сервера (`/static/…`): браузеру нужен адрес.
        const images = Object.fromEntries(
            Object.entries(home.images).map(([k, v]) => [k, v ? (webPublicUrl(v) ?? v) : v]),
        );
        return { ...home, images };
    },

    /** Начать партию — или вернуть незаконченную. */
    async startDefenceRun(
        sessionToken: string,
        figurineId: string,
        cardIds: string[],
        hard: boolean,
        squadSize = 3,
        endless = false,
        condition: string | null = null,
    ): Promise<DefenceRun> {
        return runCall(sessionToken, '/battles/defence/runs', { figurineId, cardIds, hard, squadSize, endless, condition });
    },

    /** Команда между волнами; замена помощника — номером карты. */
    async defenceCommand(
        sessionToken: string,
        runId: string,
        command: DefenceCommand | null,
        replace: { slot: number; cardId: string } | null = null,
    ): Promise<DefenceRun> {
        return runCall(sessionToken, `/battles/defence/runs/${runId}/command`, { command, replace });
    },

    /** Конец волны: запись нажатий; сервер переигрывает её сам. */
    async finishDefenceWave(
        sessionToken: string,
        runId: string,
        wave: number,
        log: DefenceWaveLog,
        browser: { workHp: number; tick: number; won: boolean },
        page?: PageStats,
    ): Promise<DefenceRun> {
        // Номер волны: повтор уже записанной волны сервер не переигрывает.
        // `page` — кадры и отпечатки состояния, только когда у партии включён протокол боя.
        return runCall(sessionToken, `/battles/defence/runs/${runId}/wave`, page ? { wave, log, browser, page } : { wave, log, browser });
    },

    async abandonDefenceRun(sessionToken: string, runId: string): Promise<DefenceRun> {
        return runCall(sessionToken, `/battles/defence/runs/${runId}/abandon`, {});
    },

    // ── «Оборона работы» вместе (§ 32) ───────────────────────────────────

    /** Открытые совместные партии: ещё не начаты и ждут игроков. */
    async coopList(sessionToken: string): Promise<CoopRoomSummary[]> {
        return webFetch('/battles/defence/coop', { headers: { Authorization: `Bearer ${sessionToken}` } });
    },

    /** Создать партию; создатель садится первым и становится организатором. */
    async coopCreate(sessionToken: string, body: { figurineId: string; hard: boolean; cardId?: string | null; password?: string | null }): Promise<{ id: string; code: string }> {
        return runCall(sessionToken, '/battles/defence/coop', body);
    },

    /** Войти по номеру или коду приглашения. Пароль — в теле, не в адресе. */
    async coopJoin(sessionToken: string, key: string, body: { cardId?: string | null; password?: string | null }): Promise<{ id: string }> {
        return runCall(sessionToken, `/battles/defence/coop/${encodeURIComponent(key)}/join`, body);
    },

    /** Ещё одно место на этом экране (карта гостя, без награды); добавленных может быть два. */
    async coopLocal(sessionToken: string, roomId: string): Promise<{ ok: boolean }> {
        return runCall(sessionToken, `/battles/defence/coop/${roomId}/local`, {});
    },

    /** Убрать добавленное место этого экрана по его номеру (только в ожидании). */
    async coopLocalRemove(sessionToken: string, roomId: string, seat: number): Promise<{ ok: boolean }> {
        return runCall(sessionToken, `/battles/defence/coop/${roomId}/local/remove`, { seat });
    },

    /** Имя добавленного места этого экрана по его номеру (только в ожидании). */
    async coopLocalName(sessionToken: string, roomId: string, seat: number, name: string): Promise<{ ok: boolean }> {
        return runCall(sessionToken, `/battles/defence/coop/${roomId}/local/name`, { seat, name });
    },

    /** Сменить карту своего места или добавленного места этого экрана (`local` и его номер `seat`); `card` — слаг карты. */
    async coopCard(sessionToken: string, roomId: string, body: { card: string; local: boolean; seat?: number }): Promise<{ ok: boolean }> {
        return runCall(sessionToken, `/battles/defence/coop/${roomId}/card`, body);
    },

    /** Адрес соединения партии (`ws:` или `wss:`); ключ входа уходит первым сообщением, а не в адрес. */
    coopSocketUrl(roomId: string, watch = false): string {
        const base = webApiBase();
        const abs = base.startsWith('http') ? base : `${typeof location === 'undefined' ? '' : location.origin}${base}`;
        return `${abs.replace(/^http/, 'ws')}/battles/defence/coop/${roomId}/${watch ? 'watch' : 'ws'}`;
    },

    /** Незаконченный забег человека; null — его нет. */
    async getCurrentBattleRun(sessionToken: string): Promise<BattleRun | null> {
        return webFetch('/battles/runs/current', {
            headers: { Authorization: `Bearer ${sessionToken}` },
        });
    },

    /** Начинает забег — или возвращает тот, что оставлен незаконченным. */
    async startBattleRun(
        sessionToken: string,
        route: string,
        cardIds: string[] = [],
        daily = false,
    ): Promise<BattleRun> {
        return runCall(sessionToken, '/battles/runs', { route, cardIds, daily });
    },

    /** Потратить заряд лечения: полное здоровье названной карте. */
    async healBattleRunCard(sessionToken: string, runId: string, cardId: string): Promise<BattleRun> {
        return runCall(sessionToken, `/battles/runs/${runId}/heal`, { cardId });
    },

    /** Законченные партии забега: по ним открывается пересмотр. */
    async getBattleRunWaves(sessionToken: string, runId: string): Promise<RunWaveLog[]> {
        return webFetch(`/battles/runs/${runId}/waves`, {
            headers: { Authorization: `Bearer ${sessionToken}` },
        });
    },

    /** Пересмотр своей законченной партии до заданного действия. */
    async replayBattleMatch(sessionToken: string, matchId: string, upto: number): Promise<MatchReplay> {
        return webFetch(`/battles/matches/${matchId}/replay?upto=${upto}`, {
            headers: { Authorization: `Bearer ${sessionToken}` },
        });
    },

    /** Маршрут дня и общий счёт; null — режим выключен или маршрутов нет. */
    async getBattleDaily(sessionToken: string): Promise<BattleDaily | null> {
        return webFetch('/battles/daily', {
            headers: { Authorization: `Bearer ${sessionToken}` },
        });
    },

    /** Начинает волну — или возвращает открытую. `placements` пусто: сервер ставит сам. */
    async beginBattleRunWave(
        sessionToken: string,
        runId: string,
        placements: { cardId: string; x?: number; y?: number }[] = [],
    ): Promise<BattleMatch> {
        return runCall(sessionToken, `/battles/runs/${runId}/wave`, { placements });
    },

    /** Тренировка: проигранную волну играют снова, забег не меняется. */
    async practiceBattleRunWave(
        sessionToken: string,
        runId: string,
        placements: { cardId: string; x?: number; y?: number }[] = [],
    ): Promise<BattleMatch> {
        return runCall(sessionToken, `/battles/runs/${runId}/practice`, { placements });
    },

    async getBattleRun(sessionToken: string, runId: string): Promise<BattleRun> {
        return webFetch(`/battles/runs/${runId}`, {
            headers: { Authorization: `Bearer ${sessionToken}` },
        });
    },

    async abandonBattleRun(sessionToken: string, runId: string): Promise<BattleRun> {
        return runCall(sessionToken, `/battles/runs/${runId}/abandon`, {});
    },

    async pickBattleRunReward(sessionToken: string, runId: string, index: number): Promise<BattleRun> {
        return runCall(sessionToken, `/battles/runs/${runId}/reward`, { index });
    },

    /** `swaps` — сколько замен уже сделано: повтор того же запроса ничего не меняет. */
    async swapBattleRunCard(
        sessionToken: string,
        runId: string,
        cardId: string,
        swaps: number,
    ): Promise<BattleRun> {
        return runCall(sessionToken, `/battles/runs/${runId}/swap`, { cardId, swaps });
    },

    async takeBattleRunTrophy(sessionToken: string, runId: string, cardId: string): Promise<BattleRun> {
        return runCall(sessionToken, `/battles/runs/${runId}/trophy`, { cardId });
    },

    async getBattleMatch(sessionToken: string, id: string): Promise<BattleMatch> {
        return webFetch(`/battles/matches/${id}`, {
            headers: { Authorization: `Bearer ${sessionToken}` },
        });
    },

    /** Автобой: один ход за игрока делает бот сервера (только волны забега). */
    async autoActInBattleMatch(sessionToken: string, id: string, seq: number): Promise<BattleMatch> {
        return webFetch(`/battles/matches/${id}/auto`, {
            method: 'POST',
            headers: {
                'Content-Type': 'application/json',
                Authorization: `Bearer ${sessionToken}`,
            },
            body: JSON.stringify({ seq }),
        });
    },

    /**
     * One move, and the keeper's answer with it.
     *
     * `seq` is what makes a double click harmless: the server answers a repeat
     * with the same board instead of playing the move twice.
     */
    async actInBattleMatch(
        sessionToken: string,
        id: string,
        seq: number,
        action: BattleAction,
    ): Promise<BattleMatch> {
        return webFetch(`/battles/matches/${id}/act`, {
            method: 'POST',
            headers: {
                'Content-Type': 'application/json',
                Authorization: `Bearer ${sessionToken}`,
            },
            body: JSON.stringify({ seq, action }),
        });
    },

    /**
     * «Если сделать это и на этом закончить ход — чем ответит хранитель».
     *
     * Ничего не пишет и ничего не двигает: партия, посчитанная на ветку вперёд
     * и выброшенная. `seq` спрашивается не ради защиты от повтора — повторять
     * нечего, — а чтобы не отвечать про доску, которой уже нет.
     */
    async foreseeBattleMatch(
        sessionToken: string,
        id: string,
        seq: number,
        action: BattleAction,
    ): Promise<Foresight> {
        return webFetch(`/battles/matches/${id}/foresee`, {
            method: 'POST',
            headers: {
                'Content-Type': 'application/json',
                Authorization: `Bearer ${sessionToken}`,
            },
            body: JSON.stringify({ seq, action }),
        });
    },

    /**
     * One step at the bench, or the whole thing played out.
     *
     * Writes nothing: the arrangement and the journal travel with the request.
     */
    async adminBenchBattle(body: BenchRequest): Promise<Bench> {
        return webFetch('/admin/battles/bench', {
            method: 'POST',
            headers: { 'Content-Type': 'application/json', ...authHeaders() },
            body: JSON.stringify(body),
        });
    },

    /** Сыгранные партии и сводка по ним. */
    async adminReadBattleMatches(): Promise<BattleMatches> {
        return webFetch('/admin/battles/matches', { headers: authHeaders() });
    },

    /** Пересмотр записанной партии до заданной ступени. */
    async adminReplayBattleMatch(id: string, upto: number): Promise<MatchReplay> {
        return webFetch(`/admin/battles/matches/${id}/replay?upto=${upto}`, {
            headers: authHeaders(),
        });
    },

    async adminListBattleChallenges(): Promise<BattleChallenge[]> {
        return webFetch('/admin/battles/challenges', { headers: authHeaders() });
    },

    async adminSaveBattleChallenge(
        body: SaveBattleChallengeRequest,
        id?: string,
    ): Promise<BattleChallenge> {
        return webFetch(id ? `/admin/battles/challenges/${id}` : '/admin/battles/challenges', {
            method: id ? 'PUT' : 'POST',
            headers: { 'Content-Type': 'application/json', ...authHeaders() },
            body: JSON.stringify(body),
        });
    },

    /** Порядок полки этюдов. Тот же приём, что и у полки карт: список целиком,
     *  а не «подвинь одно» — половина порядка порядком не является. */
    /** Что у гостя сейчас: монеты, карты, записки — ровно то, что видит он сам.
     *  Второго разбора нет намеренно: проверять игру надо по тому, что видит
     *  человек, а не по отчёту, который может с ним разойтись. */
    async adminReadBattleGuest(userId: string): Promise<BattleMe> {
        return webFetch(`/admin/battles/guest/${userId}`, { headers: authHeaders() });
    },

    /** Выдать карты гостю напрямую, минуя покупку. Кошелька не касается. */
    async adminGiveBattleCards(
        body: GiveBattleCardsRequest,
    ): Promise<GiveBattleCardsResponse> {
        return webFetch('/admin/battles/cards/give', {
            method: 'POST',
            headers: { 'Content-Type': 'application/json', ...authHeaders() },
            body: JSON.stringify(body),
        });
    },

    /** Забрать карты обратно — единственный способ проверить пустое собрание
     *  и временные карты, которые его закрывают. */
    async adminRevokeBattleCards(
        body: RevokeBattleCardsRequest,
    ): Promise<GiveBattleCardsResponse> {
        return webFetch('/admin/battles/cards/revoke', {
            method: 'POST',
            headers: { 'Content-Type': 'application/json', ...authHeaders() },
            body: JSON.stringify(body),
        });
    },

    /** Из рук хранителя — одному гостю, за настоящее. Единственный способ, каким
     *  в доме появляется корм: он не оседает сам, как пыль. */
    async adminGrantBattleCoin(
        body: GrantBattleCoinRequest,
    ): Promise<GrantBattleCoinResponse> {
        return webFetch('/admin/battles/grant', {
            method: 'POST',
            headers: { 'Content-Type': 'application/json', ...authHeaders() },
            body: JSON.stringify(body),
        });
    },

    async adminReorderBattleChallenges(ids: string[]): Promise<void> {
        await webFetch('/admin/battles/challenges/reorder', {
            method: 'POST',
            headers: { 'Content-Type': 'application/json', ...authHeaders() },
            body: JSON.stringify({ ids }),
        });
    },

    async adminDeleteBattleChallenge(id: string): Promise<void> {
        await webFetch(`/admin/battles/challenges/${id}`, {
            method: 'DELETE',
            headers: authHeaders(),
        });
    },

    /**
     * The scales, on a card that has not been saved.
     *
     * Called as the keeper types. The formula lives on the server and only
     * there — a second copy in the browser would drift, and the drift would be
     * noticed by a player rather than by a test.
     */
    async adminWeighBattleCard(body: SaveBattleCardRequest): Promise<BattleWeigh> {
        return webFetch('/admin/battles/weigh', {
            method: 'POST',
            headers: { 'Content-Type': 'application/json', ...authHeaders() },
            body: JSON.stringify(body),
        });
    },

    /**
     * The keyword dictionary. Public like the races: a reader who meets "Шипы 3"
     * on a card should be able to find out what Шипы means without an account.
     */
    async getBattleKeywords(loadFetch?: typeof fetch): Promise<BattleKeyword[]> {
        try {
            return await webFetch('/battles/keywords', undefined, loadFetch);
        } catch {
            return [];
        }
    },

    async adminSaveBattleKeyword(
        body: SaveBattleKeywordRequest,
        id?: string,
    ): Promise<BattleKeyword> {
        return webFetch(id ? `/admin/battles/keywords/${id}` : '/admin/battles/keywords', {
            method: id ? 'PUT' : 'POST',
            headers: { 'Content-Type': 'application/json', ...authHeaders() },
            body: JSON.stringify(body),
        });
    },

    /** Removes the wording, never the cards that named it. */
    async adminDeleteBattleKeyword(id: string): Promise<void> {
        await webFetch(`/admin/battles/keywords/${id}`, {
            method: 'DELETE',
            headers: authHeaders(),
        });
    },

    async adminSaveBattleRace(body: SaveBattleRaceRequest, id?: string): Promise<BattleRace> {
        return webFetch(id ? `/admin/battles/races/${id}` : '/admin/battles/races', {
            method: id ? 'PUT' : 'POST',
            headers: { 'Content-Type': 'application/json', ...authHeaders() },
            body: JSON.stringify(body),
        });
    },

    /** Removes the dictionary entry, never the cards that wore it. */
    async adminDeleteBattleRace(id: string): Promise<void> {
        await webFetch(`/admin/battles/races/${id}`, { method: 'DELETE', headers: authHeaders() });
    },

    /** Ставит расу нескольким картам разом; `raceId: null` — снимает. */
    async adminSetBattleCardsRace(cardIds: string[], raceId: string | null): Promise<{ changed: number }> {
        return webFetch('/admin/battles/cards/race', {
            method: 'POST',
            headers: { 'Content-Type': 'application/json', ...authHeaders() },
            body: JSON.stringify({ cardIds, raceId }),
        });
    },

    /** Порядок рас; место — индекс в `ids`. */
    async adminReorderBattleRaces(ids: string[]): Promise<void> {
        await webFetch('/admin/battles/races/order', {
            method: 'POST',
            headers: { 'Content-Type': 'application/json', ...authHeaders() },
            body: JSON.stringify({ ids }),
        });
    },

    async adminListBattleCards(): Promise<BattleCard[]> {
        return webFetch('/admin/battles/cards', { headers: authHeaders() });
    },

    async adminSaveBattleCard(body: SaveBattleCardRequest, id?: string): Promise<BattleCard> {
        return webFetch(id ? `/admin/battles/cards/${id}` : '/admin/battles/cards', {
            method: id ? 'PUT' : 'POST',
            headers: { 'Content-Type': 'application/json', ...authHeaders() },
            body: JSON.stringify(body),
        });
    },

    async adminDeleteBattleCard(id: string): Promise<void> {
        await webFetch(`/admin/battles/cards/${id}`, { method: 'DELETE', headers: authHeaders() });
    },

    /** Rewrite the whole shelf; position is the index in `ids`. */
    async adminReorderBattleCards(ids: string[]): Promise<void> {
        await webFetch('/admin/battles/cards/order', {
            method: 'POST',
            headers: { 'Content-Type': 'application/json', ...authHeaders() },
            body: JSON.stringify({ ids }),
        });
    },

    /**
     * Upload one card-frame picture, transparency intact.
     *
     * Not `importMediaWithVariants`: that writes four JPEG renditions, and a
     * JPEG of a cut-out frame is a rectangle of white where the card should
     * show through. Returns the picture's own size so the desk can set the
     * card's ratio from it, and whether it has a hole in it at all.
     */
    // === ASSETS ===
    // The store of frame parts, and the sheets they were cut from.

    async adminListBattleAssetSheets(): Promise<BattleAssetSheet[]> {
        const rows = await webFetch<BattleAssetSheet[]>('/admin/battles/assets/sheets', {
            headers: authHeaders(),
        });
        return (rows ?? []).map(webBattleAssetSheet);
    },

    /**
     * Put a sheet of parts away whole.
     *
     * Not `importMediaWithVariants`, and not even a re-encode: a sheet is kept
     * in the bytes it arrived in. A JPEG rendition of a sheet with an alpha
     * channel would throw away the very thing the cut reads.
     */
    async adminAddBattleAssetSheet(file: File, name?: string): Promise<BattleAssetSheet> {
        const form = new FormData();
        form.append('file', file);
        if (name?.trim()) form.append('name', name.trim());
        const res = await fetch(`${webApiBase()}/admin/battles/assets/sheets`, {
            method: 'POST',
            headers: authHeaders(),
            body: form,
        });
        if (!res.ok) throw new ApiError(res.status, await res.text().catch(() => ''));
        return webBattleAssetSheet(await res.json());
    },

    async adminRenameBattleAssetSheet(id: string, name: string): Promise<BattleAssetSheet> {
        return webBattleAssetSheet(
            await webFetch<BattleAssetSheet>(`/admin/battles/assets/sheets/${id}`, {
                method: 'PUT',
                headers: { 'Content-Type': 'application/json', ...authHeaders() },
                body: JSON.stringify({ name }),
            }),
        );
    },

    /** Clears the sheet away; its parts stay, loose. A frame may be wearing one. */
    async adminDeleteBattleAssetSheet(id: string): Promise<void> {
        await webFetch(`/admin/battles/assets/sheets/${id}`, {
            method: 'DELETE',
            headers: authHeaders(),
        });
    },

    /**
     * Ask what a cut would produce. Writes nothing — the previews come back as
     * `data:` pictures, so re-cutting a sheet twenty times leaves no files
     * behind. The reply carries the settings it actually used.
     */
    async adminSliceBattleAssetSheet(
        id: string,
        settings?: Partial<BattleSliceSettings>,
    ): Promise<BattleSheetCut> {
        return webFetch(`/admin/battles/assets/sheets/${id}/slice`, {
            method: 'POST',
            headers: { 'Content-Type': 'application/json', ...authHeaders() },
            body: JSON.stringify({ settings: settings ?? {} }),
        });
    },

    /**
     * Take the chosen parts off for keeps. The settings come back with the
     * picks because a part's number only means the same thing under the same
     * settings — the server checks each pick's shape before saving it.
     */
    async adminCutBattleAssetSheet(
        id: string,
        settings: BattleSliceSettings,
        picks: BattleAssetPick[],
    ): Promise<BattleAsset[]> {
        const rows = await webFetch<BattleAsset[]>(`/admin/battles/assets/sheets/${id}/cut`, {
            method: 'POST',
            headers: { 'Content-Type': 'application/json', ...authHeaders() },
            body: JSON.stringify({ settings, picks }),
        });
        return (rows ?? []).map(webBattleAsset);
    },

    /**
     * One part of a proposed cut at full size, to draw rectangles on.
     *
     * Separate from the proposal because a preview small enough to send eighty
     * of at once is too small to aim at, and a proposal big enough to aim at
     * would be a download. Fetched for the one piece being worked on.
     */
    async adminBattleSheetPart(
        sheetId: string,
        settings: BattleSliceSettings,
        index: number,
    ): Promise<BattleSheetPartFull> {
        return webFetch(`/admin/battles/assets/sheets/${sheetId}/part`, {
            method: 'POST',
            headers: { 'Content-Type': 'application/json', ...authHeaders() },
            body: JSON.stringify({ settings, index }),
        });
    },

    /** Take hand-drawn rectangles off a part already in the store. The part
     *  itself stays where it is. */
    async adminSplitBattleAsset(id: string, rects: BattleSplitRect[]): Promise<BattleAsset[]> {
        const rows = await webFetch<BattleAsset[]>(`/admin/battles/assets/${id}/split`, {
            method: 'POST',
            headers: { 'Content-Type': 'application/json', ...authHeaders() },
            body: JSON.stringify({ rects }),
        });
        return (rows ?? []).map(webBattleAsset);
    },

    /** `sheetId: 'loose'` asks for the parts that stand under no sheet — its
     *  own question, not an absent filter. */
    async adminListBattleAssets(opts?: {
        sheetId?: string;
        role?: BattleAssetRole;
        q?: string;
    }): Promise<BattleAsset[]> {
        const params = new URLSearchParams();
        if (opts?.sheetId) params.set('sheetId', opts.sheetId);
        if (opts?.role) params.set('role', opts.role);
        if (opts?.q?.trim()) params.set('q', opts.q.trim());
        const query = params.toString();
        const rows = await webFetch<BattleAsset[]>(
            `/admin/battles/assets${query ? `?${query}` : ''}`,
            { headers: authHeaders() },
        );
        return (rows ?? []).map(webBattleAsset);
    },

    /** A part that arrived on its own, with no sheet behind it. */
    async adminAddBattleAsset(
        file: File,
        name?: string,
        role?: BattleAssetRole,
    ): Promise<BattleAsset> {
        const form = new FormData();
        form.append('file', file);
        if (name?.trim()) form.append('name', name.trim());
        if (role) form.append('role', role);
        const res = await fetch(`${webApiBase()}/admin/battles/assets`, {
            method: 'POST',
            headers: authHeaders(),
            body: form,
        });
        if (!res.ok) throw new ApiError(res.status, await res.text().catch(() => ''));
        return webBattleAsset(await res.json());
    },

    /** Every field is optional: the desk edits one thing at a time. Passing
     *  `sheetId: null` makes the part loose; leaving it out moves nothing. */
    async adminSaveBattleAsset(
        id: string,
        body: { name?: string; role?: BattleAssetRole; sheetId?: string | null; public?: boolean },
    ): Promise<BattleAsset> {
        return webBattleAsset(
            await webFetch<BattleAsset>(`/admin/battles/assets/${id}`, {
                method: 'PUT',
                headers: { 'Content-Type': 'application/json', ...authHeaders() },
                body: JSON.stringify(body),
            }),
        );
    },

    async adminDeleteBattleAsset(id: string): Promise<void> {
        await webFetch(`/admin/battles/assets/${id}`, {
            method: 'DELETE',
            headers: authHeaders(),
        });
    },

    /** Rewrite the order; position is the index in `ids`. */
    async adminReorderBattleAssets(ids: string[]): Promise<void> {
        await webFetch('/admin/battles/assets/order', {
            method: 'POST',
            headers: { 'Content-Type': 'application/json', ...authHeaders() },
            body: JSON.stringify({ ids }),
        });
    },

    // ── Стол маршрутов ───────────────────────────────────────────────────

    async adminListBattleRoutes(): Promise<AdminRoute[]> {
        return webFetch('/admin/battles/routes', { headers: authHeaders() });
    },

    /** Сохраняет маршрут целиком — со всеми волнами. */
    async adminSaveBattleRoute(route: AdminRoute): Promise<AdminRoute> {
        return webFetch('/admin/battles/routes', {
            method: 'POST',
            headers: { 'Content-Type': 'application/json', ...authHeaders() },
            body: JSON.stringify(route),
        });
    },

    async adminDeleteBattleRoute(id: string): Promise<void> {
        await webFetch(`/admin/battles/routes/${id}`, { method: 'DELETE', headers: authHeaders() });
    },

    /** Проба маршрута ботами по трём ступеням отрядов — в фоне. */
    async adminStartRouteProbe(id: string): Promise<{ id: string }> {
        return webFetch(`/admin/battles/routes/${id}/probe`, { method: 'POST', headers: authHeaders() });
    },

    async adminReadRouteProbe(id: string): Promise<RouteProbeState> {
        return webFetch(`/admin/battles/route-probe/${id}`, { headers: authHeaders() });
    },

    // ── «Оборона работы»: админка (§ 32) ─────────────────────────────────

    async adminGetDefenceSettings(): Promise<DefenceSettings> {
        return webFetch('/admin/battles/defence/settings', { headers: authHeaders() });
    },

    async adminSaveDefenceSettings(settings: DefenceSettings): Promise<DefenceSettings> {
        return webFetch('/admin/battles/defence/settings', {
            method: 'POST',
            headers: { 'Content-Type': 'application/json', ...authHeaders() },
            body: JSON.stringify(settings),
        });
    },

    async adminListDefenceWorks(): Promise<AdminDefenceWork[]> {
        return webFetch('/admin/battles/defence/works', { headers: authHeaders() });
    },

    async adminSaveDefenceWork(work: {
        figurineId: string;
        enabled: boolean;
        health: number;
        armor: number;
        material: string;
    }): Promise<AdminDefenceWork[]> {
        return webFetch('/admin/battles/defence/works', {
            method: 'POST',
            headers: { 'Content-Type': 'application/json', ...authHeaders() },
            body: JSON.stringify(work),
        });
    },

    /** Проба ботом: средний отряд проходит волны без человека по зёрнам. */
    async adminDefenceProbe(req: { figurineId?: string; hard: boolean; level: number; seeds: number; squadSize?: number; balance?: BalanceNumbers; waves?: Group[][] }): Promise<DefenceProbe> {
        return webFetch('/admin/battles/defence/probe', {
            method: 'POST',
            headers: { 'Content-Type': 'application/json', ...authHeaders() },
            body: JSON.stringify(req),
        });
    },

    /** Протокол боя: партии с записями и итогом последней проверки. */
    async adminDefenceProtocolRuns(): Promise<ProtocolRun[]> {
        return webFetch('/admin/battles/defence/protocol/runs', { headers: authHeaders() });
    },

    /** Проверить партию заново и вернуть находки. */
    async adminDefenceProtocolReport(id: string): Promise<ProtocolReport> {
        return webFetch(`/admin/battles/defence/protocol/runs/${encodeURIComponent(id)}/report`, { headers: authHeaders() });
    },

    /** Записи партии постранично: по волне, виду и шагам. */
    async adminDefenceProtocolRecords(id: string, q: ProtocolRecordsQuery = {}): Promise<ProtocolRecords> {
        const params = new URLSearchParams();
        for (const [k, v] of Object.entries(q)) if (v !== undefined && v !== null && v !== '') params.set(k, String(v));
        const qs = params.toString() ? `?${params}` : '';
        return webFetch(`/admin/battles/defence/protocol/runs/${encodeURIComponent(id)}/records${qs}`, { headers: authHeaders() });
    },

    /** Записи партии одним файлом NDJSON (`defence-audit check` читает его же). */
    async adminDefenceProtocolExport(id: string): Promise<Blob> {
        const res = await fetch(`${webApiBase()}/admin/battles/defence/protocol/runs/${encodeURIComponent(id)}/export`, { headers: authHeaders() });
        if (!res.ok) throw new ApiError(res.status, await res.text());
        return res.blob();
    },

    /** Пакетный прогон бота с протоколом: сводка по партиям и улучшениям. */
    async adminDefenceProtocolBatch(req: { games: number; from: number }): Promise<BatchSummary> {
        return webFetch('/admin/battles/defence/protocol/batch', {
            method: 'POST',
            headers: { 'Content-Type': 'application/json', ...authHeaders() },
            body: JSON.stringify(req),
        });
    },

    /** Одна партия бота с разбором: показать отчёт, не играя самому. */
    async adminDefenceProtocolBotRun(game: number): Promise<ProtocolReport> {
        return webFetch('/admin/battles/defence/protocol/bot-run', {
            method: 'POST',
            headers: { 'Content-Type': 'application/json', ...authHeaders() },
            body: JSON.stringify({ game }),
        });
    },

    /** Проверка по одному: каждое улучшение, предмет, награда и усиление. */
    async adminDefenceProtocolOneByOne(): Promise<ProtocolOneByOne> {
        return webFetch('/admin/battles/defence/protocol/one-by-one', { method: 'POST', headers: authHeaders() });
    },

    /** Журнал правок «Обороны работы»: последние 200, новые первыми. */
    async adminDefenceChanges(): Promise<DefenceChange[]> {
        return webFetch('/admin/battles/defence/changes', { headers: authHeaders() });
    },

    /** Волны движка: с них начинает редактор волн, когда своих нет. */
    async adminDefenceBuiltInWaves(): Promise<Group[][]> {
        return webFetch('/admin/battles/defence/waves/built-in', { headers: authHeaders() });
    },

    /** Баланс: числа режима, описания чисел, история и наборы. */
    async adminGetDefenceBalance(): Promise<BalanceView> {
        return webFetch('/admin/battles/defence/balance', { headers: authHeaders() });
    },

    async adminSaveDefenceBalance(balance: BalanceNumbers, note: string): Promise<BalanceSaveResult> {
        return webFetch('/admin/battles/defence/balance', {
            method: 'PUT',
            headers: { 'Content-Type': 'application/json', ...authHeaders() },
            body: JSON.stringify({ balance, note }),
        });
    },

    /** Числа записи истории: для загрузки в форму и сравнения. */
    async adminDefenceBalanceRecord(id: number): Promise<BalanceNumbers> {
        return webFetch(`/admin/battles/defence/balance/history/${id}`, { headers: authHeaders() });
    },

    async adminRollbackDefenceBalance(id: number): Promise<BalanceSaveResult> {
        return webFetch(`/admin/battles/defence/balance/rollback/${id}`, {
            method: 'POST',
            headers: authHeaders(),
        });
    },

    async adminSaveDefenceBalancePreset(name: string, balance: BalanceNumbers): Promise<BalancePreset[]> {
        return webFetch('/admin/battles/defence/balance/presets', {
            method: 'POST',
            headers: { 'Content-Type': 'application/json', ...authHeaders() },
            body: JSON.stringify({ name, balance }),
        });
    },

    async adminDeleteDefenceBalancePreset(id: string): Promise<BalancePreset[]> {
        return webFetch(`/admin/battles/defence/balance/presets/${id}`, {
            method: 'DELETE',
            headers: authHeaders(),
        });
    },

    async adminGetRunSettings(): Promise<RunSettings> {
        return webFetch('/admin/battles/run-settings', { headers: authHeaders() });
    },

    async adminSaveRunSettings(settings: RunSettings): Promise<RunSettings> {
        return webFetch('/admin/battles/run-settings', {
            method: 'POST',
            headers: { 'Content-Type': 'application/json', ...authHeaders() },
            body: JSON.stringify(settings),
        });
    },

    /** Проверить проходимость расстановки партиями ботов — в фоне. */
    async adminStartBattleProbe(setup: ChallengeSetup, botDepth: number): Promise<{ id: string }> {
        return webFetch('/admin/battles/probe', {
            method: 'POST',
            headers: { 'Content-Type': 'application/json', ...authHeaders() },
            body: JSON.stringify({ setup, botDepth }),
        });
    },

    async adminReadBattleProbe(id: string): Promise<BattleProbeState> {
        return webFetch(`/admin/battles/probe/${id}`, { headers: authHeaders() });
    },

    async adminUploadBattleFrameArt(
        file: File,
    ): Promise<{ url: string; path: string; width: number; height: number; hasAlpha: boolean }> {
        const form = new FormData();
        form.append('file', file);
        const res = await fetch(`${webApiBase()}/admin/battles/frames/art`, {
            method: 'POST',
            headers: authHeaders(),
            body: form,
        });
        if (!res.ok) throw new Error(`Upload failed: ${res.status}`);
        const data = await res.json();
        return {
            url: webPublicUrl(data.url) ?? '',
            /** Путь на складе, как его ждёт сервер (`/static/…`). */
            path: String(data.url ?? ''),
            width: Number(data.width) || 0,
            height: Number(data.height) || 0,
            hasAlpha: !!data.hasAlpha,
        };
    },

    /** Звук для пресета «Эффектов ударов»: путь на складе (`/static/audio/defence/…`). */
    async adminUploadDefenceSound(file: File): Promise<{ path: string }> {
        const form = new FormData();
        form.append('file', file);
        const res = await fetch(`${webApiBase()}/admin/battles/defence/sound`, { method: 'POST', headers: authHeaders(), body: form });
        if (!res.ok) throw new ApiError(res.status, res.status === 400 ? 'Use an mp3, ogg or wav file up to 400 KB' : `Upload failed: ${res.status}`);
        const data = await res.json();
        return { path: String(data.url ?? '') };
    },

    async adminSaveBattleFrames(config: BattleFrames): Promise<BattleFrames> {
        return webFetch('/admin/battles/frames', {
            method: 'POST',
            headers: { 'Content-Type': 'application/json', ...authHeaders() },
            body: JSON.stringify(config),
        });
    },

    /** Свод движений со стола. Читается публичным маршрутом — второй,
     *  админский, был бы вторым местом, где однажды разойдётся нормализация. */
    async adminSaveBattleMotions(config: BattleMotions): Promise<BattleMotions> {
        return webFetch('/admin/battles/motions', {
            method: 'POST',
            headers: { 'Content-Type': 'application/json', ...authHeaders() },
            body: JSON.stringify(config),
        });
    },

    /**
     * The keeper's drawer of saved frames. Admin-only, unlike the five ranks:
     * a preset is a tool of the desk, and no visitor's page is made better by
     * carrying two dozen dresses nothing on it wears.
     */
    async adminGetBattleFramePresets(): Promise<BattleFramePresets> {
        return webFetch('/admin/battles/frames/presets', { headers: authHeaders() });
    },

    async adminSaveBattleFramePresets(config: BattleFramePresets): Promise<BattleFramePresets> {
        return webFetch('/admin/battles/frames/presets', {
            method: 'POST',
            headers: { 'Content-Type': 'application/json', ...authHeaders() },
            body: JSON.stringify(config),
        });
    },

    /**
     * Re-encode one image into another common format, at full resolution —
     * a one-off conversion for the keeper's own use, nothing saved on this
     * end. The only admin call that reads back a `Blob` instead of JSON: the
     * server hands back the converted file itself, not a URL to it.
     */
    async adminConvertImage(
        file: File,
        format: 'jpeg' | 'png' | 'webp',
        maxDimension?: number,
    ): Promise<Blob> {
        const form = new FormData();
        // Must be appended before `file` — the server reads fields in
        // arrival order (see admin_convert_image in handlers.rs).
        form.append('format', format);
        if (maxDimension) form.append('maxDimension', String(maxDimension));
        form.append('file', file);
        const res = await fetch(`${webApiBase()}/admin/tools/convert-image`, {
            method: 'POST',
            headers: authHeaders(),
            body: form,
        });
        if (!res.ok) {
            const text = await res.text().catch(() => '');
            let message = text;
            try {
                const parsed = JSON.parse(text);
                if (parsed?.error) message = parsed.error;
            } catch {
                // Not JSON — the raw text is still better than nothing.
            }
            throw new Error(message || `Conversion failed: ${res.status}`);
        }
        return res.blob();
    },
};

// ── Forms: the answer is reported where it is known ─────────────────────
//
// Every call that sends a visitor's form says, once, whether it was accepted.
// Done here and not in each form: a form that must remember to report its own
// result is one that, one day, does not — and the abandonment report would then
// count a sent form as left half-filled.
const FORM_CALLS: Record<string, string> = {
    submitOrder: 'order',
    submitBooking: 'booking',
    joinWaitlist: 'waitlist',
    submitCommission: 'commission',
    submitContactMessage: 'contact',
    submitImpression: 'impression',
    subscribe: 'subscribe',
    submitComment: 'comment',
    submitTaleComment: 'comment',
    watchGazetteLeaf: 'gazette_watch',
    setTaleSequelWish: 'tale_wish',
    voteTalePoll: 'tale_poll',
};

for (const [method, form] of Object.entries(FORM_CALLS)) {
    const target = api as unknown as Record<string, (...args: unknown[]) => Promise<unknown>>;
    const original = target[method];
    if (typeof original !== 'function') continue;
    target[method] = async (...args: unknown[]) => {
        try {
            const result = await original.apply(api, args);
            formOutcome(form, true);
            return result;
        } catch (err) {
            // A short word for why: the status, or "network". Never the text of
            // the answer, which can carry what the visitor wrote.
            formOutcome(form, false, (err as { status?: number })?.status ?? 'network');
            throw err;
        }
    };
}
