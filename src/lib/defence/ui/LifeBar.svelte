<script lang="ts">
  /** Полоса здоровья с числом: у карт отряда в бою и в списках отряда. */
  let { f }: { f: { hp: number; maxHp: number } } = $props();
</script>

<div class="hlife" role="img" aria-label="{f.hp} / {f.maxHp}">
  <span class="ltrail" style="width:{(100 * f.hp) / f.maxHp}%"></span>
  <span class="lfill" style="width:{(100 * f.hp) / f.maxHp}%"></span>
  <span class="lnum">{f.hp} / {f.maxHp}</span>
</div>

<style>
.hlife {
    position: relative;
    height: 1.1rem;
    border-radius: 999px;
    background: rgba(52, 37, 28, 0.2);
    overflow: hidden;
  }
.lfill,
  .ltrail {
    position: absolute;
    inset: 0 auto 0 0;
    border-radius: 999px;
  }
.lfill {
    background: linear-gradient(to bottom, color-mix(in srgb, var(--hp) 70%, white), var(--hp) 55%, color-mix(in srgb, var(--hp) 80%, black));
    transition:
      width 0.25s ease-out,
      background 0.25s;
  }
.ltrail {
    background: rgba(255, 250, 242, 0.9);
    transition: width 0.9s ease-in 0.3s;
  }
.lnum {
    position: absolute;
    inset: 0;
    display: grid;
    place-items: center;
    color: #fffaf2;
    font-size: 0.7rem;
    font-weight: 700;
    font-variant-numeric: tabular-nums;
    text-shadow: 0 0 3px rgba(0, 0, 0, 0.9);
  }
@media (prefers-reduced-motion: reduce) {
  .lfill,
    .ltrail {
        transition: none;
      }
}
</style>
