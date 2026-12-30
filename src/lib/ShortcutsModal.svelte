<script lang="ts">
  import Icon from "./Icon.svelte";

  interface Props {
    onClose: () => void;
  }
  let { onClose }: Props = $props();

  const navRows: [string[], string][] = [
    [["Ctrl", "K"], "Open Spotlight Command Palette"],
    [["/"], "Focus global search bar"],
    [["Ctrl", "O"], "Open local EPUB, CBZ, PDF, or TXT file"],
    [["["], "Toggle collapsible Library sidebar"],
    [["G"], "Toggle group by source in gallery"],
    [["V"], "Switch Grid / List gallery view"],
    [["F"], "Toggle Favorites view"],
    [["D"], "Open Downloads drawer"],
    [["Ctrl", ","], "Open Settings"],
    [["?"], "Show keyboard shortcuts"],
  ];

  const readerRows: [string[], string][] = [
    [["←", "→"], "Previous / next page or chapter"],
    [["Space"], "Next page in manga reader"],
    [["[" , "]"], "Previous / next chapter in reader"],
    [["H"], "Toggle Immersive HUD (hide toolbars)"],
    [["B"], "Add bookmark at current page / chapter"],
    [["Ctrl", "F"], "Search full text inside e-book"],
    [["+", "-", "0"], "Zoom in, zoom out, or reset fit"],
    [["F11"], "Toggle fullscreen reading mode"],
    [["Esc"], "Close modal, exit reader, or return"],
  ];
</script>

<!-- svelte-ignore a11y_click_events_have_key_events a11y_no_noninteractive_element_interactions -->
<div class="modal-backdrop" role="presentation" onclick={onClose}>
  <div
    class="modal-sheet glass-pop shortcuts-sheet"
    role="dialog"
    aria-modal="true"
    aria-label="Keyboard shortcuts"
    tabindex="-1"
    onclick={(e) => e.stopPropagation()}
  >
    <div class="head">
      <h2>Keyboard Shortcuts</h2>
      <button class="pill-btn icon-only" onclick={onClose} aria-label="Close shortcuts">
        <Icon name="close" size={14} />
      </button>
    </div>

    <div class="cols">
      <div class="col">
        <h3>Navigation &amp; Search</h3>
        <div class="grid">
          {#each navRows as [keys, label]}
            <div class="row">
              <span class="label">{label}</span>
              <span class="keys">
                {#each keys as k}
                  <span class="kbd">{k}</span>
                {/each}
              </span>
            </div>
          {/each}
        </div>
      </div>

      <div class="col">
        <h3>Studio Reader</h3>
        <div class="grid">
          {#each readerRows as [keys, label]}
            <div class="row">
              <span class="label">{label}</span>
              <span class="keys">
                {#each keys as k}
                  <span class="kbd">{k}</span>
                {/each}
              </span>
            </div>
          {/each}
        </div>
      </div>
    </div>
  </div>
</div>

<style>
  .shortcuts-sheet {
    width: min(760px, 100%);
  }

  .head {
    display: flex;
    align-items: center;
    justify-content: space-between;
    margin-bottom: 14px;
  }

  .head h2 {
    font-size: 16.5px;
    font-weight: 700;
  }

  .cols {
    display: grid;
    grid-template-columns: repeat(2, minmax(0, 1fr));
    gap: 16px;
  }

  .col h3 {
    font-size: 11px;
    font-weight: 700;
    letter-spacing: 0.08em;
    text-transform: uppercase;
    color: var(--muted);
    margin-bottom: 8px;
  }

  .grid {
    display: flex;
    flex-direction: column;
    gap: 6px;
  }

  .row {
    display: flex;
    align-items: center;
    justify-content: space-between;
    gap: 10px;
    padding: 6px 10px;
    border-radius: 9px;
    background: color-mix(in srgb, var(--text) 4%, transparent);
  }

  .label {
    font-size: 12.5px;
    color: var(--text);
  }

  .keys {
    display: inline-flex;
    align-items: center;
    gap: 4px;
    flex-shrink: 0;
  }

  @media (max-width: 680px) {
    .cols {
      grid-template-columns: 1fr;
    }
  }
</style>
