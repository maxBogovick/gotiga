<script lang="ts">
  // Окно поверх страницы для редких действий вкладки «Эффекты ударов»:
  // выбор из всех видов, виды по расам. Закрывается по Esc, по кнопке и по фону.
  import type { Snippet } from 'svelte';

  let { title, onclose, children }: { title: string; onclose: () => void; children: Snippet } = $props();
</script>

<svelte:window onkeydown={(e) => e.key === 'Escape' && onclose()} />

<div class="back" role="presentation" onclick={onclose}>
  <div class="box" role="dialog" aria-modal="true" aria-label={title} tabindex="-1" onclick={(e) => e.stopPropagation()} onkeydown={() => {}}>
    <header>
      <h3>{title}</h3>
      <button type="button" aria-label="×" onclick={onclose}>×</button>
    </header>
    <div class="body">{@render children()}</div>
  </div>
</div>

<style>
  .back {
    position: fixed;
    inset: 0;
    z-index: 100;
    display: grid;
    place-items: center;
    background: rgba(52, 37, 28, 0.45);
    padding: 1rem;
  }
  .box {
    width: min(60rem, 100%);
    max-height: 90vh;
    display: grid;
    grid-template-rows: auto 1fr;
    background: #f8f1e7;
    border: 1px solid #d8c6b1;
  }
  header {
    display: flex;
    align-items: center;
    justify-content: space-between;
    padding: 0.7rem 1rem;
    border-bottom: 1px solid #d8c6b1;
  }
  h3 {
    font-size: 15px;
    color: #34251c;
  }
  header button {
    border: 0;
    background: none;
    font-size: 22px;
    line-height: 1;
    cursor: pointer;
    color: #6f3b24;
  }
  .body {
    overflow: auto;
    padding: 1rem;
  }
</style>
