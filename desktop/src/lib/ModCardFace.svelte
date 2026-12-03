<script lang="ts">
  import { formatModStat, plainModStat } from '$lib/mod-stat-text';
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
    displayStats?: string[];
    maxRankOverride?: number;
    drainOverride?: number;
  };

  let { mod, rank, displayStats, maxRankOverride, drainOverride }: Props = $props();

  const isRiven = $derived(/riven mod$/i.test(mod.name) || mod.rarity.toUpperCase() === 'RIVEN');
  const rarityFamily = $derived(isRiven ? 'Riven' : ({
    COMMON: 'Bronze',
    UNCOMMON: 'Silver',
    RARE: 'Gold',
    LEGENDARY: 'Legendary'
  } as Record<string, string>)[mod.rarity.toUpperCase()] ?? 'Gold');
  const specialFamily = $derived(mod.name.startsWith('Galvanized ') ? 'Galvanized' : mod.name.startsWith('Amalgam ') ? 'Amalgam' : '');
  const family = $derived(specialFamily || rarityFamily);
  const familyBackground = $derived(`${family}Background.png`);
  const familyTop = $derived(`${family}FrameTop.png`);
  const assetFamilyDir = $derived(`/mod-assets/warframemaker/${family}/`);
  const familySide = $derived(`${family === 'Amalgam' ? 'LegendarySideLight' : family}SideLight.png`);
  const sharedFamily = $derived(family === 'Amalgam' || family === 'Galvanized' ? 'Silver' : family);
  const familyBacker = $derived(`${sharedFamily}TopRightBacker.png`);
  const familyTab = $derived(`${sharedFamily}LowerTab.png`);
  const visualTier = $derived(isRiven ? 'Riven' : specialFamily || mod.rarity);
  const sideWidth = $derived(`${family === 'Galvanized' ? 32 / 252 * 100 : 16 / 252 * 100}%`);
  const familyTextColor = $derived(({
    COMMON: '#d4907a',
    UNCOMMON: '#ffffff',
    RARE: '#f8edc8',
    LEGENDARY: '#ffffff',
    RIVEN: '#bb88e8'
  } as Record<string, string>)[visualTier.toUpperCase()] ?? '#ffffff');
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
  const maxRank = $derived(maxRankOverride ?? (isRiven ? 8 : mod.maxRank));
  const rawStats = $derived(displayStats ?? (mod.rankStats[Math.min(Math.max(0, rank), mod.rankStats.length - 1)] ?? []));
  const stats = $derived(rawStats.map(plainModStat));
  const richStats = $derived(rawStats.map(formatModStat));
  const drain = $derived(drainOverride ?? (isRiven ? 10 + Math.max(0, rank) : Math.abs(mod.baseDrain) + Math.max(0, rank)));
  const drainText = $derived(mod.baseDrain < 0 ? `+${drain}` : String(drain));
  const pips = $derived(Array.from({ length: Math.min(10, Math.max(0, rank)) }, (_, index) => index));

  function syncArtworkBoundary(card: HTMLElement) {
    const wrapper = card.querySelector<HTMLElement>('.icon-wrapper');
    const text = card.querySelector<HTMLElement>('.card-body-text');
    const icon = card.querySelector<HTMLImageElement>('.icon');
    if (!wrapper || !text || !icon) return;

    const cardHeight = card.offsetHeight;
    if (!cardHeight) return;
    const cardRect = card.getBoundingClientRect();
    const textInset = 8 * (card.clientWidth / 380);
    const clipY = text.textContent?.trim()
      ? Math.max(text.offsetTop - textInset, 0)
      : cardHeight;
    card.style.setProperty('--text-background-start', `${(clipY / cardHeight) * 100}%`);
    const iconTop = 0.355 * cardHeight;
    wrapper.style.top = '0px';
    wrapper.style.height = `${Math.max(0, clipY)}px`;
    icon.style.top = `${iconTop}px`;

    if (!icon.complete || !icon.naturalWidth) return;
    const iconRect = icon.getBoundingClientRect();
    const iconSize = iconRect.height;
    const iconTopEdge = iconRect.top - cardRect.top;
    const visibleBottom = Math.min(clipY, iconTopEdge + iconSize);
    const visibleFraction = Math.max(0, Math.min(1, (visibleBottom - iconTopEdge) / iconSize));
    const fadeEnd = visibleFraction * 100;
    icon.style.setProperty('--icon-fade-start', `${Math.max(0, fadeEnd - 2)}%`);
    icon.style.setProperty('--icon-fade-end', `${fadeEnd}%`);

    // Keep the source's measured edge fade without its radial color wash;
    // that wash darkened the artwork in the marked regions.
  }

  function observeArtworkBoundary(card: HTMLElement) {
    const text = card.querySelector<HTMLElement>('.card-body-text');
    if (!text) return;
    const update = () => syncArtworkBoundary(card);
    const observer = new ResizeObserver(update);
    observer.observe(card);
    observer.observe(text);
    update();
    document.fonts?.ready.then(update);
    return {
      destroy() {
        observer.disconnect();
      }
    };
  }
</script>

  <article
  class="mod-card family-{family.toLowerCase()} rarity-{mod.rarity.toLowerCase()} {family === 'Galvanized' ? 'mod-card--galvanized' : family === 'Amalgam' ? 'mod-card--amalgam' : family === 'Riven' ? 'mod-card--riven' : ''}"
  aria-label={`${mod.name}, rank ${rank} of ${mod.maxRank}, ${stats.join(', ')}, ${mod.compatibility} mod`}
  style={`--side-width:${sideWidth};--card-text-color:${familyTextColor}`}
  use:observeArtworkBoundary
>
  <img class="card-bg" src={`${assetFamilyDir}${familyBackground}`} alt=""/>
  <img class="card-layer card-lower-tab" src={`${assetFamilyDir}${familyTab}`} alt=""/>
  <div class="icon-wrapper" aria-hidden="true">
    <img class="icon" src={mod.imageUrl} alt="" loading="lazy" onload={(event) => syncArtworkBoundary((event.currentTarget as HTMLImageElement).closest('.mod-card') as HTMLElement)} onerror={(event) => (event.currentTarget as HTMLImageElement).hidden = true}/>
  </div>
  <img class="card-layer card-side-light card-side-right" src={`${assetFamilyDir}${familySide}`} alt=""/>
  <img class="card-layer card-side-light card-side-left" src={`${assetFamilyDir}${familySide}`} alt=""/>
  <img class="card-layer card-top-right-backer" class:card-top-right-backer--multi={family === 'Riven' || drainText.length > 1} src={`${assetFamilyDir}${familyBacker}`} alt=""/>
  <img class="card-layer card-frame-top" src={`${assetFamilyDir}${familyTop}`} alt=""/>
  <img class="card-bg card-text-backdrop" src={`${assetFamilyDir}${familyBackground}`} alt=""/>
  <div class="card-cost" aria-label={`Drain ${drain}`}>{drainText}</div>
  {#if polarityFile}<img class="polarity" src={`/mod-assets/polarities/${polarityFile}.png`} alt=""/>{/if}
  <div class="card-body-text">
    <div class="card-name">{mod.name}</div>
    <div class="card-effect">{#each richStats as stat, i}{#if i}<br/>{/if}{#each stat as segment}{#if segment.kind === 'icon'}<img class="damage-type-icon" src={segment.src} alt={segment.label} title={segment.label}/>{:else if segment.kind === 'break'}<br/>{:else}<span>{segment.value}</span>{/if}{/each}{/each}</div>
  </div>
  <div class="card-item-type">{mod.compatibility}</div>
  <div class="card-rank" aria-label={`Rank ${rank} of ${maxRank}`}>
    <div class="rank-slots">
      {#each pips as pip (pip)}
        <img class="rank-slot-icon" src="/mod-assets/warframemaker/RankAssets/RankSlotActive.png" alt=""/>
      {/each}
    </div>
    <img class="rank-line" src="/mod-assets/warframemaker/RankAssets/RankCompleteLine.png" alt=""/>
  </div>
</article>

<style>
  .mod-card{container-type:inline-size;isolation:isolate;position:relative;width:100%;height:auto;aspect-ratio:252/374;display:block;filter:none;background:none;overflow:visible;color:#fff}
  .card-layer,.polarity{position:absolute;height:auto;pointer-events:none}
  .card-bg{display:block;position:absolute;inset:0 auto auto 0;z-index:0;width:100%;height:auto;object-fit:fill}
  .card-text-backdrop{z-index:5;clip-path:inset(var(--text-background-start,58%) 0 0);pointer-events:none}
  .card-lower-tab{z-index:1;width:83.3%;left:50%;bottom:10%;transform:translateX(-50%)}
  .icon-wrapper{position:absolute;top:0;left:0;width:100%;height:100%;overflow:hidden;pointer-events:none;z-index:2}
  .icon{position:absolute;top:35.5%;left:50%;transform:translate(-50%,-50%) scale(1.02,1.05);width:94%;aspect-ratio:1;object-fit:cover;mask-image:linear-gradient(to bottom,#000 var(--icon-fade-start,98%),transparent var(--icon-fade-end,100%));-webkit-mask-image:linear-gradient(to bottom,#000 var(--icon-fade-start,98%),transparent var(--icon-fade-end,100%))}
  .card-side-light{z-index:3;width:var(--side-width);top:11%}.card-side-right{right:0}.card-side-left{left:0;transform:scaleX(-1)}
  .card-top-right-backer{z-index:4;width:18%;top:4.3%;right:2.2%;transform:scaleX(1.05) scaleY(1)}
  .card-frame-top{z-index:5;width:111.5%;top:-1.5%;left:50%;transform:translateX(-50%)}
  .card-cost{position:absolute;top:7.9%;right:10.5%;transform:translateY(-50%);z-index:6;font-size:6.85cqw;line-height:1;font-weight:510;color:#fff;text-shadow:0 1px 2px #000}
  .polarity{top:7.8%;right:3.5%;transform:translateY(-50%);width:6.5%;z-index:6;filter:brightness(0) invert(1)}
  .card-body-text{position:absolute;bottom:18.5%;left:50%;transform:translateX(-50%);width:85%;display:flex;flex-direction:column;align-items:center;text-align:center;z-index:6}
  .card-name{width:100%;color:var(--card-text-color);font-size:8.95cqw;font-weight:500;letter-spacing:.5px;line-height:1;overflow-wrap:anywhere}
  .card-effect{width:100%;color:var(--card-text-color);font-size:6.85cqw;letter-spacing:.3px;line-height:1.2;overflow-wrap:anywhere;white-space:pre-wrap}
  .damage-type-icon{display:inline-block;width:1em;height:1em;object-fit:contain;vertical-align:-.14em;margin:0 .06em}
  .card-item-type{position:absolute;bottom:10.8%;left:50%;transform:translateX(-50%);z-index:6;color:var(--card-text-color);font-size:6.85cqw;font-weight:700;letter-spacing:.5px;line-height:1;text-transform:uppercase;white-space:nowrap}
  .card-rank{position:absolute;bottom:1.5%;left:0;width:100%;display:flex;flex-direction:column;align-items:center;z-index:7;pointer-events:none}
  .rank-slots{display:flex;align-items:center;justify-content:center;gap:.8cqw;position:relative;z-index:1;height:4.74cqw}
  .rank-slot-icon{width:4.74cqw;height:4.74cqw;object-fit:contain;flex-shrink:0}.rank-line{width:101.6%;height:auto;margin-top:-3.95cqw}
  .card-top-right-backer--multi{right:2.2%;transform:scaleX(1.05) scaleY(1)}
  .mod-card.family-riven .card-bg{width:100%;height:auto;aspect-ratio:252/374;object-fit:fill;transform:scaleX(1.19)}
  .mod-card.family-riven .card-name{letter-spacing:.1px;margin-bottom:2px}
  .mod-card.family-riven .card-effect{font-size:5.5cqw;line-height:1;letter-spacing:0;white-space:pre-wrap}
  .mod-card.family-amalgam .card-bg{transform:scaleX(1.08)}
  .mod-card.family-amalgam .card-frame-top{top:-1%}.mod-card.family-amalgam .card-top-right-backer{top:6.5%}
  .mod-card.family-amalgam .card-cost,.mod-card.family-amalgam .polarity{top:10.1%}
  .mod-card.family-galvanized .card-bg{height:auto;aspect-ratio:252/374;object-fit:fill;transform:scaleX(1.08)}
  .mod-card.family-galvanized .card-frame-top{top:-1%}.mod-card.family-galvanized .card-top-right-backer{top:6.5%}
  .mod-card.family-galvanized .card-cost,.mod-card.family-galvanized .polarity{top:10.1%}
  .mod-card.family-galvanized .card-side-light{top:8.8%}
  .mod-card.family-galvanized .card-side-right{top:13.5%;right:-1.2%;transform:scaleX(-1)}
  .mod-card.family-galvanized .card-side-left{top:13.5%;left:-1.2%;transform:scaleX(1)}
  .mod-card.family-galvanized .card-body-text{width:94%}
</style>
