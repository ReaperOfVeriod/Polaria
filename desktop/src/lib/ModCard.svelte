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
    onDragStart?: (event: DragEvent) => void;
  };

  let { mod, rank, variant, equipped = false, onActivate, onRemove, onDragStart }: Props = $props();
  let previewOpen = $state(false);
  let previewStyle = $state('');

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
  const cornerTier = $derived(specialFamily === 'Amalgam' ? 'Amalgam' : specialFamily === 'Galvanized' ? 'Gold' : rarityTier);
  const familyCorners = $derived(`${cornerTier}CornerLights.png`);
  const familyBacker = $derived(`${specialFamily === 'Amalgam' ? 'Silver' : specialFamily === 'Galvanized' ? 'Gold' : rarityTier}TopRightBacker.png`);
  const familyTab = $derived(`${specialFamily === 'Galvanized' ? 'Gold' : specialFamily === 'Amalgam' ? 'Silver' : rarityTier}LowerTab.png`);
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
    return value.replace(/<DT_[A-Z0-9_]+_COLOR>/g, '').replace(/\\n/g, ' ').trim();
  }

  function focusout(event: FocusEvent) {
    const host = event.currentTarget as HTMLElement | null;
    if (!host || !event.relatedTarget || !host.contains(event.relatedTarget as Node)) previewOpen = false;
  }

  function showPreview(event: Event) {
    previewOpen = true;
    const rect = (event.currentTarget as HTMLElement).getBoundingClientRect();
    const panelWidth = 470;
    const panelHeight = 530;
    const left = variant === 'library' ? Math.min(Math.max(8, rect.left), window.innerWidth - panelWidth - 8) : Math.min(rect.right + 8, window.innerWidth - panelWidth - 8);
    const requestedTop = variant === 'library' ? rect.top - panelHeight - 8 : rect.top - 32;
    const top = Math.min(Math.max(8, requestedTop), window.innerHeight - Math.min(panelHeight, window.innerHeight - 16) - 8);
    previewStyle = `left:${Math.max(8, left)}px;top:${top}px`;
  }

  function activate() {
    if (!equipped) onActivate?.();
  }
</script>

<div
  class="mod-card-host {variant} {equipped ? 'is-equipped' : ''} rarity-{mod.rarity.toLowerCase()} family-{assetFamily.toLowerCase()}"
  role="group"
  aria-label={`${mod.name} mod card`}
  onmouseenter={showPreview}
  onmouseleave={() => previewOpen = false}
  onfocusin={showPreview}
  onfocusout={focusout}
>
  <button
    type="button"
    class="mod-card-face"
    aria-label={`${mod.name}, ${mod.rarity.toLowerCase()}, rank ${rank} of ${mod.maxRank}, ${stats.join(', ')}`}
    aria-disabled={equipped}
    draggable={variant === 'library' && !equipped}
    ondragstart={(event) => onDragStart?.(event)}
    onclick={activate}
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

  {#if previewOpen}
    <div class="expanded-mod-preview" style={previewStyle} aria-hidden="true">
      <div class="expanded-card-face">
        <img class="expanded-background" src={`/mod-assets/${familyBackground}`} alt=""/>
        <img class="expanded-art" src={mod.imageUrl} alt="" loading="lazy" onerror={(event) => (event.currentTarget as HTMLImageElement).hidden = true}/>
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
      <div class="expanded-rank-note"><b>RANK {rank}/{mod.maxRank}</b><span>{stats.join(' · ') || 'No listed stat'}</span></div>
    </div>
  {/if}
</div>

<style>
  .mod-card-host{--tier:#dfdfdf;--card-w:128px;--card-h:256px;position:relative;display:block;width:100%;min-width:0;overflow:visible}
  .mod-card-host.rarity-common{--tier:#ca9a87}.mod-card-host.rarity-uncommon{--tier:#dfdfdf}.mod-card-host.rarity-rare{--tier:#feebc1}.mod-card-host.rarity-legendary{--tier:#dfdfdf}.mod-card-host.rarity-riven{--tier:#ac83d5}
  .mod-card-host.family-galvanized{--tier:#dfdfdf}.mod-card-host.family-amalgam{--tier:#dfdfdf}
  .mod-card-face{position:relative;display:block;width:100%;height:100%;overflow:hidden;padding:0;border:0;background:transparent;color:#fff;text-align:left;cursor:grab}
  .mod-card-face:active{cursor:grabbing}.mod-card-face[aria-disabled="true"]{cursor:default}
  .library .mod-card-face{height:92px;display:grid;grid-template-columns:62px minmax(0,1fr);align-items:stretch;background:linear-gradient(110deg,#090e14,#101923);border:1px solid color-mix(in srgb,var(--tier) 45%,#68717a);box-shadow:inset 0 0 10px #000b}
  .shelf-background{position:absolute;z-index:0;inset:0;width:100%;height:100%;object-fit:fill;opacity:.72}
  .shelf-art{position:relative;z-index:1;display:grid;place-items:center;overflow:hidden;margin:6px;background:#10171e;border:1px solid color-mix(in srgb,var(--tier) 60%,transparent)}.shelf-art img{width:100%;height:100%;object-fit:cover;filter:saturate(.75) brightness(.8)}
  .shelf-copy{position:relative;z-index:2;display:grid;grid-template-rows:auto minmax(0,1fr) auto;gap:4px;min-width:0;padding:8px 28px 7px 2px}
  .shelf-title{overflow:hidden;color:#f1eee8;font-size:11px;font-weight:700;line-height:1.15;text-overflow:ellipsis;white-space:nowrap;text-shadow:0 1px 3px #000}
  .shelf-stat{display:-webkit-box;overflow:hidden;-webkit-box-orient:vertical;-webkit-line-clamp:2;line-clamp:2;color:#fff;font-size:10px;line-height:1.15;text-shadow:0 1px 3px #000}
  .shelf-rarity{align-self:end;color:var(--tier);font-size:7px;font-weight:800;letter-spacing:.3px;text-transform:uppercase;text-shadow:0 1px 2px #000}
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
  .expanded-mod-preview{position:fixed;z-index:9999;display:grid;grid-template-columns:256px minmax(170px,1fr);gap:10px;width:max-content;max-width:min(500px,80vw);padding:8px;background:linear-gradient(130deg,#171e26,#090d12);border:1px solid color-mix(in srgb,var(--tier) 70%,#66717a);box-shadow:0 18px 38px #000e;pointer-events:none}
  .expanded-card-face{position:relative;width:256px;height:512px;overflow:hidden;background:#111720;isolation:isolate;color:#fff}
  .expanded-background{position:absolute;z-index:0;inset:0;width:100%;height:100%;object-fit:fill}
  .expanded-art{position:absolute;z-index:1;top:17%;left:3%;width:94%;height:43%;object-fit:cover;filter:brightness(.82) saturate(.82);mask-image:linear-gradient(#000 72%,transparent)}
  .expanded-title{position:absolute;z-index:1;top:58%;left:9%;right:9%;overflow:hidden;color:var(--tier);font-size:18px;font-weight:650;line-height:1.15;text-align:center;text-shadow:0 2px 4px #000;white-space:nowrap;text-overflow:ellipsis}
  .expanded-stats{position:absolute;z-index:2;top:63%;left:11%;right:11%;display:grid;gap:3px;max-height:9%;overflow:hidden;color:#f4f3ef;font-size:12px;line-height:1.1;text-align:center;text-shadow:0 2px 4px #000}.expanded-stats span{display:block}
  .expanded-back{position:absolute;z-index:4;top:13%;right:3%;width:18%;height:5%;object-fit:fill}.expanded-drain{position:absolute;z-index:5;top:13.6%;right:9%;width:6%;color:#fff;font-size:12px;font-weight:800;text-align:center;text-shadow:0 1px 3px #000}.expanded-polarity{position:absolute;z-index:5;top:13.5%;right:3.5%;width:5%;height:4%;object-fit:contain;filter:brightness(0) invert(1)}
  .expanded-side{position:absolute;z-index:3;top:21%;height:44%;width:6%;object-fit:fill;opacity:.8}.expanded-side.left{left:0}.expanded-side.right{right:0;transform:scaleX(-1)}
  .expanded-top{position:absolute;z-index:4;top:14%;left:0;width:100%;height:13%;object-fit:fill;pointer-events:none}.expanded-bottom{position:absolute;z-index:4;top:65%;left:0;width:100%;height:25%;object-fit:fill;pointer-events:none}
  .expanded-corner{position:absolute;z-index:5;top:70%;width:25%;height:10%;object-fit:contain;pointer-events:none}.expanded-corner.left{left:0;transform:scaleX(-1)}.expanded-corner.right{right:0}.expanded-complete-line{position:absolute;z-index:5;top:83%;left:0;width:100%;height:1.5%;object-fit:fill}
  .expanded-tab{position:absolute;z-index:5;top:72%;left:8%;width:84%;height:6%;object-fit:fill}.expanded-compat{position:absolute;z-index:6;top:73%;left:10%;right:10%;color:#fff;font-size:11px;font-weight:800;text-align:center;text-shadow:0 1px 2px #000;text-transform:uppercase}
  .expanded-pips{position:absolute;z-index:6;top:82%;left:20%;right:20%;display:flex;justify-content:center;gap:2px;height:2.5%}.expanded-pips img{width:8%;height:100%;object-fit:contain}.expanded-pips img.active{filter:drop-shadow(0 0 2px #41caff)}
  .expanded-rank-note{display:grid;align-content:start;gap:8px;max-width:210px;padding:12px 8px;color:#e4e9ef}.expanded-rank-note b{font-size:11px;color:var(--tier);letter-spacing:.7px}.expanded-rank-note span{font-size:12px;line-height:1.45}
  .expanded-mod-preview{max-height:min(540px,80vh);overflow:auto}
  @media(max-width:900px){.expanded-mod-preview{grid-template-columns:200px minmax(120px,1fr);max-width:75vw}.expanded-card-face{transform:scale(.78);transform-origin:top left;margin-right:-56px;margin-bottom:-112px}}
</style>
