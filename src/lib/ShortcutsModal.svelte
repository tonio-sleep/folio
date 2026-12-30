<script lang="ts">
  import Icon from "./Icon.svelte";

  interface Props {
    onClose: () => void;
  }
  let { onClose }: Props = $props();

  const rows: [string[], string][] = [
    [["/"], "Focus global search bar"],
    [["G"], "Toggle group by source in gallery"],
    [["F"], "Toggle Favorites view"],
    [["D"], "Open Downloads drawer"],
    [["Ctrl", ","], "Open Settings"],
    [["?"], "Show keyboard shortcuts"],
    [["←", "→"], "Previous / next page in reader"],
    [["Space"], "Next page in manga reader"],
    [["+", "-", "0"], "Zoom in, zoom out, or reset fit"],
    [["Esc"], "Close modal, exit reader, or return to gallery"],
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

    <div class="grid">
      {#each rows as [keys, label]}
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

<style>
  .shortcuts-sheet {
    width: min(480px, 100%);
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

  .grid {
    display: flex;
    flex-direction: column;
    gap: 8px;
  }

  .row {
    display: flex;
    align-items: center;
    justify-content: space-between;
    gap: 12px;
    padding: 7px 10px;
    border-radius: 10px;
    background: color-mix(in srgb, var(--text) 4%, transparent);
  }

  .label {
    font-size: 13px;
    color: var(--text);
  }

  .keys {
    display: inline-flex;
    align-items: center;
    gap: 4px;
  }
</style>
