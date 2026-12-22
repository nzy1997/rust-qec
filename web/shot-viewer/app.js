import initWasm, {
  DualRailSession,
  ShotSession,
  presetDualRailCircuit,
  renderQp101Trace,
} from "../../site/static/interactive/pkg/rstim_shot_web.js";
import { jsPDF } from "jspdf";
import { svg2pdf } from "svg2pdf.js";

const root = document.querySelector("#shot-viewer");

if (root) {
  start().catch(showFatalError);
}

async function start() {
  root.insertAdjacentHTML("beforeend", shellMarkup(root.dataset.mode));
  const ui = collectUi();
  const mode = root.dataset.mode;
  if (typeof window !== "undefined" && typeof window.__RSTIM_WASM_BASE64__ === "string") {
    const binary = atob(window.__RSTIM_WASM_BASE64__);
    const bytes = new Uint8Array(binary.length);
    for (let i = 0; i < binary.length; i += 1) bytes[i] = binary.charCodeAt(i);
    await initWasm({ module_or_path: bytes });
  } else {
    await initWasm({ module_or_path: new URL(root.dataset.wasmUrl, window.location.href) });
  }

  const state = {
    mode,
    session: null,
    snapshot: null,
    dualRailSession: null,
    dualRailSnapshot: null,
    stimSource: null,
    qp101Source: null,
    qp101View: null,
    visibility: "private",
    sourceName: mode === "fixed" ? "fixed-circuit.stim" : null,
    selectedEventId: null,
    selectedSpanId: null,
    transform: { x: 28, y: 28, scale: 1 },
    drag: null,
    ui,
  };

  bindControls(state);
  ui.loading.hidden = true;

  if (typeof window !== "undefined") {
    window.__RSTIM_LAB__ = {
      openDualRailPreset: () =>
        openDualRail(state, presetDualRailCircuit(), "dual-rail-3q-lab.stim", { seedDefaultFault: true }),
      openTraceJson: (jsonText, name) => openQp101Trace(state, jsonText, name || "trace.qp101.json"),
      openStim: (stimText, name) => openDualRail(state, stimText, name || "circuit.stim"),
    };
  }

  const queryPreset = new URLSearchParams(window.location.search).get("preset");
  if (mode === "fixed") {
    const response = await fetch(root.dataset.circuitUrl, { cache: "no-cache" });
    if (!response.ok) throw new Error(`Could not load the fixed circuit (${response.status}).`);
    await openInput(state, await response.text(), state.sourceName);
  } else if (root.dataset.initialUrl) {
    const response = await fetch(root.dataset.initialUrl, { cache: "no-cache" });
    if (!response.ok) throw new Error(`Could not load the initial file (${response.status}).`);
    await openInput(state, await response.text(), root.dataset.initialName || "circuit.stim");
  } else if (root.dataset.initialPreset === "dual-rail" || queryPreset === "dual-rail") {
    await openDualRail(state, presetDualRailCircuit(), "dual-rail-3q-lab.stim", { seedDefaultFault: true });
  } else {
    showEmpty(state);
  }
}

function shellMarkup(mode) {
  return `
    <div id="shot-loading" class="shot-loading" role="status">Preparing the circuit laboratory…</div>
    <div id="shot-error" class="shot-alert" role="alert" hidden></div>
    ${mode === "local" ? `<div id="shot-empty" class="shot-empty" hidden>
      <div class="shot-drop-target" id="shot-drop-target">
        <span class="shot-drop-icon" aria-hidden="true">.stim</span>
        <h2>Choose a Stim circuit or QP101 trace</h2>
        <p>Open a <code>.stim</code> circuit for interactive Neutral-Atom / Dual-Rail SWS editing, or a <code>.qp101.json</code> trace for Private/Public inspection. Files stay in this browser.</p>
        <div class="shot-drop-actions">
          <label class="shot-button shot-button-primary" for="shot-file">Open .stim / .qp101.json</label>
          <button class="shot-button" id="shot-launch-dual-rail" type="button">Launch Gu Dual-Rail Lab</button>
        </div>
        <input id="shot-file" type="file" accept=".stim,.json,.txt,text/plain,application/json" hidden>
      </div>
    </div>` : ""}
    <div id="shot-workspace" class="shot-workspace" hidden>
      <div class="shot-toolbar" role="toolbar" aria-label="Shot controls">
        <div class="shot-toolbar-group">
          <button class="shot-button shot-button-primary" id="shot-sample" type="button">Sample</button>
          <button class="shot-button" id="shot-clear" type="button">No-error shot</button>
          <button class="shot-icon-button" id="shot-undo" type="button" title="Undo error edit (Ctrl/Cmd+Z)" aria-label="Undo error edit">↶</button>
          <button class="shot-icon-button" id="shot-redo" type="button" title="Redo error edit (Ctrl/Cmd+Shift+Z)" aria-label="Redo error edit">↷</button>
        </div>
        <div class="shot-toolbar-group shot-toolbar-status" aria-live="polite">
          <span id="shot-base-badge" class="shot-badge">No-error</span>
          <span id="shot-summary">0 errors · 0 detectors</span>
        </div>
        <div class="shot-toolbar-group shot-toolbar-actions">
          <button class="shot-icon-button" id="shot-zoom-out" type="button" title="Zoom out" aria-label="Zoom out">−</button>
          <button class="shot-icon-button" id="shot-zoom-in" type="button" title="Zoom in" aria-label="Zoom in">+</button>
          <button class="shot-button" id="shot-fit" type="button">Fit</button>
          <button class="shot-button" id="shot-focus" type="button" aria-pressed="false">Focus circuit</button>
          <button class="shot-button" id="shot-export-svg" type="button">Export SVG</button>
          <button class="shot-button" id="shot-export-pdf" type="button">Export PDF</button>
          ${mode === "local" ? '<button class="shot-button shot-button-quiet" id="shot-close" type="button">Close circuit</button>' : ""}
        </div>
      </div>
      <section class="shot-view-panel" aria-label="Display filters">
        <strong>View</strong>
        <span class="shot-visibility-group" role="group" aria-label="Erasure visibility perspective">
          <button class="shot-vis-button is-active" id="shot-visibility-private" type="button" aria-pressed="true">Private truth</button>
          <button class="shot-vis-button" id="shot-visibility-public" type="button" aria-pressed="false">Public decoder</button>
        </span>
        <span class="shot-model-group" id="shot-model-group" role="group" aria-label="Hardware erasure model" hidden>
          <button class="shot-vis-button is-active" id="shot-model-stim" type="button" aria-pressed="true">Neutral-Atom / Stim</button>
          <button class="shot-vis-button" id="shot-model-dual-rail" type="button" aria-pressed="false">Gu Dual-Rail</button>
        </span>
        <span class="shot-dr-controls" id="shot-dr-controls" hidden>
          <label>Check
            <select id="shot-dr-policy">
              <option value="round">round</option>
              <option value="twice">twice</option>
              <option value="gate">gate</option>
              <option value="readout">readout</option>
            </select>
          </label>
          <label>Delay
            <select id="shot-dr-delay">
              <option value="0">0t</option>
              <option value="1">1t</option>
              <option value="2">2t</option>
            </select>
          </label>
          <label title="When checked, direct measurement misses vacuum and yields a silent random bit (0[vac]/1[vac]) instead of INVALID"><input id="shot-dr-ro-fn" type="checkbox"> Readout FN</label>
        </span>
        <label><input id="shot-filter-errors" type="checkbox" checked> Noise sites</label>
        <label><input id="shot-filter-measurements" type="checkbox" checked> Measurements</label>
        <label><input id="shot-filter-detectors" type="checkbox" checked> Detectors</label>
        <label><input id="shot-filter-observables" type="checkbox" checked> Observables</label>
        <span class="shot-help">Drag to pan · wheel scrolls the page · use −/+ to zoom · arrow keys pan</span>
        <div id="shot-warnings" class="shot-warnings"></div>
      </section>
      <div class="shot-layout">
        <div class="shot-stage-wrap">
          <div id="shot-stage" class="shot-stage" tabindex="0" aria-label="Circuit diagram. Click a noise site to edit its realized outcome. Focus a measurement, detector, or observable and press Enter to inspect its result.">
            <div id="shot-canvas" class="shot-canvas"></div>
          </div>
          <div id="shot-popover" class="shot-popover" role="dialog" aria-label="Choose realized noise outcome" hidden></div>
        </div>
      <section id="shot-detail" class="shot-panel shot-detail" aria-live="polite">
        <p class="eyebrow">Selection</p>
        <h2>Choose a noise site</h2>
        <p>Click an orange noise box in the circuit to inspect or override that event.</p>
      </section>
      </div>
    </div>`;
}

function collectUi() {
  const find = (id) => document.getElementById(id);
  return {
    loading: find("shot-loading"),
    error: find("shot-error"),
    empty: find("shot-empty"),
    workspace: find("shot-workspace"),
    layout: root.querySelector(".shot-layout"),
    file: find("shot-file"),
    drop: find("shot-drop-target"),
    sample: find("shot-sample"),
    clear: find("shot-clear"),
    undo: find("shot-undo"),
    redo: find("shot-redo"),
    zoomOut: find("shot-zoom-out"),
    zoomIn: find("shot-zoom-in"),
    fit: find("shot-fit"),
    focus: find("shot-focus"),
    exportSvg: find("shot-export-svg"),
    exportPdf: find("shot-export-pdf"),
    close: find("shot-close"),
    badge: find("shot-base-badge"),
    summary: find("shot-summary"),
    warnings: find("shot-warnings"),
    stage: find("shot-stage"),
    canvas: find("shot-canvas"),
    popover: find("shot-popover"),
    detail: find("shot-detail"),
    visibilityPrivate: find("shot-visibility-private"),
    visibilityPublic: find("shot-visibility-public"),
    launchDualRail: find("shot-launch-dual-rail"),
    modelGroup: find("shot-model-group"),
    modelStim: find("shot-model-stim"),
    modelDualRail: find("shot-model-dual-rail"),
    drControls: find("shot-dr-controls"),
    drPolicy: find("shot-dr-policy"),
    drDelay: find("shot-dr-delay"),
    drPartner: find("shot-dr-partner"),
    drRoFn: find("shot-dr-ro-fn"),
    filters: {
      noise: find("shot-filter-errors"),
      measurements: find("shot-filter-measurements"),
      detectors: find("shot-filter-detectors"),
      observables: find("shot-filter-observables"),
    },
  };
}

function bindControls(state) {
  const { ui } = state;
  ui.sample.addEventListener("click", () => {
    if (state.dualRailSession) mutateDualRail(state, () => state.dualRailSession.sample(...randomSeed()));
    else mutate(state, () => state.session.sample(...randomSeed()));
  });
  ui.clear.addEventListener("click", () => {
    if (state.dualRailSession) mutateDualRail(state, () => state.dualRailSession.clear(...randomSeed()));
    else mutate(state, () => state.session.clear(...randomSeed()));
  });
  ui.undo.addEventListener("click", () => {
    if (state.dualRailSession) mutateDualRail(state, () => state.dualRailSession.undo());
    else mutate(state, () => state.session.undo());
  });
  ui.redo.addEventListener("click", () => {
    if (state.dualRailSession) mutateDualRail(state, () => state.dualRailSession.redo());
    else mutate(state, () => state.session.redo());
  });
  ui.zoomOut.addEventListener("click", () => zoomAroundCenter(state, 1 / 1.2));
  ui.zoomIn.addEventListener("click", () => zoomAroundCenter(state, 1.2));
  ui.fit.addEventListener("click", () => fitDiagram(state));
  ui.focus.addEventListener("click", () => toggleFocus(state));
  ui.exportSvg.addEventListener("click", () => exportSvg(state));
  ui.exportPdf.addEventListener("click", () => exportPdf(state));
  ui.close?.addEventListener("click", () => closeCircuit(state));
  ui.visibilityPrivate?.addEventListener("click", () => setVisibility(state, "private"));
  ui.visibilityPublic?.addEventListener("click", () => setVisibility(state, "public"));
  ui.launchDualRail?.addEventListener("click", () =>
    openDualRail(state, presetDualRailCircuit(), "dual-rail-3q-lab.stim"),
  );
  ui.modelStim?.addEventListener("click", () => {
    if (state.stimSource && !state.session) openCircuit(state, state.stimSource, state.sourceName);
  });
  ui.modelDualRail?.addEventListener("click", () => {
    if (state.stimSource && !state.dualRailSession) openDualRail(state, state.stimSource, state.sourceName);
  });
  for (const control of [ui.drPolicy, ui.drDelay, ui.drPartner, ui.drRoFn]) {
    control?.addEventListener("change", () => applyDualRailProfile(state));
  }

  ui.file?.addEventListener("change", async () => {
    const [file] = ui.file.files;
    if (file) await loadFile(state, file);
  });
  for (const eventName of ["dragenter", "dragover"]) {
    ui.drop?.addEventListener(eventName, (event) => {
      event.preventDefault();
      ui.drop.classList.add("is-dragging");
    });
  }
  for (const eventName of ["dragleave", "drop"]) {
    ui.drop?.addEventListener(eventName, (event) => {
      event.preventDefault();
      ui.drop.classList.remove("is-dragging");
    });
  }
  ui.drop?.addEventListener("drop", async (event) => {
    const [file] = event.dataTransfer.files;
    if (file) await loadFile(state, file);
  });

  ui.canvas.addEventListener("click", (event) => selectFromDiagram(state, event));
  ui.canvas.addEventListener("keydown", (event) => {
    if (!event.key || !["Enter", " "].includes(event.key)) return;
    if (!event.target.closest("[data-noise-event-id], [data-dual-rail-event-id], [data-measurement-ids], [data-detector-id], [data-observable-id]")) return;
    event.preventDefault();
    selectFromDiagram(state, event);
  });
  ui.popover.addEventListener("click", (event) => handleOutcomeChoice(state, event));

  for (const [name, checkbox] of Object.entries(ui.filters)) {
    checkbox.addEventListener("change", () => {
      ui.canvas.classList.toggle(`hide-${name}`, !checkbox.checked);
    });
  }

  bindPanZoom(state);
  document.addEventListener("keydown", (event) => handleShortcut(state, event));
  document.addEventListener("pointerdown", (event) => {
    if (!ui.popover.hidden && !ui.popover.contains(event.target) && !event.target.closest(".noise-site, .dual-rail-site")) {
      hidePopover(state);
    }
  });
  // Observe only content above the diagram, so resizing the diagram cannot
  // trigger a ResizeObserver feedback loop. Font loading and toolbar wrapping
  // can change the available height without a window resize.
  const layoutObserver = new ResizeObserver(() => {
    updateLayout(state);
    if (state.snapshot || state.dualRailSnapshot || state.qp101View) fitDiagram(state, false);
  });
  document.querySelectorAll(".nav-shell, .version-strip, .site-header, .offline-header, .shot-toolbar, .shot-view-panel, #shot-error, #shot-loading")
    .forEach((element) => layoutObserver.observe(element));
  window.addEventListener("resize", () => {
    updateLayout(state);
    if (state.snapshot || state.dualRailSnapshot || state.qp101View) fitDiagram(state, false);
  });
}

async function loadFile(state, file) {
  if (file.size > 2_000_000) {
    showError(state, "This file exceeds the 2 MB local-file limit.");
    return;
  }
  try {
    await openInput(state, await file.text(), file.name);
  } catch (error) {
    showError(state, errorMessage(error));
  } finally {
    state.ui.file.value = "";
  }
}

async function openInput(state, source, sourceName) {
  const looksLikeJson = (sourceName && sourceName.toLowerCase().endsWith(".json"))
    || source.trimStart().startsWith("{");
  if (looksLikeJson) {
    await openQp101Trace(state, source, sourceName);
  } else {
    await openCircuit(state, source, sourceName);
  }
}

async function openQp101Trace(state, source, sourceName) {
  setBusy(state, true);
  clearError(state);
  try {
    await nextPaint();
    const view = decodeSnapshot(renderQp101Trace(source, state.visibility));
    state.session?.free?.();
    state.session = null;
    state.snapshot = null;
    state.dualRailSession?.free?.();
    state.dualRailSession = null;
    state.dualRailSnapshot = null;
    state.stimSource = null;
    state.qp101Source = source;
    state.qp101View = view;
    state.sourceName = sourceName;
    state.selectedEventId = null;
    state.selectedSpanId = null;
    state.transform = { x: 28, y: 28, scale: 1 };
    if (state.ui.empty) state.ui.empty.hidden = true;
    state.ui.workspace.hidden = false;
    updateModelControls(state);
    renderQp101View(state, view, { fit: true });
  } finally {
    setBusy(state, false);
  }
}

async function openDualRail(state, source, sourceName, { seedDefaultFault = false } = {}) {
  setBusy(state, true);
  clearError(state);
  try {
    await nextPaint();
    const [low, high] = randomSeed();
    const profile = currentDualRailProfile(state);
    const candidate = new DualRailSession(source, JSON.stringify(profile), low, high);
    let snap = decodeSnapshot(
      state.visibility === "public" ? candidate.setVisibility("public") : candidate.snapshot(),
    );
    if (seedDefaultFault && Array.isArray(snap.events)) {
      const firstE2 = snap.events.find((ev) => ev.kind === "erasure2");
      if (firstE2) {
        snap = decodeSnapshot(candidate.setOverride(firstE2.id, "control_loss"));
        const spreadEv = snap.events?.find((ev) => ev.kind === "gu_spread" && ev.applicable);
        if (spreadEv) {
          snap = decodeSnapshot(candidate.setOverride(spreadEv.id, "x"));
        }
      }
    }
    state.session?.free?.();
    state.session = null;
    state.snapshot = null;
    state.dualRailSession?.free?.();
    state.dualRailSession = candidate;
    state.dualRailSnapshot = snap;
    state.stimSource = source;
    state.qp101Source = null;
    state.qp101View = null;
    state.sourceName = sourceName;
    state.selectedEventId = null;
    state.selectedSpanId = null;
    state.transform = { x: 28, y: 28, scale: 1 };
    if (state.ui.empty) state.ui.empty.hidden = true;
    state.ui.workspace.hidden = false;
    updateModelControls(state);
    renderDualRailSnapshot(state, snap, { fit: true });
  } catch (error) {
    showError(state, errorMessage(error));
  } finally {
    setBusy(state, false);
  }
}

function currentDualRailProfile(state) {
  return {
    check_policy: state.ui.drPolicy?.value || "round",
    feedback_delay_ticks: Number.parseInt(state.ui.drDelay?.value || "0", 10) || 0,
    readout_fn: state.ui.drRoFn?.checked ? 1.0 : 0.0,
  };
}

async function applyDualRailProfile(state) {
  if (!state.dualRailSession) return;
  const profile = currentDualRailProfile(state);
  await mutateDualRail(state, () => state.dualRailSession.setProfile(JSON.stringify(profile)));
}

function updateModelControls(state) {
  const hasStim = Boolean(state.stimSource);
  const isDualRail = Boolean(state.dualRailSession);
  if (state.ui.modelGroup) state.ui.modelGroup.hidden = !hasStim;
  if (state.ui.drControls) state.ui.drControls.hidden = !isDualRail;
  state.ui.modelStim?.classList.toggle("is-active", hasStim && !isDualRail);
  state.ui.modelStim?.setAttribute("aria-pressed", String(hasStim && !isDualRail));
  state.ui.modelDualRail?.classList.toggle("is-active", isDualRail);
  state.ui.modelDualRail?.setAttribute("aria-pressed", String(isDualRail));
}

async function setVisibility(state, visibility) {
  if (state.visibility === visibility) return;
  state.visibility = visibility;
  updateVisibilityButtons(state);
  if (state.session) {
    await mutate(state, () => state.session.setVisibility(visibility));
  } else if (state.dualRailSession) {
    await mutateDualRail(state, () => state.dualRailSession.setVisibility(visibility));
  } else if (state.qp101Source) {
    setBusy(state, true);
    clearError(state);
    await nextPaint();
    try {
      const view = decodeSnapshot(renderQp101Trace(state.qp101Source, visibility));
      state.qp101View = view;
      renderQp101View(state, view);
    } catch (error) {
      showError(state, errorMessage(error));
    } finally {
      setBusy(state, false);
    }
  }
}

function updateVisibilityButtons(state) {
  const isPrivate = state.visibility === "private";
  state.ui.visibilityPrivate?.classList.toggle("is-active", isPrivate);
  state.ui.visibilityPrivate?.setAttribute("aria-pressed", String(isPrivate));
  state.ui.visibilityPublic?.classList.toggle("is-active", !isPrivate);
  state.ui.visibilityPublic?.setAttribute("aria-pressed", String(!isPrivate));
}

async function openCircuit(state, source, sourceName) {
  setBusy(state, true);
  clearError(state);
  try {
    await nextPaint();
    const [low, high] = randomSeed();
    const candidate = new ShotSession(source, low, high);
    const snapshot = decodeSnapshot(
      state.visibility === "public" ? candidate.setVisibility("public") : candidate.snapshot(),
    );
    if (snapshot.format_version !== "rstim-shot-view-v1") {
      candidate.free?.();
      throw new Error("The page and simulation engine versions do not match. Refresh this page and try again.");
    }
    state.session?.free?.();
    state.session = candidate;
    state.snapshot = snapshot;
    state.dualRailSession?.free?.();
    state.dualRailSession = null;
    state.dualRailSnapshot = null;
    state.stimSource = source;
    state.qp101Source = null;
    state.qp101View = null;
    state.sourceName = sourceName;
    state.selectedEventId = null;
    state.selectedSpanId = null;
    state.transform = { x: 28, y: 28, scale: 1 };
    if (state.ui.empty) state.ui.empty.hidden = true;
    state.ui.workspace.hidden = false;
    updateModelControls(state);
    renderSnapshot(state, snapshot, { fit: true });
  } finally {
    setBusy(state, false);
  }
}

function closeCircuit(state) {
  state.session?.free?.();
  state.session = null;
  state.snapshot = null;
  state.dualRailSession?.free?.();
  state.dualRailSession = null;
  state.dualRailSnapshot = null;
  state.stimSource = null;
  state.qp101Source = null;
  state.qp101View = null;
  state.sourceName = null;
  state.selectedEventId = null;
  state.selectedSpanId = null;
  updateModelControls(state);
  state.ui.canvas.replaceChildren();
  state.ui.workspace.hidden = true;
  hidePopover(state);
  setFocus(state, false);
  showEmpty(state);
}

function showEmpty(state) {
  clearError(state);
  state.ui.empty.hidden = false;
  state.ui.workspace.hidden = true;
}

async function mutate(state, operation) {
  if (!state.session) return;
  setBusy(state, true);
  clearError(state);
  await nextPaint();
  try {
    const snapshot = decodeSnapshot(operation());
    state.snapshot = snapshot;
    renderSnapshot(state, snapshot);
  } catch (error) {
    showError(state, errorMessage(error));
  } finally {
    setBusy(state, false);
  }
}

async function mutateDualRail(state, operation) {
  if (!state.dualRailSession) return;
  setBusy(state, true);
  clearError(state);
  await nextPaint();
  try {
    const snap = decodeSnapshot(operation());
    state.dualRailSnapshot = snap;
    renderDualRailSnapshot(state, snap);
  } catch (error) {
    showError(state, errorMessage(error));
  } finally {
    setBusy(state, false);
  }
}

function renderDualRailSnapshot(state, snap, options = {}) {
  const { ui } = state;
  const previousTransform = { ...state.transform };
  ui.canvas.innerHTML = snap.svg;
  applyFilters(state);
  updateVisibilityButtons(state);
  updateDualRailToolbar(state);
  ui.warnings.replaceChildren();
  updateLayout(state);
  if (state.selectedSpanId) highlightCausalSpan(state, state.selectedSpanId);
  if (state.selectedEventId) {
    const selected = ui.canvas.querySelector(
      `[data-dual-rail-event-id="${cssEscape(state.selectedEventId)}"]`,
    );
    if (selected) selected.classList.add("is-selected");
    updateDualRailDetail(state, state.selectedEventId);
  } else {
    ui.detail.innerHTML = `
      <p class="eyebrow">Dual-Rail SWS Interactive Lab</p>
      <h2>${escapeHtml(snap.model_label)}</h2>
      <p>Click any <strong>diamond erasure channel</strong> after a CZ to inject <code>Ctrl -&gt; |00&gt;</code> or <code>Targ -&gt; |00&gt;</code>, or click any <strong>meter CHECK</strong> to force <code>FLAG</code> (TP/FP) or <code>Clean</code> (TN/FN). Switch <strong>Check policy</strong>, <strong>Delay</strong>, and <strong>Private truth / Public decoder</strong> live.</p>
    `;
  }
  if (options.fit) {
    requestAnimationFrame(() => fitDiagram(state));
  } else {
    state.transform = previousTransform;
    applyTransform(state);
  }
}

function updateDualRailToolbar(state) {
  const snap = state.dualRailSnapshot;
  const { ui } = state;
  if (!snap) return;
  ui.sample.disabled = false;
  ui.clear.disabled = false;
  ui.undo.disabled = !snap.can_undo;
  ui.redo.disabled = !snap.can_redo;
  const firedDets = snap.detectors.filter((d) => d.flipped).length;
  const overrides = snap.events.filter((e) => e.override_outcome != null).length;
  ui.badge.textContent = snap.base_sampled ? "Gu Dual-Rail: sampled" : "Gu Dual-Rail: no-error";
  ui.badge.classList.toggle("is-sampled", snap.base_sampled || overrides > 0);
  const edited = overrides ? `${overrides} override${overrides === 1 ? "" : "s"} · ` : "";
  const spreads = snap.spread_gate_count ?? 0;
  ui.summary.textContent = `${edited}${snap.spans.length} span${snap.spans.length === 1 ? "" : "s"} · ${spreads} I/2 spread · ${firedDets}/${snap.detectors.length} detectors`;
}

function dualRailOutcomeLabel(outcome, kind = "") {
  if (outcome === "none") {
    if (kind === "depolarize1" || kind === "gu_spread") return "I";
    if (kind === "depolarize2") return "II";
    return "None";
  }
  return {
    single_loss: "Lost -> |00>",
    control_loss: "Ctrl -> |00>",
    target_loss: "Targ -> |00>",
    both_loss: "Both -> |00>",
    flag: "Force FLAG",
    clean: "Force Clean",
    x: "X",
    y: "Y",
    z: "Z",
    ix: "IX",
    iy: "IY",
    iz: "IZ",
    xi: "XI",
    xx: "XX",
    xy: "XY",
    xz: "XZ",
    yi: "YI",
    yx: "YX",
    yy: "YY",
    yz: "YZ",
    zi: "ZI",
    zx: "ZX",
    zy: "ZY",
    zz: "ZZ",
  }[outcome] || String(outcome);
}

function dualRailKindMeta(kind) {
  if (kind === "erasure1") {
    return { title: "Single-Qubit Erasure Channel", code: "ERASURE1" };
  }
  if (kind === "erasure2" || kind === "post_cz_loss") {
    return { title: "Two-Qubit Joint Erasure Channel", code: "ERASURE2" };
  }
  if (kind === "gu_spread") {
    return { title: "Gu 2Q Depolarizing Spread (I/2 -> partner)", code: "GU SPREAD (I/2)" };
  }
  if (kind === "depolarize1") {
    return { title: "Single-Qubit Depolarizing Channel", code: "DEPOLARIZE1" };
  }
  if (kind === "depolarize2") {
    return { title: "Two-Qubit Depolarizing Channel", code: "DEPOLARIZE2" };
  }
  return { title: "Non-Destructive Erasure Check", code: "CHECK" };
}

function selectDualRailSite(state, eventId, targetRect) {
  state.selectedEventId = eventId;
  state.ui.canvas.querySelectorAll(".is-selected").forEach((node) => node.classList.remove("is-selected"));
  const invoker = state.ui.canvas.querySelector(`[data-dual-rail-event-id="${cssEscape(eventId)}"]`);
  invoker?.classList.add("is-selected");
  state.popoverInvoker = invoker;
  const event = state.dualRailSnapshot?.events.find((e) => e.id === eventId);
  if (event?.span_id) highlightCausalSpan(state, event.span_id);
  updateDualRailDetail(state, eventId);
  if (event && showDualRailPopover(state, event, targetRect)) {
    return;
  }
  state.popoverInvoker = null;
  revealDetail(state);
}

function updateDualRailDetail(state, eventId) {
  const event = state.dualRailSnapshot?.events.find((e) => e.id === eventId);
  if (!event) return;
  const { title: kindTitle } = dualRailKindMeta(event.kind);
  state.ui.detail.innerHTML = `
    <p class="eyebrow">Gu Dual-Rail site</p>
    <h2>${escapeHtml(kindTitle)} (${event.qubits.map((q) => `q${q}`).join(", ")})</h2>
    <dl>
      <dt>Current outcome</dt><dd>${escapeHtml(dualRailOutcomeLabel(event.effective_outcome, event.kind))}</dd>
      <dt>Base outcome</dt><dd>${escapeHtml(dualRailOutcomeLabel(event.base_outcome, event.kind))}</dd>
      <dt>Override</dt><dd>${event.override_outcome ? escapeHtml(dualRailOutcomeLabel(event.override_outcome, event.kind)) : "none"}</dd>
      ${event.classification ? `<dt>Classification</dt><dd>${escapeHtml(event.classification)}</dd>` : ""}
      <dt>Applicable</dt><dd>${event.applicable ? "yes" : "no (upstream already erased)"}</dd>
    </dl>
  `;
}

function showDualRailPopover(state, event, targetRect) {
  const current = event.override_outcome ?? event.base_outcome;
  const { code: title } = dualRailKindMeta(event.kind);
  state.ui.popover.innerHTML = `
    <p><strong>${title}</strong> on ${event.qubits.map((q) => `q${q}`).join(", ")}</p>
    <div class="shot-outcomes">
      ${event.allowed_outcomes.map((outcome) =>
        `<button type="button" data-dr-outcome="${escapeHtml(outcome)}" aria-pressed="${outcome === current}">${escapeHtml(dualRailOutcomeLabel(outcome, event.kind))}</button>`,
      ).join("")}
    </div>
    <button type="button" class="shot-button shot-restore" data-dr-restore="true" ${event.override_outcome ? "" : "disabled"}>Restore sampled result</button>
  `;
  const wrapRect = state.ui.stage.getBoundingClientRect();
  state.ui.popover.hidden = false;
  const left = clamp(targetRect.left - wrapRect.left, 8, wrapRect.width - state.ui.popover.offsetWidth - 8);
  const top = clamp(targetRect.bottom - wrapRect.top + 10, 8, wrapRect.height - state.ui.popover.offsetHeight - 8);
  state.ui.popover.style.left = `${left}px`;
  state.ui.popover.style.top = `${top}px`;
  state.ui.popover.querySelector("button:not([disabled])")?.focus({ preventScroll: true });
  return true;
}

function renderSnapshot(state, snapshot, options = {}) {
  const { ui } = state;
  const previousTransform = { ...state.transform };
  ui.canvas.innerHTML = snapshot.svg;
  labelDiagramTargets(ui.canvas, snapshot);
  applyFilters(state);
  updateToolbar(state);
  updateWarnings(state);
  updateLayout(state);
  flashChanged(state);
  if (state.selectedSpanId) highlightCausalSpan(state, state.selectedSpanId);

  if (state.selectedEventId) {
    const selected = ui.canvas.querySelector(`[data-noise-event-id="${cssEscape(state.selectedEventId)}"]`);
    if (selected) selected.classList.add("is-selected");
    updateDetail(state, state.selectedEventId);
  }

  if (options.fit) {
    requestAnimationFrame(() => fitDiagram(state));
  } else {
    state.transform = previousTransform;
    applyTransform(state);
  }
}

function renderQp101View(state, view, options = {}) {
  const { ui } = state;
  const previousTransform = { ...state.transform };
  ui.canvas.innerHTML = view.svg;
  applyFilters(state);
  updateVisibilityButtons(state);
  ui.sample.disabled = true;
  ui.clear.disabled = true;
  ui.undo.disabled = true;
  ui.redo.disabled = true;
  ui.badge.textContent = view.model_label || view.platform || "QP101 trace";
  ui.badge.classList.toggle("is-sampled", true);
  const spanCount = view.spans.length;
  const winCount = view.backtrack_windows.length;
  const viewTag = state.visibility === "private" ? "Private truth" : "Public decoder";
  ui.summary.textContent = `${viewTag} · ${view.num_qubits} qubits · ${spanCount} erasure span${spanCount === 1 ? "" : "s"} · ${winCount} backtrack window${winCount === 1 ? "" : "s"}`;
  ui.warnings.replaceChildren();
  updateLayout(state);
  if (state.selectedSpanId) {
    highlightCausalSpan(state, state.selectedSpanId);
    updateSpanDetail(state, state.selectedSpanId);
  } else {
    ui.detail.innerHTML = `
      <p class="eyebrow">QP101 delayed-erasure trace</p>
      <h2>${escapeHtml(view.model_label || state.sourceName || "QP101 trace")}</h2>
      <p>Use <strong>Private truth</strong> vs <strong>Public decoder</strong> above to compare true erasure dynamics (skipped gates, partner noise, TP/FP/FN) against what the decoder observes (public flags and backtrack uncertainty windows). Click any colored erasure span, window, skipped gate, or check badge to highlight its causal chain.</p>
    `;
  }
  if (options.fit) {
    requestAnimationFrame(() => fitDiagram(state));
  } else {
    state.transform = previousTransform;
    applyTransform(state);
  }
}

function highlightCausalSpan(state, spanId) {
  state.selectedSpanId = spanId;
  state.ui.canvas.querySelectorAll(".is-causal-highlight").forEach((node) => node.classList.remove("is-causal-highlight"));
  if (!spanId) return;
  state.ui.canvas
    .querySelectorAll(`[data-span-id="${cssEscape(spanId)}"]`)
    .forEach((node) => node.classList.add("is-causal-highlight"));
}

function updateSpanDetail(state, spanId) {
  hidePopover(state);
  const view = state.qp101View;
  const span = view?.spans.find((item) => item.id === spanId);
  const windows = (view?.backtrack_windows || []).filter((item) => item.causal_span_id === spanId);
  const linkedCount = state.ui.canvas.querySelectorAll(`[data-span-id="${cssEscape(spanId)}"]`).length;
  if (span) {
    state.ui.detail.innerHTML = `
      <p class="eyebrow">Erasure causal chain</p>
      <h2>${escapeHtml(span.id)} · ${escapeHtml(span.label || span.defect_kind)}</h2>
      <dl>
        <dt>Qubit</dt><dd>q${span.qubit}</dd>
        <dt>Defect kind</dt><dd>${escapeHtml(span.defect_kind)}</dd>
        <dt>Phase</dt><dd>${escapeHtml(span.phase)}</dd>
        <dt>Resolution</dt><dd>${escapeHtml(span.resolution || "unresolved")}</dd>
        <dt>Linked visual nodes</dt><dd>${linkedCount}</dd>
        <dt>Public backtrack windows</dt><dd>${windows.length ? windows.map((w) => escapeHtml(w.id)).join(", ") : "none"}</dd>
      </dl>
      <p>Every highlighted element in the diagram shares causal ID <code>${escapeHtml(spanId)}</code>. Switch between <strong>Private truth</strong> and <strong>Public decoder</strong> to compare physical propagation vs decoder visibility.</p>
    `;
  } else {
    state.ui.detail.innerHTML = `
      <p class="eyebrow">Erasure causal chain</p>
      <h2>${escapeHtml(spanId)}</h2>
      <p>Highlighted ${linkedCount} diagram element${linkedCount === 1 ? "" : "s"} linked to erasure span <code>${escapeHtml(spanId)}</code>.</p>
    `;
  }
  revealDetail(state);
}

function updateToolbar(state) {
  const { snapshot, ui } = state;
  const baseKind = snapshot.shot.base.kind;
  const activeErrors = snapshot.shot.result.noise_events.filter(
    (event) => event.effective_outcome.kind !== "identity" && event.applicable,
  ).length;
  const firedDetectors = snapshot.shot.result.detectors.filter((detector) => detector.flipped).length;
  const overrides = snapshot.shot.result.noise_events.filter((event) => event.override_outcome).length;
  ui.badge.textContent = baseKind === "sampled" ? "Base: sampled" : "Base: no-error";
  ui.badge.classList.toggle("is-sampled", baseKind === "sampled");
  const edited = overrides ? `Edited: ${overrides} override${overrides === 1 ? "" : "s"} · ` : "";
  const current = activeErrors ? `Current: ${activeErrors} active errors` : "Current: no active errors";
  ui.summary.textContent = `${edited}${current} · ${firedDetectors}/${snapshot.shot.result.detectors.length} detectors`;
  ui.undo.disabled = !snapshot.shot.can_undo;
  ui.redo.disabled = !snapshot.shot.can_redo;
}

function labelDiagramTargets(canvas, snapshot) {
  const targets = [
    ["[data-noise-event-id]", "Noise site"],
    ["[data-measurement-ids]", "Measurement"],
    ["[data-detector-id]", "Detector"],
    ["[data-observable-id]", "Observable"],
  ];
  const labelled = new Set();
  const events = new Map(snapshot.shot.result.noise_events.map((event) => [event.id, event]));
  for (const [selector, label] of targets) {
    canvas.querySelectorAll(selector).forEach((node) => {
      if (labelled.has(node)) return;
      labelled.add(node);
      const id = node.dataset.noiseEventId ?? node.dataset.measurementIds ?? node.dataset.detectorId ?? node.dataset.observableId;
      node.setAttribute("role", "button");
      node.setAttribute("tabindex", "0");
      const event = node.dataset.noiseEventId ? events.get(node.dataset.noiseEventId) : null;
      const action = event ? (event.editable ? "inspect or edit this outcome" : "inspect this outcome") : "inspect its result";
      const description = event
        ? `${event.instruction} on ${event.target_qubits.map((q) => `q${q}`).join(", ")}, outcome ${outcomeLabel(event.effective_outcome)}`
        : id;
      node.setAttribute("aria-label", `${label} ${description}. Press Enter to ${action}.`);
    });
  }
}

function updateLayout(state) {
  if (state.ui.workspace.hidden) return;
  // Document coordinates keep the workspace height stable while the page scrolls.
  const top = Math.ceil(state.ui.layout.getBoundingClientRect().top + window.scrollY);
  state.ui.layout.style.setProperty("--shot-layout-top", `${top}px`);
}

function toggleFocus(state) {
  setFocus(state, !document.body.classList.contains("shot-focus"));
}

function setFocus(state, enabled) {
  document.body.classList.toggle("shot-focus", enabled);
  state.ui.focus?.setAttribute("aria-pressed", String(enabled));
  if (state.ui.focus) state.ui.focus.textContent = enabled ? "Exit focus" : "Focus circuit";
  updateLayout(state);
  requestAnimationFrame(() => fitDiagram(state));
}

function updateWarnings(state) {
  state.ui.warnings.replaceChildren(
    ...state.snapshot.warnings.map((warning) => {
      const paragraph = document.createElement("p");
      paragraph.textContent = warning;
      return paragraph;
    }),
  );
}

function flashChanged(state) {
  const changed = state.snapshot.shot.changed_by_last_action;
  const selectors = [
    ...changed.measurements.map((id) => `[data-measurement-ids~="${cssEscape(id)}"]`),
    ...changed.detectors.map((id) => `[data-detector-id="${cssEscape(id)}"]`),
    ...changed.observables.map((id) => `[data-observable-id="${cssEscape(id)}"]`),
  ];
  for (const selector of selectors) state.ui.canvas.querySelector(selector)?.classList.add("is-changed");
}

function applyFilters(state) {
  for (const [name, checkbox] of Object.entries(state.ui.filters)) {
    state.ui.canvas.classList.toggle(`hide-${name}`, !checkbox.checked);
  }
}

function selectFromDiagram(state, click) {
  const drSite = click.target.closest("[data-dual-rail-event-id]");
  if (drSite && state.dualRailSnapshot) {
    selectDualRailSite(state, drSite.dataset.dualRailEventId, drSite.getBoundingClientRect());
    return;
  }
  const noise = click.target.closest("[data-noise-event-id]");
  if (noise && state.snapshot) {
    selectNoise(state, noise.dataset.noiseEventId, noise.getBoundingClientRect());
    return;
  }
  const spanNode = click.target.closest("[data-span-id]");
  if (spanNode) {
    highlightCausalSpan(state, spanNode.dataset.spanId);
    updateSpanDetail(state, spanNode.dataset.spanId);
    return;
  }
  if (!state.snapshot) return;
  const measurement = click.target.closest("[data-measurement-ids]");
  const detector = click.target.closest("[data-detector-id]");
  const observable = click.target.closest("[data-observable-id]");
  if (measurement) updateResultDetail(state, "measurement", measurement.dataset.measurementIds.split(" "));
  else if (detector) updateResultDetail(state, "detector", [detector.dataset.detectorId]);
  else if (observable) updateResultDetail(state, "observable", [observable.dataset.observableId]);
}

function selectNoise(state, eventId, targetRect) {
  state.selectedEventId = eventId;
  state.ui.canvas.querySelectorAll(".is-selected").forEach((node) => node.classList.remove("is-selected"));
  const invoker = state.ui.canvas.querySelector(`[data-noise-event-id="${cssEscape(eventId)}"]`);
  invoker?.classList.add("is-selected");
  state.popoverInvoker = invoker;
  updateDetail(state, eventId);
  if (!showPopover(state, eventId, targetRect)) {
    state.popoverInvoker = null;
    revealDetail(state);
  }
}

function updateDetail(state, eventId) {
  const event = state.snapshot.shot.result.noise_events.find((item) => item.id === eventId);
  const site = state.snapshot.noise_sites.find((item) => item.id === event?.site_id);
  if (!event || !site) return;
  const requested = event.override_outcome ? outcomeLabel(event.override_outcome) : "base result";
  const probabilityRows = site.kind === "measurement_flip"
    ? `<dt>Flip probability</dt><dd>${formatProbability(site.probability)}</dd>`
    : `<dt>Channel parameters</dt><dd>${escapeHtml(formatChannelParameters(site))}</dd>
      <dt>Total probability</dt><dd>${formatProbability(site.probability)}</dd>`;
  state.ui.detail.innerHTML = `
    <p class="eyebrow">Noise event</p>
    <h2>${escapeHtml(event.instruction)}</h2>
    <dl>
      <dt>Qubits</dt><dd>${event.target_qubits.map((q) => `q${q}`).join(", ")}</dd>
      <dt>Current outcome</dt><dd>${outcomeLabel(event.effective_outcome)}</dd>
    </dl>
    <p>${event.applicable ? "Select a detector to inspect its parity. An error does not always flip a detector." : "This event does not apply to the current shot."}</p>
    <details class="noise-details"><summary>Noise details</summary><dl>
      ${probabilityRows}
      <dt>Original outcome</dt><dd>${outcomeLabel(event.base_outcome)}</dd>
      <dt>Your override</dt><dd>${escapeHtml(requested)}</dd>
      <dt>Applies to shot</dt><dd>${event.applicable ? "yes" : "no"}</dd>
    </dl></details>
    <p>${event.editable ? "Click this noise site to edit its outcome. Undo restores your previous edit." : "This stochastic instruction is read-only."}</p>
  `;
}

function formatChannelParameters(site) {
  const labels = {
    pauli_channel1: ["pX", "pY", "pZ"],
    pauli_channel2: ["pIX", "pIY", "pIZ", "pXI", "pXX", "pXY", "pXZ", "pYI", "pYX", "pYY", "pYZ", "pZI", "pZX", "pZY", "pZZ"],
    heralded_pauli_channel1: ["pI", "pX", "pY", "pZ"],
  }[site.kind];
  if (!site.parameters.length) return "none";
  if (!labels) return site.parameters.map((value, index) => `p${index ? index + 1 : ""}=${value}`).join(", ");
  return site.parameters.map((value, index) => `${labels[index] ?? `p${index + 1}`}=${value}`).join(", ");
}

function formatProbability(value) {
  return value == null ? "not specified" : Number(value.toPrecision(12)).toString();
}

function updateResultDetail(state, kind, ids) {
  hidePopover(state);
  const key = `${kind}s`;
  const results = state.snapshot.shot.result[key].filter((item) => ids.includes(item.id));
  state.ui.detail.innerHTML = `
    <p class="eyebrow">${escapeHtml(kind)}</p>
    <h2>${ids.map(escapeHtml).join(", ")}</h2>
    ${results.map((result) => {
      const bit = kind === "detector" ? result.flipped : result.bit;
      const label = kind === "detector" ? "Detector event" : kind === "observable" ? "Observable bit" : "Measurement bit";
      return `<dl><dt>${label}</dt><dd>${bit ? "1" : "0"}</dd></dl>
        <p>${kind === "detector" ? (bit ? "The detector parity differs from its reference." : "The detector parity matches its reference.") : "The result for the current shot."}</p>
        <details class="noise-details"><summary>Result details</summary><pre>${escapeHtml(JSON.stringify(result, null, 2))}</pre></details>`;
    }).join("")}
  `;
  revealDetail(state);
}

function revealDetail(state) {
  const reducedMotion = window.matchMedia("(prefers-reduced-motion: reduce)").matches;
  state.ui.detail.scrollIntoView({ behavior: reducedMotion ? "auto" : "smooth", block: "nearest" });
}

function showPopover(state, eventId, targetRect) {
  const event = state.snapshot.shot.result.noise_events.find((item) => item.id === eventId);
  const site = state.snapshot.noise_sites.find((item) => item.id === event?.site_id);
  if (!event || !site || !event.editable) {
    hidePopover(state);
    return false;
  }
  const current = outcomeLabel(event.override_outcome ?? event.base_outcome);
  state.ui.popover.innerHTML = `
    <p><strong>${escapeHtml(event.instruction)}</strong> on ${event.target_qubits.map((q) => `q${q}`).join(", ")}</p>
    <div class="shot-outcomes">
      ${site.allowed_outcomes.map((outcome) => {
        const label = outcomeLabel(outcome);
        return `<button type="button" data-outcome="${escapeHtml(label)}" aria-pressed="${label === current}">${escapeHtml(label)}</button>`;
      }).join("")}
    </div>
    <button type="button" class="shot-button shot-restore" data-restore="true" ${event.override_outcome ? "" : "disabled"}>Restore sampled result</button>
  `;
  const wrapRect = state.ui.stage.getBoundingClientRect();
  state.ui.popover.hidden = false;
  const left = clamp(targetRect.left - wrapRect.left, 8, wrapRect.width - state.ui.popover.offsetWidth - 8);
  const top = clamp(targetRect.bottom - wrapRect.top + 10, 8, wrapRect.height - state.ui.popover.offsetHeight - 8);
  state.ui.popover.style.left = `${left}px`;
  state.ui.popover.style.top = `${top}px`;
  state.ui.popover.querySelector("button:not([disabled])")?.focus({ preventScroll: true });
  return true;
}

async function handleOutcomeChoice(state, click) {
  const button = click.target.closest("button");
  if (!button || !state.selectedEventId) return;
  const id = state.selectedEventId;
  hidePopover(state);
  if (state.dualRailSession) {
    if (button.dataset.drRestore) await mutateDualRail(state, () => state.dualRailSession.restoreOverride(id));
    else if (button.dataset.drOutcome) await mutateDualRail(state, () => state.dualRailSession.setOverride(id, button.dataset.drOutcome));
    state.ui.canvas.querySelector(`[data-dual-rail-event-id="${cssEscape(id)}"]`)?.focus({ preventScroll: true });
    return;
  }
  if (button.dataset.restore) await mutate(state, () => state.session.restoreNoise(id));
  else if (button.dataset.outcome) await mutate(state, () => state.session.setNoise(id, button.dataset.outcome));
  state.ui.canvas.querySelector(`[data-noise-event-id="${cssEscape(id)}"]`)?.focus({ preventScroll: true });
}

function hidePopover(state, restoreFocus = false) {
  const invoker = restoreFocus && state.ui.popover.contains(document.activeElement) ? state.popoverInvoker : null;
  state.ui.popover.hidden = true;
  if (invoker?.isConnected) invoker.focus({ preventScroll: true });
}

function bindPanZoom(state) {
  const { stage } = state.ui;
  stage.addEventListener("pointerdown", (event) => {
    if (event.button !== 0 || event.target.closest("[data-noise-event-id], [data-dual-rail-event-id], [data-measurement-ids], [data-detector-id], [data-observable-id], [data-span-id]")) return;
    stage.setPointerCapture(event.pointerId);
    state.drag = { pointerId: event.pointerId, x: event.clientX, y: event.clientY, originX: state.transform.x, originY: state.transform.y };
    stage.classList.add("is-panning");
  });
  stage.addEventListener("pointermove", (event) => {
    if (!state.drag || state.drag.pointerId !== event.pointerId) return;
    state.transform.x = state.drag.originX + event.clientX - state.drag.x;
    state.transform.y = state.drag.originY + event.clientY - state.drag.y;
    applyTransform(state);
  });
  const stop = () => {
    state.drag = null;
    stage.classList.remove("is-panning");
  };
  stage.addEventListener("pointerup", stop);
  stage.addEventListener("pointercancel", stop);
}

function handleShortcut(state, event) {
  if ((!state.session && !state.dualRailSession && !state.qp101View) || event.target.matches("input, textarea, select")) return;
  const command = event.metaKey || event.ctrlKey;
  if (command && event.key.toLowerCase() === "z") {
    event.preventDefault();
    if (state.dualRailSession) {
      mutateDualRail(state, () => event.shiftKey ? state.dualRailSession.redo() : state.dualRailSession.undo());
    } else if (state.session) {
      mutate(state, () => event.shiftKey ? state.session.redo() : state.session.undo());
    }
    return;
  }
  if (event.key === "Escape") hidePopover(state, true);
  if (event.key === "+" || event.key === "=") zoomAroundCenter(state, 1.2);
  if (event.key === "-" || event.key === "_") zoomAroundCenter(state, 1 / 1.2);
  const delta = event.shiftKey ? 80 : 28;
  if (event.key === "ArrowLeft") state.transform.x += delta;
  else if (event.key === "ArrowRight") state.transform.x -= delta;
  else if (event.key === "ArrowUp") state.transform.y += delta;
  else if (event.key === "ArrowDown") state.transform.y -= delta;
  else return;
  event.preventDefault();
  applyTransform(state);
}

function zoomAroundCenter(state, factor) {
  const rect = state.ui.stage.getBoundingClientRect();
  const oldScale = state.transform.scale;
  const scale = clamp(oldScale * factor, 0.2, 4);
  state.transform.x = rect.width / 2 - ((rect.width / 2 - state.transform.x) / oldScale) * scale;
  state.transform.y = rect.height / 2 - ((rect.height / 2 - state.transform.y) / oldScale) * scale;
  state.transform.scale = scale;
  applyTransform(state);
}

function fitDiagram(state, resetSelection = true) {
  const svg = state.ui.canvas.querySelector("svg");
  if (!svg) return;
  const stageRect = state.ui.stage.getBoundingClientRect();
  const viewBox = svg.viewBox.baseVal;
  const diagramWidth = viewBox.width || Number.parseFloat(svg.getAttribute("width"));
  const diagramHeight = viewBox.height || Number.parseFloat(svg.getAttribute("height"));
  const scale = clamp(Math.min((stageRect.width - 48) / diagramWidth, (stageRect.height - 48) / diagramHeight), 0.2, 2);
  state.transform = {
    x: (stageRect.width - diagramWidth * scale) / 2,
    y: (stageRect.height - diagramHeight * scale) / 2,
    scale,
  };
  if (resetSelection) hidePopover(state);
  applyTransform(state);
}

function applyTransform(state) {
  const { x, y, scale } = state.transform;
  state.ui.canvas.style.transform = `translate(${x}px, ${y}px) scale(${scale})`;
}

function exportSvg(state) {
  const svgText = svgWithProvenance(state);
  download(new Blob([svgText], { type: "image/svg+xml;charset=utf-8" }), exportName(state, "svg"));
}

async function exportPdf(state) {
  setBusy(state, true);
  try {
    const parser = new DOMParser();
    const documentNode = parser.parseFromString(svgWithProvenance(state), "image/svg+xml");
    const svg = documentNode.documentElement;
    const viewBox = svg.viewBox.baseVal;
    const sourceWidth = viewBox.width || Number.parseFloat(svg.getAttribute("width"));
    const sourceHeight = viewBox.height || Number.parseFloat(svg.getAttribute("height"));
    const maxPage = 14400;
    const pageScale = Math.min(1, maxPage / Math.max(sourceWidth, sourceHeight));
    const width = sourceWidth * pageScale;
    const height = sourceHeight * pageScale;
    const pdf = new jsPDF({
      orientation: width >= height ? "landscape" : "portrait",
      unit: "pt",
      format: [width, height],
      compress: true,
      hotfixes: ["px_scaling"],
    });
    const provenance = currentProvenance(state);
    pdf.setProperties({
      title: exportName(state, "pdf"),
      subject: JSON.stringify(provenance),
      creator: `rstim ${provenance.rstim_version || "qp101"}`,
      keywords: `rstim,qp101,${provenance.circuit_digest || provenance.source_sha256 || ""}`,
    });
    await svg2pdf(svg, pdf, { x: 0, y: 0, width, height });
    pdf.save(exportName(state, "pdf"));
  } catch (error) {
    showError(state, `PDF export failed: ${errorMessage(error)}`);
  } finally {
    setBusy(state, false);
  }
}

function currentProvenance(state) {
  if (state.snapshot) {
    return { ...state.snapshot.provenance, visibility: state.visibility };
  }
  if (state.dualRailSnapshot) {
    return {
      format_version: state.dualRailSnapshot.format_version,
      platform: state.dualRailSnapshot.platform,
      model_label: state.dualRailSnapshot.model_label,
      profile: state.dualRailSnapshot.profile,
      visibility: state.visibility,
      seed: state.dualRailSnapshot.seed,
      source_sha256: state.dualRailSnapshot.source_sha256,
    };
  }
  return {
    format_version: state.qp101View?.format_version || "rstim-qp101-view-v1",
    platform: state.qp101View?.platform || null,
    model_label: state.qp101View?.model_label || null,
    visibility: state.visibility,
    source_sha256: state.qp101View?.source_sha256 || null,
  };
}

function svgWithProvenance(state) {
  const rawSvg = state.snapshot
    ? state.snapshot.svg
    : state.dualRailSnapshot
      ? state.dualRailSnapshot.svg
      : state.qp101View?.svg;
  const parser = new DOMParser();
  const documentNode = parser.parseFromString(rawSvg, "image/svg+xml");
  const svg = documentNode.documentElement;
  const metadata = documentNode.createElementNS("http://www.w3.org/2000/svg", "metadata");
  metadata.setAttribute("id", "rstim-shot-provenance");
  metadata.textContent = JSON.stringify({
    ...currentProvenance(state),
    source_name: state.sourceName,
    exported_at: new Date().toISOString(),
  });
  svg.insertBefore(metadata, svg.firstChild);
  return `<?xml version="1.0" encoding="UTF-8"?>\n${new XMLSerializer().serializeToString(svg)}`;
}

function exportName(state, extension) {
  const base = (state.sourceName || "rstim")
    .replace(/\.[^.]+$/, "")
    .replace(/[^a-zA-Z0-9_.-]+/g, "-") || "rstim";
  const date = new Date().toISOString().slice(0, 10).replaceAll("-", "");
  if (!state.snapshot) {
    return `${base}-${state.visibility}-${date}.${extension}`;
  }
  const shot = state.snapshot.shot.base;
  const mode = shot.kind === "sampled" ? "shot" : "noiseless";
  const edited = state.snapshot.provenance.overrides.length > 0 ? "-edited" : "";
  const vis = state.visibility === "public" ? "-public" : "";
  return `${base}-${mode}-${shot.seed}${edited}${vis}-${date}.${extension}`;
}

function download(blob, name) {
  const url = URL.createObjectURL(blob);
  const anchor = document.createElement("a");
  anchor.href = url;
  anchor.download = name;
  anchor.click();
  setTimeout(() => URL.revokeObjectURL(url), 1000);
}

function outcomeLabel(outcome) {
  if (!outcome) return "—";
  if (outcome.kind === "identity") return "I";
  if (outcome.kind === "lost") return "L";
  if (outcome.kind === "pauli_pair") return `${pauliLabel(outcome.first)}${pauliLabel(outcome.second)}`;
  return outcome.kind.toUpperCase();
}

function decodeSnapshot(snapshot) {
  return typeof snapshot === "string" ? JSON.parse(snapshot) : snapshot;
}

function pauliLabel(pauli) {
  return typeof pauli === "string" ? pauli.toUpperCase() : String(pauli);
}

function randomSeed() {
  const words = new Uint32Array(2);
  crypto.getRandomValues(words);
  return [words[0], words[1]];
}

function nextPaint() {
  return new Promise((resolve) => {
    requestAnimationFrame(() => requestAnimationFrame(resolve));
  });
}

function setBusy(state, busy) {
  root.classList.toggle("shot-busy", busy);
  for (const button of root.querySelectorAll("button")) button.disabled = busy || button.dataset.originallyDisabled === "true";
  if (!busy && state.snapshot) {
    updateToolbar(state);
  } else if (!busy && state.dualRailSnapshot) {
    updateDualRailToolbar(state);
  } else if (!busy && state.qp101View) {
    state.ui.sample.disabled = true;
    state.ui.clear.disabled = true;
    state.ui.undo.disabled = true;
    state.ui.redo.disabled = true;
  }
}

function showError(state, message) {
  state.ui.error.textContent = message;
  state.ui.error.hidden = false;
}

function clearError(state) {
  state.ui.error.hidden = true;
  state.ui.error.textContent = "";
}

function showFatalError(error) {
  const loading = document.getElementById("shot-loading");
  const alert = document.getElementById("shot-error");
  if (loading) loading.hidden = true;
  if (alert) {
    alert.textContent = `The interactive viewer could not start. ${errorMessage(error)}`;
    alert.hidden = false;
  }
}

function errorMessage(error) {
  if (typeof error === "string") return error;
  return error?.message || String(error);
}

function cssEscape(value) {
  return CSS.escape(value);
}

function escapeHtml(value) {
  const span = document.createElement("span");
  span.textContent = String(value);
  return span.innerHTML;
}

function clamp(value, minimum, maximum) {
  return Math.min(maximum, Math.max(minimum, value));
}
