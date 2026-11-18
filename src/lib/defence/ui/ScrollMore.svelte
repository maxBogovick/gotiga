<script lang="ts">
  // Подсказка «внизу есть ещё»: затухание и стрелка внизу прокручиваемого родителя.
  // Ставится последним потомком прокручиваемого блока; показывается, пока внизу остаётся непоказанное.
  import { t } from '$lib/i18n';

  // lift — на сколько поднять над низом блока (под нижней панелью), bleed — вылет затухания за поля блока, bg — цвет фона блока.
  let { lift = '0px', bleed = '1.2rem', fadeBottom = '-1rem', bg = '#fffaf2' }: { lift?: string; bleed?: string; fadeBottom?: string; bg?: string } = $props();
  let wrap = $state<HTMLElement | null>(null);
  let more = $state(false);

  function measure() {
    const el = wrap?.parentElement;
    if (!el) return;
    // Подсказка нужна, когда ниже скрыто заметное: меньше 60 px (в основном нижний отступ под панелью) не стоит стрелки.
    more = el.scrollHeight - el.clientHeight - el.scrollTop > 60;
  }
  $effect(() => {
    const el = wrap?.parentElement;
    if (!el) return;
    measure();
    const ro = new ResizeObserver(measure);
    ro.observe(el);
    const mo = new MutationObserver(measure);
    mo.observe(el, { childList: true, subtree: true });
    el.addEventListener('scroll', measure, { passive: true });
    return () => {
      ro.disconnect();
      mo.disconnect();
      el.removeEventListener('scroll', measure);
    };
  });
  function down() {
    const el = wrap?.parentElement;
    el?.scrollBy({ top: Math.round(el.clientHeight * 0.8), behavior: matchMedia('(prefers-reduced-motion: reduce)').matches ? 'auto' : 'smooth' });
  }
</script>

<div class="more" bind:this={wrap} style:--lift={lift} style:--bleed={bleed} style:--fb={fadeBottom} style:--bg={bg}>
  {#if more}
    <div class="fade" aria-hidden="true"></div>
    <button type="button" aria-label={$t('defenceScrollMore')} title={$t('defenceScrollMore')} onclick={down}>
      <svg viewBox="0 0 24 24" aria-hidden="true"><path d="M6 9l6 6 6-6" /></svg>
    </button>
  {/if}
</div>

<style>
  .more { position: sticky; bottom: var(--lift); height: 0; z-index: 3; }
  .fade { position: absolute; left: calc(-1 * var(--bleed)); right: calc(-1 * var(--bleed)); bottom: var(--fb); height: 4rem; pointer-events: none; background: linear-gradient(to bottom, color-mix(in srgb, var(--bg) 0%, transparent), var(--bg) 85%); }
  button { position: absolute; left: 50%; bottom: 0.2rem; width: 2.5rem; height: 2.5rem; margin-left: -1.25rem; padding: 0; display: grid; place-items: center; border-radius: 50%; background: #fffaf2; border: 2px solid #c65f3c; color: #c65f3c; cursor: pointer; box-shadow: 0 0.2rem 0.6rem rgba(52, 37, 28, 0.25); animation: more-bob 1.6s ease-in-out infinite; }
  button:hover { background: #c65f3c; color: #fffaf2; }
  button:focus-visible { outline: 3px solid #6f3b24; outline-offset: 2px; }
  svg { width: 1.4rem; height: 1.4rem; fill: none; stroke: currentColor; stroke-width: 2.4; stroke-linecap: round; stroke-linejoin: round; }
  @keyframes more-bob { 0%, 100% { transform: translateY(0); } 50% { transform: translateY(3px); } }
  @media (prefers-reduced-motion: reduce) { button { animation: none; } }
</style>
