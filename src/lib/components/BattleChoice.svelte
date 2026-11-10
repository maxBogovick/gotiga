<script lang="ts">
  import type { Snippet } from 'svelte';

  // Карточка выбора в окнах боевых режимов: награда, земля, предмет.
  // Значок — контур 24×24 (путь SVG) или своя разметка в `icon`.
  interface Props {
    title: string;
    text?: string;
    path?: string;
    selected?: boolean;
    disabled?: boolean;
    /** `card` — столбик, `row` — строка (в тесном окне). */
    layout?: 'card' | 'row';
    onclick?: () => void;
    icon?: Snippet;
  }

  let { title, text, path, selected = false, disabled = false, layout = 'card', onclick, icon }: Props = $props();
</script>

<button type="button" class="choice {layout}" class:sel={selected} role="radio" aria-checked={selected} {disabled} {onclick}>
  <span class="orb">
    {#if icon}
      {@render icon()}
    {:else if path}
      <svg viewBox="0 0 24 24" aria-hidden="true"><path d={path} /></svg>
    {/if}
  </span>
  <strong>{title}</strong>
  {#if text}<span class="text">{text}</span>{/if}
</button>

<style>
  .choice {
    display: flex;
    flex-direction: column;
    align-items: center;
    gap: 0.5rem;
    padding: 1.3rem 0.7rem 1.1rem;
    color: #34251c;
    font: inherit;
    cursor: pointer;
    background: rgba(255, 252, 246, 0.75);
    border: 1px solid #d8c6b1;
    border-radius: 1rem;
    transition:
      transform 0.18s,
      border-color 0.18s,
      box-shadow 0.18s,
      background 0.18s;
  }

  strong {
    font-family: Georgia, 'Fraunces', serif;
    font-size: 1.15rem;
    font-weight: 400;
  }

  .text {
    font-size: 0.82rem;
    line-height: 1.45;
    color: #5b4637;
  }

  .orb {
    display: grid;
    place-items: center;
    width: 3.7rem;
    height: 3.7rem;
    flex: none;
    border-radius: 50%;
    color: #fff6ec;
    background: radial-gradient(circle at 35% 30%, #e89670, #c65f3c 55%, #8f3f22);
    box-shadow:
      0 5px 14px rgba(198, 95, 60, 0.4),
      inset 0 -3px 7px rgba(80, 25, 10, 0.3);
  }

  .orb svg {
    width: 1.75rem;
    height: 1.75rem;
    fill: none;
    stroke: currentColor;
    stroke-width: 1.6;
    stroke-linecap: round;
    stroke-linejoin: round;
  }

  .choice:hover:not(:disabled) {
    transform: translateY(-3px);
    background: #fff;
    border-color: #c65f3c;
  }

  .choice:focus-visible {
    outline: 2px solid #c65f3c;
    outline-offset: 2px;
  }

  .choice:disabled {
    cursor: default;
    opacity: 0.6;
  }

  .choice.sel {
    background: #fff3e8;
    border-color: #c65f3c;
    box-shadow:
      0 0 0 1px #c65f3c,
      0 10px 24px rgba(198, 95, 60, 0.25);
  }

  .choice.row {
    flex-direction: row;
    flex-wrap: wrap;
    text-align: left;
    padding: 0.8rem 1rem;
  }

  .choice.row .orb {
    width: 2.8rem;
    height: 2.8rem;
  }

  .choice.row strong {
    flex: 1;
  }

  .choice.row .text {
    flex-basis: 100%;
  }

  @media (max-width: 36rem) {
    .choice.card {
      flex-direction: row;
      flex-wrap: wrap;
      text-align: left;
      padding: 0.8rem 1rem;
    }

    .choice.card .orb {
      width: 2.8rem;
      height: 2.8rem;
    }

    .choice.card strong {
      flex: 1;
    }

    .choice.card .text {
      flex-basis: 100%;
    }
  }

  @media (prefers-reduced-motion: reduce) {
    .choice {
      transition: none;
    }
  }
</style>
