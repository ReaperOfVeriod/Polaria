<script lang="ts">
  import ModCardFace from '$lib/ModCardFace.svelte';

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
    displayStats?: string[];
    maxRankOverride?: number;
    drainOverride?: number;
  };

  let { mod, rank, variant, equipped = false, onActivate, onRemove, onEdit, onDragStart, onDragEnd, displayStats, maxRankOverride, drainOverride }: Props = $props();
  let previewOpen = $state(false);
  let previewStyle = $state('');
  let previewElement: HTMLDivElement | undefined = $state();
  let closePreviewTimer: ReturnType<typeof setTimeout> | undefined;
  let suppressActivateUntil = 0;
  let dragClickTimer: ReturnType<typeof setTimeout> | undefined;

  const isRivenMod = $derived(/riven mod$/i.test(mod.name) || mod.rarity.toUpperCase() === 'RIVEN');
  const rarityTier = $derived(({
    COMMON: 'Bronze',
    UNCOMMON: 'Silver',
    RARE: 'Gold',
    LEGENDARY: 'Legendary',
    RIVEN: 'Riven'
  } as Record<string, string>)[mod.rarity.toUpperCase()] ?? 'Gold');
  const specialFamily = $derived(mod.name.startsWith('Galvanized ') ? 'Galvanized' : mod.name.startsWith('Amalgam ') ? 'Amalgam' : '');
  const assetFamily = $derived(specialFamily || (isRivenMod ? 'Riven' : rarityTier));
  const familyBackground = $derived(`${assetFamily}Background.png`);
  const familyTop = $derived(`${assetFamily}FrameTop.png`);
  const familyBottom = $derived(`${assetFamily === 'Riven' ? 'Silver' : assetFamily}FrameBottom.png`);
  const familySide = $derived(`${assetFamily}SideLight.png`);
  const cornerTier = $derived(assetFamily === 'Amalgam' ? 'Amalgam' : assetFamily === 'Riven' || assetFamily === 'Galvanized' ? 'Silver' : assetFamily);
  const familyCorners = $derived(specialFamily === 'Galvanized' ? 'GalvanizedBottomLight.png' : `${cornerTier}CornerLights.png`);
  const familyBacker = $derived(`${assetFamily === 'Amalgam' || assetFamily === 'Galvanized' ? 'Silver' : assetFamily}TopRightBacker.png`);
  const familyTab = $derived(`${assetFamily === 'Galvanized' || assetFamily === 'Amalgam' ? 'Silver' : assetFamily}LowerTab.png`);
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
  const maxRank = $derived(maxRankOverride ?? (isRivenMod ? 8 : mod.maxRank));
  const stats = $derived(displayStats ?? (mod.rankStats[Math.min(Math.max(0, rank), mod.rankStats.length - 1)] ?? []).map(formatStat));
  const drain = $derived(drainOverride ?? (isRivenMod ? 10 + Math.max(0, rank) : Math.abs(mod.baseDrain) + Math.max(0, rank)));
  const drainText = $derived(mod.baseDrain < 0 ? `+${drain}` : String(drain));
  const pips = $derived(Array.from({ length: Math.min(10, Math.max(0, maxRank)) }, (_, index) => index));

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
    const canvasRatio = 374 / 252;
    // Keep family previews close in apparent size at the same hover position.
    // Galvanized retains its wider shape, but should not grow much larger than
    // a regular card.
    const popupWidth = Math.min(isGalvanized ? 230 : 220, window.innerWidth * 0.3, window.innerHeight * 0.72 / canvasRatio);
    const popupHeight = popupWidth * canvasRatio;
    const left = Math.min(Math.max(8, rect.left + (rect.width - popupWidth) / 2), window.innerWidth - popupWidth - 8);
    const top = Math.min(Math.max(8, rect.top + (rect.height - popupHeight) / 2), window.innerHeight - popupHeight - 8);
    previewStyle = `left:${left}px;top:${top}px;--popup-width:${popupWidth}px;--popup-height:${popupHeight}px;--from-scale-x:${rect.width / popupWidth};--from-scale-y:${rect.height / popupHeight}`;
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

  function removeWithContextMenu(event: MouseEvent) {
    if (variant !== 'equipped' || !onRemove) return;
    event.preventDefault();
    onRemove();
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
  oncontextmenu={removeWithContextMenu}
>
  <button
    type="button"
    class="mod-card-face"
    aria-label={`${mod.name}, ${mod.rarity.toLowerCase()}, rank ${rank} of ${maxRank}, ${stats.join(', ')}`}
    aria-disabled={equipped}
    draggable={variant === 'library' && !equipped}
    ondragstart={startDrag}
    ondragend={finishDrag}
    onclick={(event) => activate(event)}
  >
    {#if variant === 'library'}
      <span class="shelf-art"><img src={mod.imageUrl} alt="" loading="lazy" onerror={(event) => (event.currentTarget as HTMLImageElement).hidden = true}/></span>
      <img class="shelf-tab" src={`/mod-assets/${familyTab}`} alt=""/>
      <span class="shelf-copy">
        <span class="shelf-title">{mod.name}</span>
        <span class="shelf-stat">{stats.join(' · ') || 'No listed stat'}</span>
        <span class="shelf-rarity">{mod.rarity}</span>
      </span>
      <img class="shelf-backer" src={`/mod-assets/${familyBacker}`} alt=""/>
      <span class="shelf-drain">{drainText}</span>
      {#if polarityFile}<img class="shelf-polarity" src={`/mod-assets/polarities/${polarityFile}.png`} alt=""/>{/if}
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

  {#if variant === 'library'}
    <span class="shelf-pips">{#each pips as pip}<img class:active={pip < rank} src={`/mod-assets/RankSlot${pip < rank ? 'Active' : 'Empty'}.png`} alt=""/>{/each}</span>
    <img class="shelf-frame-top" src={`/mod-assets/${familyTop}`} alt=""/>
    <img class="shelf-frame-bottom" src={`/mod-assets/${familyBottom}`} alt=""/>
  {/if}

  {#if onRemove && variant === 'equipped'}
    <button class="mod-card-remove" aria-label={`Remove ${mod.name}`} onclick={onRemove}>×</button>
  {/if}
  {#if onEdit && variant === 'equipped'}
    <button class="mod-card-edit" aria-label={`Edit ${mod.name}`} onclick={onEdit}>EDIT</button>
  {/if}

  {#if previewOpen}
    <div class="expanded-mod-preview" bind:this={previewElement} popover="manual" style={previewStyle} aria-hidden="true">
      <ModCardFace {mod} {rank} {displayStats} {maxRankOverride} {drainOverride}/>
    </div>
  {/if}
</div>

<style>
  .mod-card-host{--tier:#dfdfdf;--card-w:128px;--card-h:256px;position:relative;display:block;width:100%;min-width:0;overflow:visible}
  .mod-card-host.rarity-common{--tier:#ca9a87}.mod-card-host.rarity-uncommon{--tier:#dfdfdf}.mod-card-host.rarity-rare{--tier:#feebc1}.mod-card-host.rarity-legendary{--tier:#dfdfdf}.mod-card-host.rarity-riven,.mod-card-host.family-riven{--tier:#ac83d5}
  .mod-card-host.family-galvanized{--tier:#dfdfdf}.mod-card-host.family-amalgam{--tier:#dfdfdf}
  .mod-card-host img{-webkit-user-drag:none;user-select:none;pointer-events:none}
  .mod-card-face{position:relative;display:block;width:100%;height:100%;overflow:hidden;padding:0;border:0;background:transparent;color:#fff;text-align:left;cursor:grab}
  .mod-card-face:active{cursor:grabbing}.mod-card-face[aria-disabled="true"]{cursor:default}
  .library{width:88px;height:164px;overflow:visible}
  .library .mod-card-face{height:164px;display:block;background:#0b1017;border:1px solid color-mix(in srgb,var(--tier) 70%,#1d252c);box-shadow:0 2px 8px #0008}
  .shelf-art{position:absolute;z-index:1;inset:0;display:block;overflow:hidden;background:#10171e}.shelf-art::after{content:"";position:absolute;inset:0;pointer-events:none;background:linear-gradient(180deg,rgba(6,10,14,.08) 0%,rgba(6,10,14,0) 48%,rgba(6,10,14,.88) 100%)}.shelf-art img{width:100%;height:100%;object-fit:cover;filter:none;opacity:1}
  .shelf-tab{position:absolute;z-index:3;bottom:10%;left:8.35%;width:83.3%;height:auto;object-fit:contain;pointer-events:none}
  .shelf-copy{position:absolute;z-index:2;top:60%;left:8%;right:8%;bottom:21%;display:grid;grid-template-rows:auto minmax(0,1fr) auto;gap:3px;min-width:0;padding:0 2px;text-align:center}
  .shelf-title{overflow:hidden;color:#f1eee8;font-size:8px;font-weight:700;line-height:1.1;text-overflow:ellipsis;white-space:nowrap;text-shadow:0 1px 3px #000}
  .shelf-stat{display:-webkit-box;overflow:hidden;-webkit-box-orient:vertical;-webkit-line-clamp:2;line-clamp:2;color:#fff;font-size:7px;line-height:1.1;text-shadow:0 1px 3px #000}
  .shelf-rarity{align-self:end;color:var(--tier);font-size:6px;font-weight:800;letter-spacing:.3px;text-transform:uppercase;text-shadow:0 1px 2px #000}
  .shelf-backer{position:absolute;z-index:4;right:5px;top:6px;width:42px;height:24px;object-fit:fill}.shelf-drain{position:absolute;z-index:5;right:27px;top:10px;width:17px;color:#fff;font-size:8px;font-weight:800;text-align:center;text-shadow:0 1px 2px #000}.shelf-polarity{position:absolute;z-index:5;right:8px;top:9px;width:13px;height:13px;object-fit:contain;filter:brightness(0) invert(1)}
  .shelf-pips{position:absolute;z-index:8;right:16%;bottom:1%;left:30%;display:flex;justify-content:center;gap:1px;height:10px;pointer-events:none}.shelf-pips img{width:8%;height:100%;object-fit:contain}.shelf-pips img.active{filter:drop-shadow(0 0 2px #41caff)}
  .shelf-frame-top,.shelf-frame-bottom{position:absolute;z-index:6;left:-2.5%;width:105%;height:auto;max-width:none;object-fit:contain;pointer-events:none}.shelf-frame-top{top:1%;z-index:7}.shelf-frame-bottom{bottom:-1%;z-index:6}
  /* Galvanized source frames have much wider transparent side margins than standard rarity frames. */
  .family-galvanized .shelf-frame-top{top:1%;left:50%;width:210%;transform:translateX(-50%)}.family-galvanized .shelf-frame-bottom{left:50%;bottom:-25%;width:210%;transform:translateX(-50%)}
  .shelf-equipped{position:absolute;z-index:7;right:5px;bottom:5px;padding:2px 4px;background:#091018e8;border:1px solid #73808b;color:#d4dde5;font-size:7px;letter-spacing:.3px}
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
  .expanded-mod-preview{position:fixed;inset:auto;margin:0;z-index:9999;display:block;width:var(--popup-width);height:var(--popup-height);overflow:visible;padding:0;background:transparent;border:0;filter:drop-shadow(0 8px 12px #000b);pointer-events:none;opacity:0;transform:scale(var(--from-scale-x),var(--from-scale-y));transform-origin:center;transition:opacity .16s ease-out,transform .28s cubic-bezier(.18,.78,.26,1);will-change:transform,opacity}
  .expanded-mod-preview:popover-open{opacity:1;transform:scale(1)}
  @starting-style{.expanded-mod-preview:popover-open{opacity:0;transform:scale(var(--from-scale-x),var(--from-scale-y))}}
  /* The inventory and installed cards follow the game's wide mod-card shape. */
  .library{width:190px;height:102px;overflow:visible}
  .library .mod-card-face{height:102px;border-radius:4px;background:#111720;box-shadow:0 2px 6px #0009}
  .library .shelf-copy{top:auto;right:5%;bottom:14%;left:5%;display:block;text-align:center}
  .library .shelf-copy{z-index:4}
  .library .shelf-title{display:-webkit-box;overflow:hidden;-webkit-box-orient:vertical;-webkit-line-clamp:2;line-clamp:2;color:#fff;font-size:10px;line-height:1.05;white-space:normal}
  .library .shelf-stat,.library .shelf-rarity{display:none}
  .library .shelf-backer{top:3px;right:4px;width:33px;height:18px}
  .library .shelf-drain{top:6px;right:25px;width:12px;font-size:8px}
  .library .shelf-polarity{top:5px;right:6px;width:12px;height:12px}
  .library .shelf-pips{right:18%;bottom:14px;left:18%;height:10px;gap:2px}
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
