<script lang="ts">
  // Вкладка «Картинки»: превью, загрузка выбором или перетаскиванием файла.
  // Картинка сохраняется сразу, но только она: чужие несохранённые правки в
  // настройки не попадают (сервер получает сохранённые настройки с новым списком).
  import { t, type TranslationKey } from '$lib/i18n';
  import { api, ApiError, webPublicUrl } from '$lib/api';

  let {
    images,
    busy,
    onchange,
    flash,
  }: { images: Record<string, string>; busy: boolean; onchange: (next: Record<string, string>) => Promise<void>; flash: (m: string, ms?: number) => void } = $props();

  const KEYS = ['mouse', 'moth', 'damp', 'sunbeam', 'cat', 'room', 'marks_ceramic', 'marks_cloth', 'marks_metal', 'marks_wood', 'marks_resin'] as const;
  let over = $state<string | null>(null);
  let working = $state<string | null>(null);

  async function put(key: string, file: File | undefined) {
    if (!file) return;
    if (!/^image\/(png|webp)$/.test(file.type)) return flash($t('adminDefencePicType'));
    working = key;
    try {
      const res = await api.adminUploadBattleFrameArt(file);
      await onchange({ ...images, [key]: res.path });
    } catch (err) {
      flash(err instanceof ApiError ? err.message : String(err));
    }
    working = null;
  }

  async function drop(key: string) {
    const next = { ...images };
    delete next[key];
    await onchange(next);
  }
</script>

<p class="text">{$t('adminDefencePicturesText')}</p>
<ul class="grid">
  {#each KEYS as key (key)}
    <li
      class:over={over === key}
      ondragover={(e) => (e.preventDefault(), (over = key))}
      ondragleave={() => (over = null)}
      ondrop={(e) => (e.preventDefault(), (over = null), put(key, e.dataTransfer?.files[0]))}
    >
      <strong>{$t(`adminDefencePic_${key}` as TranslationKey)}</strong>
      <div class="pic">
        {#if images[key]}
          <img src={webPublicUrl(images[key]) ?? images[key]} alt={$t(`adminDefencePic_${key}` as TranslationKey)} />
        {:else}
          <span>{$t('adminDefencePicStub')}</span>
        {/if}
      </div>
      <div class="acts">
        <label class="file">
          {images[key] ? $t('adminDefencePicReplace') : $t('adminDefencePicChoose')}
          <input type="file" accept="image/png,image/webp" disabled={busy || working !== null} onchange={(e) => (put(key, e.currentTarget.files?.[0]), (e.currentTarget.value = ''))} />
        </label>
        {#if images[key]}<button type="button" disabled={busy} onclick={() => drop(key)}>{$t('adminDefencePicDrop')}</button>{/if}
      </div>
      {#if working === key}<small>{$t('adminDefencePicUploading')}</small>{:else}<small class="hint">{$t('adminDefencePicDropHint')}</small>{/if}
    </li>
  {/each}
</ul>

<style>
  .text {
    margin-bottom: 0.8rem;
    color: #6f3b24;
  }
  .grid {
    display: grid;
    grid-template-columns: repeat(auto-fill, minmax(11rem, 1fr));
    gap: 0.8rem;
  }
  li {
    display: grid;
    gap: 0.4rem;
    padding: 0.6rem;
    border: 1px dashed #d8c6b1;
    background: #fffaf2;
  }
  li.over {
    border-color: #6f3b24;
    background: #f6ecdc;
  }
  .pic {
    display: grid;
    place-items: center;
    height: 7rem;
    background:
      conic-gradient(#efe4d2 25%, #f8f1e7 0 50%, #efe4d2 0 75%, #f8f1e7 0) 0 0 / 14px 14px;
    font-size: 0.75rem;
    color: #8a6a55;
  }
  .pic img {
    max-width: 100%;
    max-height: 100%;
    object-fit: contain;
  }
  .acts {
    display: flex;
    flex-wrap: wrap;
    gap: 0.3rem;
  }
  .acts button,
  .file {
    padding: 0.25rem 0.6rem;
    border: 1px solid #d8c6b1;
    background: #fff;
    font-size: 0.75rem;
    cursor: pointer;
  }
  .file input {
    display: none;
  }
  .hint {
    color: #8a6a55;
    font-size: 0.7rem;
  }
</style>
