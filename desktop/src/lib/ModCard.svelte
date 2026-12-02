<script lang="ts">
  type ModCardData = {
    name: string;
    imageUrl: string;
    rarity: string;
    polarity: string;
    baseDrain: number;
    maxRank: number;
    rankStats: string[][];
    compatibility: string;
  };

  type Props = {
    mod: ModCardData;
    rank: number;
    variant: 'equipped' | 'library';
    equipped?: boolean;
    onActivate?: () => void;
    onRemove?: () => void;
    onEdit?: () => void;
    onDragStart?: (event: DragEvent) => void;
    onDragEnd?: () => void;
  };

  let { mod, rank, variant, equipped = false, onActivate, onRemove, onEdit, onDragStart, onDragEnd }: Props = $props();
  let previewOpen = $state(false);
  let previewStyle = $state('');
  let previewElement: HTMLDivElement | undefined = $state();
  let closePreviewTimer: ReturnType<typeof setTimeout> | undefined;
  let suppressActivateUntil = 0;
  let dragClickTimer: ReturnType<typeof setTimeout> | undefined;

  const rarityTier = $derived(({
    COMMON: 'Bronze',
    UNCOMMON: 'Silver',
    RARE: 'Gold',
    LEGENDARY: 'Legendary',
    RIVEN: 'Omega'
  } as Record<string, string>)[mod.rarity.toUpperCase()] ?? 'Gold');
  const specialFamily = $derived(mod.name.startsWith('Galvanized ') ? 'Galvanized' : mod.name.startsWith('Amalgam ') ? 'Amalgam' : '');
  const assetFamily = $derived(specialFamily || rarityTier);
  const familyBackground = $derived(specialFamily ? `${specialFamily}Background.png` : `${rarityTier}Background.png`);
  const familyTop = $derived(specialFamily ? `${specialFamily}FrameTop.png` : `${rarityTier}FrameTop.png`);
  const familyBottom = $derived(specialFamily ? `${specialFamily}FrameBottom.png` : `${rarityTier}FrameBottom.png`);
  const familySide = $derived(specialFamily ? `${specialFamily}SideLight.png` : `${rarityTier}SideLight.png`);
  const cornerTier = $derived(specialFamily === 'Amalgam' ? 'Amalgam' : rarityTier);
  const familyCorners = $derived(specialFamily === 'Galvanized' ? 'GalvanizedBottomLight.png' : `${cornerTier}CornerLights.png`);
  const familyBacker = $derived(`${specialFamily === 'Amalgam' || specialFamily === 'Galvanized' ? 'Silver' : rarityTier}TopRightBacker.png`);
  const familyTab = $derived(`${specialFamily === 'Galvanized' || specialFamily === 'Amalgam' ? 'Silver' : rarityTier}LowerTab.png`);
  const polarityFile = $derived(({
    AP_ATTACK: 'madurai',
    AP_DEFENSE: 'vazarin',
    AP_TACTIC: 'naramon',
    AP_POWER: 'zenurik',
    AP_PRECEPT: 'penjaga',
    AP_UMBRA: 'umbra',
    AP_UNAIRU: 'unairu',
    AP_UNIVERSAL: 'universal'
  } as Record<string, string>)[mod.polarity] ?? '');
  const stats = $derived((mod.rankStats[Math.min(Math.max(0, rank), mod.rankStats.length - 1)] ?? []).map(formatStat));
  const drain = $derived(Math.abs(mod.baseDrain) + Math.max(0, rank));
  const drainText = $derived(mod.baseDrain < 0 ? `+${drain}` : String(drain));
  const pips = $derived(Array.from({ length: Math.min(10, Math.max(0, mod.maxRank)) }, (_, index) => index));

  function formatStat(value: string) {
    return value.replace(/<DT_[A-Z0-9_]+_COLOR>/g, '').replace(/\\n/g, '\n').replace(/\r\n?/g, '\n').replace(/\. Stacks up to 5x\./g, '.\nStacks up to 5x.').trim();
  }

  function focusout(event: FocusEvent) {
    const host = event.currentTarget as HTMLElement | null;
    if (!host || !event.relatedTarget || !host.contains(event.relatedTarget as Node)) closePreview();
  }

  function closePreview() {
    if (closePreviewTimer) clearTimeout(closePreviewTimer);
    if (previewElement?.matches(':popover-open')) previewElement.hidePopover();
    closePreviewTimer = setTimeout(() => previewOpen = false, 150);
  }

  function showPreview(event: Event) {
    if (closePreviewTimer) clearTimeout(closePreviewTimer);
    previewOpen = true;
    const rect = (event.currentTarget as HTMLElement).getBoundingClientRect();
    const isGalvanized = specialFamily === 'Galvanized';
    // Galvanized cards use a wider portrait proportion. Keep their visible
    // height steady while giving the card canvas more horizontal room.
    const canvasRatio = isGalvanized ? 2.32 : 2.3;
    const visibleHeightRatio = canvasRatio * 0.668;
    // Keep family previews close in apparent size at the same hover position.
    // Galvanized retains its wider shape, but should not grow much larger than
    // a regular card.
    const popupWidth = Math.min(isGalvanized ? 230 : 220, window.innerWidth * 0.3, window.innerHeight * 0.72 / visibleHeightRatio);
    // Keep the current width and make the portrait canvas taller to match the
    // in-game preview frame at this UI scale.
    // The exported background has transparent top/bottom margins; crop those
    // so the visible frame keeps its in-game 0.71 width-to-height proportion.
    const cardCanvasHeight = popupWidth * canvasRatio;
    const popupHeight = cardCanvasHeight * 0.668;
    const backgroundCanvasHeight = popupWidth * (isGalvanized ? 1.75 : 2);
    const left = Math.min(Math.max(8, rect.left + (rect.width - popupWidth) / 2), window.innerWidth - popupWidth - 8);
    const top = Math.min(Math.max(8, rect.top + (rect.height - popupHeight) / 2), window.innerHeight - popupHeight - 8);
    previewStyle = `left:${left}px;top:${top}px;--popup-width:${popupWidth}px;--popup-height:${popupHeight}px;--card-canvas-height:${cardCanvasHeight}px;--background-canvas-height:${backgroundCanvasHeight}px;--from-scale-x:${rect.width / popupWidth};--from-scale-y:${rect.height / popupHeight}`;
    requestAnimationFrame(() => {
      if (previewOpen && previewElement && !previewElement.matches(':popover-open')) previewElement.showPopover();
    });
  }

  function activate(event?: MouseEvent) {
    if (Date.now() < suppressActivateUntil) {
      event?.preventDefault();
      event?.stopPropagation();
      suppressActivateUntil = 0;
      if (dragClickTimer) clearTimeout(dragClickTimer);
      return;
    }
    if (!equipped) onActivate?.();
  }

  function startDrag(event: DragEvent) {
    suppressActivateUntil = Date.now() + 1000;
    onDragStart?.(event);
  }

  function finishDrag() {
    onDragEnd?.();
    suppressActivateUntil = Date.now() + 250;
    if (dragClickTimer) clearTimeout(dragClickTimer);
    dragClickTimer = setTimeout(() => suppressActivateUntil = 0, 275);
  }
</script>

<div
  class="mod-card-host {variant} {equipped ? 'is-equipped' : ''} rarity-{mod.rarity.toLowerCase()} family-{assetFamily.toLowerCase()}"
  role="group"
  aria-label={`${mod.name} mod card`}
  onmouseenter={showPreview}
  onmouseleave={closePreview}
  onfocusin={showPreview}
  onfocusout={focusout}
>
  <button
    type="button"
    class="mod-card-face"
    aria-label={`${mod.name}, ${mod.rarity.toLowerCase()}, rank ${rank} of ${mod.maxRank}, ${stats.join(', ')}`}
    aria-disabled={equipped}
    draggable={variant === 'library' && !equipped}
    ondragstart={startDrag}
    ondragend={finishDrag}
    onclick={(event) => activate(event)}
  >
    {#if variant === 'library'}
      <img class="shelf-background" src={`/mod-assets/${familyBackground}`} alt=""/>
      <span class="shelf-art"><img src={mod.imageUrl} alt="" loading="lazy" onerror={(event) => (event.currentTarget as HTMLImageElement).hidden = true}/></span>
      <span class="shelf-copy">
        <span class="shelf-title">{mod.name}</span>
        <span class="shelf-stat">{stats.join(' · ') || 'No listed stat'}</span>
        <span class="shelf-rarity">{mod.rarity}</span>
      </span>
      <img class="shelf-backer" src={`/mod-assets/${familyBacker}`} alt=""/>
      <span class="shelf-drain">{drainText}</span>
      {#if polarityFile}<img class="shelf-polarity" src={`/mod-assets/polarities/${polarityFile}.png`} alt=""/>{/if}
      <span class="shelf-pips">{#each pips as pip}<img class:active={pip < rank} src={`/mod-assets/RankSlot${pip < rank ? 'Active' : 'Empty'}.png`} alt=""/>{/each}</span>
      <img class="shelf-frame-top" src={`/mod-assets/${familyTop}`} alt=""/>
      <img class="shelf-frame-bottom" src={`/mod-assets/${familyBottom}`} alt=""/>
      {#if equipped}<span class="shelf-equipped">EQUIPPED</span>{/if}
    {:else}
      <img class="installed-background" src={`/mod-assets/${familyBackground}`} alt=""/>
      <span class="installed-art"><img src={mod.imageUrl} alt="" loading="lazy" onerror={(event) => (event.currentTarget as HTMLImageElement).hidden = true}/></span>
      <span class="installed-title">{mod.name}</span>
      <span class="installed-stats">{stats.join(' · ')}</span>
      <img class="installed-back" src={`/mod-assets/${familyBacker}`} alt=""/>
      <span class="installed-drain">{drain}</span>
      {#if polarityFile}<img class="installed-polarity" src={`/mod-assets/polarities/${polarityFile}.png`} alt=""/>{/if}
      <img class="installed-side left" src={`/mod-assets/${familySide}`} alt=""/>
      <img class="installed-side right" src={`/mod-assets/${familySide}`} alt=""/>
      <img class="installed-top" src={`/mod-assets/${familyTop}`} alt=""/>
      <img class="installed-bottom" src={`/mod-assets/${familyBottom}`} alt=""/>
      <img class="installed-corner left" src={`/mod-assets/${familyCorners}`} alt=""/>
      <img class="installed-corner right" src={`/mod-assets/${familyCorners}`} alt=""/>
      {#if pips.length && rank >= mod.maxRank}<img class="installed-complete-line" src="/mod-assets/RankCompleteLine.png" alt=""/>{/if}
      <img class="installed-tab" src={`/mod-assets/${familyTab}`} alt=""/>
      <span class="installed-compat">{mod.compatibility}</span>
      <span class="installed-pips">
        {#each pips as pip}<img class:active={pip < rank} src={`/mod-assets/RankSlot${pip < rank ? 'Active' : 'Empty'}.png`} alt=""/>{/each}
      </span>
    {/if}
  </button>

  {#if onRemove && variant === 'equipped'}
    <button class="mod-card-remove" aria-label={`Remove ${mod.name}`} onclick={onRemove}>×</button>
  {/if}
  {#if onEdit && variant === 'equipped'}
    <button class="mod-card-edit" aria-label={`Edit ${mod.name}`} onclick={onEdit}>EDIT</button>
  {/if}

  {#if previewOpen}
    <div class="expanded-mod-preview" bind:this={previewElement} popover="manual" style={previewStyle} aria-hidden="true">
      <div class="expanded-card-face">
        <img class="expanded-background" src={`/mod-assets/${familyBackground}`} alt=""/>
        <img class="expanded-art" src={mod.imageUrl} alt="" loading="lazy" onerror={(event) => (event.currentTarget as HTMLImageElement).hidden = true}/>
        <img class="expanded-shader" src={`/mod-assets/${familyBackground}`} alt=""/>
        <span class="expanded-title">{mod.name}</span>
        <span class="expanded-stats">{#each stats as stat}<span>{stat}</span>{/each}</span>
        <img class="expanded-back" src={`/mod-assets/${familyBacker}`} alt=""/>
        <span class="expanded-drain">{drainText}</span>
        {#if polarityFile}<img class="expanded-polarity" src={`/mod-assets/polarities/${polarityFile}.png`} alt=""/>{/if}
        <img class="expanded-side left" src={`/mod-assets/${familySide}`} alt=""/>
        <img class="expanded-side right" src={`/mod-assets/${familySide}`} alt=""/>
        <img class="expanded-top" src={`/mod-assets/${familyTop}`} alt=""/>
        <img class="expanded-bottom" src={`/mod-assets/${familyBottom}`} alt=""/>
        <img class="expanded-corner left" src={`/mod-assets/${familyCorners}`} alt=""/>
        <img class="expanded-corner right" src={`/mod-assets/${familyCorners}`} alt=""/>
        {#if pips.length && rank >= mod.maxRank}<img class="expanded-complete-line" src="/mod-assets/RankCompleteLine.png" alt=""/>{/if}
        <img class="expanded-tab" src={`/mod-assets/${familyTab}`} alt=""/>
        <span class="expanded-compat">{mod.compatibility}</span>
        <span class="expanded-pips">{#each pips as pip}<img class:active={pip < rank} src={`/mod-assets/RankSlot${pip < rank ? 'Active' : 'Empty'}.png`} alt=""/>{/each}</span>
      </div>
    </div>
  {/if}
</div>

<style>
  .mod-card-host{--tier:#dfdfdf;--card-w:128px;--card-h:256px;position:relative;display:block;width:100%;min-width:0;overflow:visible}
  .mod-card-host.rarity-common{--tier:#ca9a87}.mod-card-host.rarity-uncommon{--tier:#dfdfdf}.mod-card-host.rarity-rare{--tier:#feebc1}.mod-card-host.rarity-legendary{--tier:#dfdfdf}.mod-card-host.rarity-riven{--tier:#ac83d5}
  .mod-card-host.family-galvanized{--tier:#dfdfdf}.mod-card-host.family-amalgam{--tier:#dfdfdf}
  .mod-card-host img{-webkit-user-drag:none;user-select:none;pointer-events:none}
  .mod-card-face{position:relative;display:block;width:100%;height:100%;overflow:hidden;padding:0;border:0;background:transparent;color:#fff;text-align:left;cursor:grab}
  .mod-card-face:active{cursor:grabbing}.mod-card-face[aria-disabled="true"]{cursor:default}
  .library{width:88px;height:164px;overflow:visible}
  .library .mod-card-face{height:164px;display:block;background:#0b1017;border:1px solid color-mix(in srgb,var(--tier) 70%,#1d252c);box-shadow:0 2px 8px #0008}
  .shelf-background{position:absolute;z-index:0;inset:0;width:100%;height:100%;object-fit:fill;opacity:.72}
  .shelf-art{position:absolute;z-index:1;top:17%;left:4%;right:4%;height:43%;display:grid;place-items:center;overflow:hidden;background:#10171e}.shelf-art img{width:100%;height:100%;object-fit:cover;filter:saturate(.75) brightness(.8)}
  .shelf-copy{position:absolute;z-index:2;top:60%;left:8%;right:8%;bottom:21%;display:grid;grid-template-rows:auto minmax(0,1fr) auto;gap:3px;min-width:0;padding:0 2px;text-align:center}
  .shelf-title{overflow:hidden;color:#f1eee8;font-size:8px;font-weight:700;line-height:1.1;text-overflow:ellipsis;white-space:nowrap;text-shadow:0 1px 3px #000}
  .shelf-stat{display:-webkit-box;overflow:hidden;-webkit-box-orient:vertical;-webkit-line-clamp:2;line-clamp:2;color:#fff;font-size:7px;line-height:1.1;text-shadow:0 1px 3px #000}
  .shelf-rarity{align-self:end;color:var(--tier);font-size:6px;font-weight:800;letter-spacing:.3px;text-transform:uppercase;text-shadow:0 1px 2px #000}
  .shelf-backer{position:absolute;z-index:4;right:5px;top:6px;width:42px;height:24px;object-fit:fill}.shelf-drain{position:absolute;z-index:5;right:27px;top:10px;width:17px;color:#fff;font-size:8px;font-weight:800;text-align:center;text-shadow:0 1px 2px #000}.shelf-polarity{position:absolute;z-index:5;right:8px;top:9px;width:13px;height:13px;object-fit:contain;filter:brightness(0) invert(1)}
  .shelf-pips{position:absolute;z-index:5;right:16%;bottom:6%;left:30%;display:flex;justify-content:center;gap:1px;height:9%}.shelf-pips img{width:8%;height:100%;object-fit:contain}.shelf-pips img.active{filter:drop-shadow(0 0 2px #41caff)}
  .shelf-frame-top,.shelf-frame-bottom{position:absolute;z-index:6;left:0;width:100%;pointer-events:none}.shelf-frame-top{top:0;height:18%;object-fit:fill}.shelf-frame-bottom{bottom:0;height:18%;object-fit:fill}.shelf-equipped{position:absolute;z-index:7;right:5px;bottom:5px;padding:2px 4px;background:#091018e8;border:1px solid #73808b;color:#d4dde5;font-size:7px;letter-spacing:.3px}
  .equipped{width:88px;height:164px;overflow:visible}.equipped .mod-card-face{background:#0b1017;border:1px solid color-mix(in srgb,var(--tier) 70%,#1d252c);box-shadow:0 2px 8px #0008}
  .installed-background{position:absolute;z-index:0;inset:0;width:100%;height:100%;object-fit:fill}
  .installed-art{position:absolute;inset:16% 4% 29%;display:block;overflow:hidden;background:#101820}.installed-art img{width:100%;height:100%;object-fit:cover;filter:brightness(.83) saturate(.8)}
  .installed-title{position:absolute;z-index:2;top:61%;left:6%;right:6%;overflow:hidden;color:#f5f2ea;font-size:8px;line-height:1.05;font-weight:700;text-align:center;text-shadow:0 1px 3px #000;white-space:nowrap;text-overflow:ellipsis}
  .installed-stats{position:absolute;z-index:2;top:66%;left:8%;right:8%;overflow:hidden;color:#fff;font-size:7px;line-height:1.05;text-align:center;text-shadow:0 1px 3px #000;white-space:nowrap;text-overflow:ellipsis}
  .installed-back{position:absolute;z-index:4;top:13%;right:3%;width:35%;height:10%;object-fit:fill}.installed-drain{position:absolute;z-index:5;top:14%;right:15%;width:13%;color:#fff;font-size:8px;font-weight:800;text-align:center;text-shadow:0 1px 2px #000}.installed-polarity{position:absolute;z-index:5;top:14%;right:4%;width:10%;height:8%;object-fit:contain;filter:brightness(0) invert(1)}
  .installed-side{position:absolute;z-index:3;top:21%;height:44%;width:6%;object-fit:fill;opacity:.85;pointer-events:none}.installed-side.left{left:0}.installed-side.right{right:0;transform:scaleX(-1)}
  .installed-top{position:absolute;z-index:4;top:14%;left:0;width:100%;height:13%;object-fit:fill;pointer-events:none}.installed-bottom{position:absolute;z-index:4;bottom:15%;left:0;width:100%;height:25%;object-fit:fill;pointer-events:none}
  .installed-corner{position:absolute;z-index:5;bottom:20%;width:26%;height:18%;object-fit:contain;pointer-events:none}.installed-corner.left{left:0;transform:scaleX(-1)}.installed-corner.right{right:0}.installed-complete-line{position:absolute;z-index:5;bottom:14%;left:0;width:100%;height:2%;object-fit:fill}
  .installed-tab{position:absolute;z-index:5;bottom:13%;left:18%;width:64%;height:6%;object-fit:fill}.installed-compat{position:absolute;z-index:6;bottom:14%;left:20%;right:20%;overflow:hidden;color:#fff;font-size:6px;font-weight:800;text-align:center;text-shadow:0 1px 2px #000;white-space:nowrap}
  .installed-pips{position:absolute;z-index:6;bottom:4%;left:20%;right:20%;display:flex;justify-content:center;gap:1px;height:4%}.installed-pips img{width:8%;height:100%;object-fit:contain}.installed-pips img.active{filter:drop-shadow(0 0 2px #41caff)}
  .mod-card-remove{position:absolute;z-index:8;right:-7px;top:-7px;width:20px;height:20px;padding:0;border:1px solid #80909b;border-radius:50%;background:#101820;color:#fff;font-size:14px;line-height:17px;cursor:pointer}.mod-card-remove:hover{background:#8c2734}
  .mod-card-edit{position:absolute;z-index:8;left:-7px;top:-7px;height:20px;padding:0 6px;border:1px solid #80909b;border-radius:10px;background:#101820;color:#dce7ee;font-size:8px;font-weight:800;letter-spacing:.35px;cursor:pointer}.mod-card-edit:hover{border-color:var(--app-focus);color:var(--app-focus)}
  .expanded-mod-preview{position:fixed;inset:auto;margin:0;z-index:9999;display:block;width:var(--popup-width);height:var(--popup-height);overflow:hidden;padding:0;background:transparent;border:0;filter:drop-shadow(0 8px 12px #000b);pointer-events:none;opacity:0;transform:scale(var(--from-scale-x),var(--from-scale-y));transform-origin:center;transition:opacity .16s ease-out,transform .28s cubic-bezier(.18,.78,.26,1);will-change:transform,opacity}
  .expanded-mod-preview:popover-open{opacity:1;transform:scale(1)}
  @starting-style{.expanded-mod-preview:popover-open{opacity:0;transform:scale(var(--from-scale-x),var(--from-scale-y))}}
  /* Convert the source canvas's 16.6% transparent top margin into the preview
     box's coordinate space. The face is 2.3× taller than the visible preview. */
  .expanded-card-face{position:absolute;top:-24.85%;left:0;width:100%;height:var(--card-canvas-height);overflow:hidden;background:transparent;isolation:isolate;color:#fff;container-type:inline-size}
  .expanded-background{position:absolute;z-index:0;top:2.17%;left:0;width:100%;height:var(--background-canvas-height);object-fit:fill}
  /* Art aligns to the visible frame aperture, not the transparent card canvas. */
  .expanded-art{position:absolute;z-index:1;top:calc(16.6% + 5px);left:3%;width:94%;height:44.7%;object-fit:cover;filter:brightness(1) saturate(1);mask-image:linear-gradient(#000 94%,transparent)}
  /* Repeat the checker Background as the game's light art shader layer. */
  .expanded-shader{position:absolute;z-index:2;top:2.17%;left:0;width:100%;height:var(--background-canvas-height);object-fit:fill;opacity:.08;mix-blend-mode:multiply;pointer-events:none}
  .expanded-title{position:absolute;z-index:5;top:61%;left:9%;right:9%;overflow:hidden;color:var(--tier);font-size:clamp(9px,7cqw,18px);font-weight:650;line-height:1.15;text-align:center;text-shadow:0 2px 4px #000;white-space:nowrap;text-overflow:ellipsis}
  .expanded-stats{position:absolute;z-index:5;top:66%;left:9%;right:9%;display:grid;gap:1px;max-height:12%;overflow:hidden;color:#f4f3ef;font-size:clamp(5px,4cqw,11px);line-height:1.02;text-align:center;text-shadow:0 2px 4px #000}.expanded-stats span{display:block;white-space:pre-line;overflow-wrap:anywhere}
  /* Galvanized Scope's portrait layout is wider and gives its long effects
     their own text block between the short art window and footer. */
  .family-galvanized .expanded-art{top:19%;left:10%;width:80%;height:20%;object-fit:cover}
  .family-galvanized .expanded-background,.family-galvanized .expanded-shader{filter:brightness(.58) saturate(.55)}
  .family-galvanized .expanded-title{top:40.5%}
  .family-galvanized .expanded-stats{top:45.2%;left:8%;right:8%;max-height:22%;font-size:clamp(10px,5.7cqw,16px);line-height:1.1;gap:0}
  .expanded-back{position:absolute;z-index:4;top:20%;right:3%;width:18%;height:5%;object-fit:fill}.expanded-drain{position:absolute;z-index:5;top:20.6%;right:9%;width:6%;color:#fff;font-size:12px;font-weight:800;text-align:center;text-shadow:0 1px 3px #000}.expanded-polarity{position:absolute;z-index:5;top:20.4%;right:3.5%;width:5%;height:4%;object-fit:contain;filter:brightness(0) invert(1)}
  .expanded-side{position:absolute;z-index:3;top:31%;height:34%;width:6%;object-fit:fill;opacity:.8}.expanded-side.left{left:0}.expanded-side.right{right:0;transform:scaleX(-1)}
  .expanded-top{position:absolute;z-index:4;top:14.5%;left:0;width:100%;height:12.5%;object-fit:fill;pointer-events:none}.expanded-bottom{position:absolute;z-index:4;top:62%;left:0;width:100%;height:25%;object-fit:fill;pointer-events:none}
  /* Galvanized's taller crest and shallow U-border are sized independently. */
  .family-galvanized .expanded-top{top:17.5%;left:-39%;width:178%;height:auto;object-fit:contain}
  .family-galvanized .expanded-bottom{top:51.5%;left:-39%;width:178%;height:34.5%;object-fit:fill}
  .family-galvanized .expanded-side{top:18%;height:49%;width:6%}
  .expanded-corner{position:absolute;z-index:5;top:70%;width:25%;height:10%;object-fit:contain;pointer-events:none}.expanded-corner.left{left:0;transform:scaleX(-1)}.expanded-corner.right{right:0}.expanded-complete-line{position:absolute;z-index:5;top:77%;left:0;width:100%;height:1.5%;object-fit:fill}
  .family-galvanized .expanded-corner{top:76%;width:3%;height:1.3%}.family-galvanized .expanded-corner.left{left:4%;transform:none}.family-galvanized .expanded-corner.right{right:4%}
  .expanded-tab{position:absolute;z-index:5;top:72%;left:8%;width:84%;height:5%;object-fit:fill}.expanded-compat{position:absolute;z-index:6;top:73.2%;left:10%;right:10%;color:#fff;font-size:clamp(5px,6cqw,14px);font-weight:800;text-align:center;text-shadow:0 1px 2px #000;text-transform:uppercase}
  .expanded-pips{position:absolute;z-index:6;top:79%;left:20%;right:20%;display:flex;justify-content:center;gap:2px;height:2.5%}.expanded-pips img{width:8%;height:100%;object-fit:contain}.expanded-pips img.active{filter:drop-shadow(0 0 2px #41caff)}
  .family-galvanized .expanded-tab{top:68%;left:8%;width:84%;height:5%}
  .family-galvanized .expanded-compat{top:69.5%;font-size:clamp(7px,5cqw,13px)}
  .family-galvanized .expanded-pips{top:76%;left:20%;right:20%;height:2.5%}
  .expanded-rank-note{display:none}
  .expanded-mod-preview{overflow:hidden}
  /* The inventory and installed cards follow the game's wide mod-card shape. */
  .library{width:190px;height:102px;overflow:visible}
  .library .mod-card-face{height:102px;border-radius:4px;background:#111720;box-shadow:0 2px 6px #0009}
  .library .shelf-background{opacity:.9}
  .library .shelf-art{inset:0;height:auto;background:#111720}
  .library .shelf-art img{opacity:.56;filter:saturate(.8) brightness(.78)}
  .library .shelf-copy{top:auto;right:5%;bottom:18%;left:5%;display:block;text-align:center}
  .library .shelf-title{display:-webkit-box;overflow:hidden;-webkit-box-orient:vertical;-webkit-line-clamp:2;line-clamp:2;color:#fff;font-size:10px;line-height:1.05;white-space:normal}
  .library .shelf-stat,.library .shelf-rarity{display:none}
  .library .shelf-backer{top:3px;right:4px;width:33px;height:18px}
  .library .shelf-drain{top:6px;right:25px;width:12px;font-size:8px}
  .library .shelf-polarity{top:5px;right:6px;width:12px;height:12px}
  .library .shelf-pips{right:18%;bottom:4%;left:18%;height:10%;gap:2px}
  .equipped{width:100%;height:88px;overflow:visible}
  .equipped .mod-card-face{height:88px;border-radius:4px;background:#111720}
  .equipped .installed-background{opacity:.88}
  .equipped .installed-art{inset:0;background:#111720}
  .equipped .installed-art img{opacity:.58;filter:brightness(.72) saturate(.8)}
  .equipped .installed-title{top:29%;left:7%;right:7%;font-size:12px;white-space:normal;line-height:1.08}
  .equipped .installed-stats{top:53%;left:7%;right:7%;font-size:9px;white-space:normal;line-height:1.05}
  .equipped .installed-back{top:4%;right:3%;width:21%;height:18%}
  .equipped .installed-drain{top:6%;right:10%;width:8%;font-size:10px}
  .equipped .installed-polarity{top:5%;right:3%;width:7%;height:16%}
  .equipped .installed-side{display:none}
  .equipped .installed-top{top:0;height:18%}
  .equipped .installed-bottom{bottom:0;height:18%}
  .equipped .installed-corner,.equipped .installed-tab,.equipped .installed-compat,.equipped .installed-pips{display:none}
  @media(prefers-reduced-motion:reduce){.expanded-mod-preview{transition:none}}
</style>
