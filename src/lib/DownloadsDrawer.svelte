<script lang="ts">
  import Icon from "./Icon.svelte";
  import type { DownloadTask } from "./types";

  interface Props {
    tasks: DownloadTask[];
    downloadDir: string;
    onPickFolder: () => void;
    onOpenFolder: (path?: string | null) => void;
    onClearCompleted: () => void;
    onClose: () => void;
  }

  let { tasks, downloadDir, onPickFolder, onOpenFolder, onClearCompleted, onClose }: Props = $props();
</script>

<!-- svelte-ignore a11y_click_events_have_key_events a11y_no_noninteractive_element_interactions -->
<div class="modal-backdrop drawer-backdrop" role="presentation" onclick={onClose}>
  <div
    class="drawer glass-pop"
    role="dialog"
    aria-modal="true"
    aria-label="Downloads"
    tabindex="-1"
    onclick={(e) => e.stopPropagation()}
  >
    <header class="drawer-head">
      <h2>Downloads</h2>
      <div class="drawer-actions">
        {#if tasks.some((t) => t.status === "completed")}
          <button class="pill-btn small" onclick={onClearCompleted}>Clear done</button>
        {/if}
        <button class="pill-btn icon-only" onclick={onClose} aria-label="Close downloads">
          <Icon name="close" size={14} />
        </button>
      </div>
    </header>

    <div class="drawer-folder">
      <div class="df-path">
        <Icon name="folder" size={13} />
        <code title={downloadDir}>{downloadDir}</code>
      </div>
      <div class="df-btns">
        <button class="mini-btn" onclick={onPickFolder}>Change…</button>
        <button class="mini-btn" onclick={() => onOpenFolder(downloadDir)}>Open</button>
      </div>
    </div>

    <div class="drawer-body">
      {#if tasks.length === 0}
        <div class="drawer-empty">
          <Icon name="download" size={26} />
          <p>No downloads yet.</p>
          <span>Download any EPUB, PDF, chapter CBZ, or full deduplicated MangaDex volume here.</span>
        </div>
      {:else}
        {#each tasks as task (task.id)}
          <div class="task-card">
            <div class="task-top">
              <strong class="task-title">{task.title}</strong>
              <span class="badge badge-accent">{task.format.toUpperCase()}</span>
            </div>

            <div class="bar-track">
              <div
                class={["bar-fill", task.status === "completed" && "done", task.status === "failed" && "err"]}
                style="width: {task.status === 'completed' ? 100 : Math.max(task.percent, 8)}%;"
              ></div>
            </div>

            <div class="task-foot">
              {#if task.status === "completed"}
                <span class="ok">{task.detail ?? `Saved ${task.localPath ?? ""}`}</span>
                {#if task.localPath}
                  <button class="open-mini" onclick={() => onOpenFolder(task.localPath)}>
                    Show
                  </button>
                {/if}
              {:else if task.status === "failed"}
                <span class="err-text">{task.error ?? "Download failed"}</span>
              {:else}
                <span>{task.detail ?? `Downloading… ${Math.round(task.percent)}%`}</span>
              {/if}
            </div>
          </div>
        {/each}
      {/if}
    </div>
  </div>
</div>

<style>
  .drawer-backdrop {
    justify-content: flex-end;
    padding: 14px;
  }

  .drawer {
    width: min(410px, 100%);
    height: 100%;
    display: flex;
    flex-direction: column;
    padding: 18px;
    animation: slideLeft 180ms cubic-bezier(0.2, 0.8, 0.2, 1);
  }

  @keyframes slideLeft {
    from { opacity: 0; transform: translateX(18px); }
    to { opacity: 1; transform: translateX(0); }
  }

  .drawer-head {
    display: flex;
    align-items: center;
    justify-content: space-between;
    margin-bottom: 12px;
  }

  .drawer-head h2 {
    font-size: 16.5px;
    font-weight: 700;
  }

  .drawer-actions {
    display: flex;
    align-items: center;
    gap: 8px;
  }

  .small {
    height: 28px;
    font-size: 11.5px;
  }

  .drawer-folder {
    display: flex;
    align-items: center;
    justify-content: space-between;
    gap: 8px;
    padding: 8px 10px;
    border-radius: 10px;
    background: color-mix(in srgb, var(--text) 5%, transparent);
    border: 1px solid var(--border);
    margin-bottom: 12px;
  }

  .df-path {
    display: flex;
    align-items: center;
    gap: 6px;
    min-width: 0;
    color: var(--muted);
  }

  .df-path code {
    font-family: ui-monospace, monospace;
    font-size: 11px;
    color: var(--text);
    white-space: nowrap;
    overflow: hidden;
    text-overflow: ellipsis;
  }

  .df-btns {
    display: flex;
    align-items: center;
    gap: 5px;
    flex-shrink: 0;
  }

  .mini-btn,
  .open-mini {
    height: 22px;
    padding: 0 8px;
    border-radius: 999px;
    font-size: 11px;
    font-weight: 600;
    color: var(--accent-text);
    background: color-mix(in srgb, var(--accent) 15%, transparent);
  }

  .drawer-body {
    flex: 1;
    overflow-y: auto;
    display: flex;
    flex-direction: column;
    gap: 10px;
  }

  .drawer-empty {
    margin: auto 0;
    text-align: center;
    color: var(--muted);
    display: flex;
    flex-direction: column;
    align-items: center;
    gap: 6px;
    padding: 20px;
  }

  .drawer-empty p {
    color: var(--text);
    font-weight: 600;
  }

  .drawer-empty span {
    font-size: 12px;
  }

  .task-card {
    padding: 12px;
    border-radius: 12px;
    background: color-mix(in srgb, var(--text) 5%, transparent);
    border: 1px solid var(--border);
    display: flex;
    flex-direction: column;
    gap: 8px;
  }

  .task-top {
    display: flex;
    align-items: center;
    justify-content: space-between;
    gap: 8px;
  }

  .task-title {
    font-size: 13px;
    white-space: nowrap;
    overflow: hidden;
    text-overflow: ellipsis;
  }

  .bar-track {
    height: 4px;
    border-radius: 999px;
    background: color-mix(in srgb, var(--text) 12%, transparent);
    overflow: hidden;
  }

  .bar-fill {
    height: 100%;
    background: var(--accent-fill);
    transition: width 180ms ease;
  }

  .bar-fill.done {
    background: var(--ok);
  }

  .bar-fill.err {
    background: var(--bad);
  }

  .task-foot {
    display: flex;
    align-items: center;
    justify-content: space-between;
    gap: 8px;
    font-size: 11.5px;
    color: var(--muted);
  }

  .task-foot span {
    white-space: nowrap;
    overflow: hidden;
    text-overflow: ellipsis;
  }

  .ok {
    color: var(--ok-text);
  }

  .err-text {
    color: var(--bad-text);
  }
</style>
