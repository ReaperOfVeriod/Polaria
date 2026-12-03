<script lang="ts">
  import { formatGameText } from '$lib/mod-stat-text';

  type Props = { text: string; class?: string };
  let { text, class: className = '' }: Props = $props();
  const segments = $derived(formatGameText(text));
</script>

<span class={className}>
  {#each segments as segment, index (index)}
    {#if segment.kind === 'icon'}<img class="game-text-icon" src={segment.src} alt={segment.label} title={segment.label}/>
    {:else if segment.kind === 'break'}<br/>
    {:else}{segment.value}{/if}
  {/each}
</span>

<style>
  .game-text-icon{display:inline-block;width:1em;height:1em;object-fit:contain;vertical-align:-.14em;margin:0 .08em}
</style>
