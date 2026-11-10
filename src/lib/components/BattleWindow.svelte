<script lang="ts">
  import type { Snippet } from 'svelte';

  // Общее окно боевых режимов: награда, пауза, итог партии, вопросы.
  // Рамка, шапка (надпись над заголовком, заголовок, полоса волн) и подложка
  // здесь; содержимое и его стили — у страницы.
  interface Props {
    title?: string;
    eyebrow?: string;
    /** Полоса волн: сколько пройдено из скольких. */
    waves?: { done: number; total: number };
    /** Подпись окна, когда заголовка нет. */
    label?: string;
    size?: 'sm' | 'md' | 'lg';
    /** `absolute` — поверх поля партии, `fixed` — поверх всей страницы. */
    layer?: 'absolute' | 'fixed';
    tone?: 'light' | 'dark';
    align?: 'center' | 'start';
    titleId?: string;
    /** Нажатие на подложку вне окна. */
    onscrim?: () => void;
    /** Справа от заголовка: например, счёт или валюта. */
    aside?: Snippet;
    /** Полоса волн на всю ширину, с подписью «N из M». */
    wideWaves?: boolean;
    seal?: Snippet;
    children: Snippet;
  }

  let {
    title,
    eyebrow,
    waves,
    label,
    size = 'md',
    layer = 'absolute',
    tone = 'light',
    align = 'center',
    titleId = 'bwin-title',
    onscrim,
    aside,
    wideWaves = false,
    seal,
    children,
  }: Props = $props();
</script>

<!-- svelte-ignore a11y_click_events_have_key_events, a11y_no_static_element_interactions -->
<div class="layer {layer} {tone}" onclick={() => onscrim?.()}>
  <!-- svelte-ignore a11y_click_events_have_key_events -->
  <div
    class="bwin {size} {tone} {align}"
    role="dialog"
    aria-modal="true"
    aria-labelledby={title ? titleId : undefined}
    aria-label={title ? undefined : label}
    tabindex="-1"
    onclick={(e) => e.stopPropagation()}
  >
    {#if seal}{@render seal()}{/if}
    {#if eyebrow}<p class="eyebrow">{eyebrow}</p>{/if}
    {#if title}
      {#if aside}
        <div class="titlerow"><h2 id={titleId}>{title}</h2>{#if wideWaves && waves}<span class="wavecount">{waves.done} / {waves.total}</span>{/if}<span class="aside">{@render aside()}</span></div>
      {:else}
        <h2 id={titleId}>{title}</h2>
      {/if}
    {/if}
    {#if waves && waves.total > 0}
      <div class="waves" class:wide={wideWaves} aria-hidden="true">
        {#each Array.from({ length: waves.total }, (_, n) => n) as n (n)}<i class:done={n < waves.done}></i>{/each}
      </div>
    {/if}
    {@render children()}
  </div>
</div>

<style>
  .layer {
    inset: 0;
    z-index: 40;
    display: grid;
    place-items: center;
    padding: 0.5rem;
    background: rgba(52, 37, 28, 0.35);
  }

  .layer.absolute {
    position: absolute;
  }

  .layer.fixed {
    position: fixed;
    z-index: 90;
    padding: 2rem;
  }

  .layer.dark {
    background: rgba(8, 6, 5, 0.72);
    backdrop-filter: blur(2px);
  }

  .bwin {
    --ink: #34251c;
    --soft: #5b4637;
    --accent-ink: #6f3b24;
    --line: #d8c6b1;
    width: min(var(--w, 37.5rem), 100%);
    max-height: 100%;
    overflow: auto;
    padding: 1.9rem 1.9rem 1.6rem;
    color: var(--ink);
    background: linear-gradient(160deg, rgba(255, 251, 243, 0.97), rgba(244, 233, 216, 0.95));
    border: 1px solid var(--line);
    border-radius: 1.5rem;
    backdrop-filter: blur(18px) saturate(1.1);
    box-shadow:
      0 28px 60px rgba(52, 37, 28, 0.45),
      inset 0 1px 0 rgba(255, 255, 255, 0.9),
      inset 0 0 0 5px rgba(248, 241, 231, 0.7),
      inset 0 0 0 6px rgba(216, 198, 177, 0.55);
    animation: bwin-in 0.35s cubic-bezier(0.2, 0.8, 0.2, 1);
  }

  .bwin.dark {
    --ink: #e6dcc8;
    --soft: #c9bda4;
    --accent-ink: #e8c96a;
    --line: #8a7040;
    background: linear-gradient(160deg, #241b15, #181210);
    box-shadow:
      0 28px 60px rgba(0, 0, 0, 0.6),
      inset 0 1px 0 rgba(255, 236, 200, 0.12),
      inset 0 0 0 5px rgba(24, 18, 14, 0.9),
      inset 0 0 0 6px rgba(138, 112, 64, 0.5);
  }

  .bwin.sm {
    --w: 28rem;
  }

  .bwin.lg {
    --w: 52rem;
  }

  .bwin.center {
    text-align: center;
  }

  .bwin.start {
    text-align: left;
  }

  .eyebrow {
    margin: 0;
    font-size: 0.72rem;
    letter-spacing: 0.22em;
    text-transform: uppercase;
    color: var(--accent-ink);
  }

  h2 {
    margin: 0.35rem 0 0.7rem;
    font-family: Georgia, 'Fraunces', serif;
    font-size: clamp(1.5rem, 5vw, 2.15rem);
    font-weight: 400;
    letter-spacing: -0.01em;
    line-height: 1.15;
  }

  .waves {
    display: flex;
    justify-content: center;
    gap: 0.3rem;
    margin-bottom: 1.3rem;
  }

  .bwin.start .waves {
    justify-content: flex-start;
  }

  .waves i {
    width: 1.1rem;
    height: 0.2rem;
    border-radius: 0.1rem;
    background: var(--line);
  }

  .waves i.done {
    background: #c65f3c;
  }

  .waves.wide {
    gap: 0.2rem;
    margin-bottom: 0.9rem;
  }

  .waves.wide i {
    flex: 1;
    width: auto;
    height: 0.22rem;
  }

  .titlerow {
    display: flex;
    align-items: baseline;
    gap: 0.8rem;
    margin: 0.2rem 0 0.5rem;
  }

  .titlerow h2 {
    margin: 0;
    font-size: clamp(1.4rem, 4vw, 1.75rem);
  }

  .wavecount {
    font-size: 0.85rem;
    color: var(--accent-ink);
  }

  .aside {
    margin-left: auto;
    align-self: center;
  }

  /* Кнопки и ссылки внутри окна: одинаковые на всех страницах. */
  .bwin :global(.primary) {
    border-radius: 999px;
    padding: 0.6rem 2rem;
    background: #6f3b24;
    color: #f8f1e7;
    border: 0;
    font-family: Georgia, 'Fraunces', serif;
    font-size: 1rem;
    transition: background 0.18s;
  }

  .bwin :global(.primary:hover:not(:disabled)) {
    background: #c65f3c;
  }

  .bwin :global(.primary:disabled) {
    opacity: 0.45;
    cursor: default;
  }

  .bwin :global(.gain) {
    margin: 0.3rem 0;
    color: #4f7a2f;
  }

  .bwin :global(.quiet) {
    color: var(--soft);
  }

  @keyframes bwin-in {
    from {
      opacity: 0;
      transform: translateY(10px) scale(0.98);
    }
  }

  @media (prefers-reduced-motion: reduce) {
    .bwin {
      animation: none;
    }
  }
</style>
