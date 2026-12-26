const { invoke } = window.__TAURI__.core;
const { open: openDialog } = window.__TAURI__.dialog;
const { getCurrentWebview } = window.__TAURI__.webview;

const $ = (id) => document.getElementById(id);

const BACKUPS = ".backups";

const state = {
  config: {},
  groups: [],
  group: localStorage.getItem("group"),
  saves: [],
  selected: null,
  query: "",
};

function toast(message, isError = false) {
  const el = document.createElement("div");
  el.className = isError ? "toast error" : "toast";
  el.textContent = message;
  $("toasts").append(el);
  setTimeout(() => el.classList.add("fade"), isError ? 5000 : 2600);
  setTimeout(() => el.remove(), isError ? 5600 : 3200);
}

function formatDate(ms) {
  if (!ms) return "";
  return new Date(ms).toLocaleString(undefined, {
    year: "numeric",
    month: "short",
    day: "numeric",
    hour: "2-digit",
    minute: "2-digit",
  });
}

function modal({ title, text = "", input, textarea, select, list, okLabel = "Confirm", danger = false }) {
  const dialog = $("modal");
  const inputEl = $("modal-input");
  const textareaEl = $("modal-textarea");
  const selectEl = $("modal-select");
  const listEl = $("modal-list");
  const okEl = $("modal-ok");
  let picked = null;

  $("modal-title").textContent = title;
  $("modal-text").textContent = text;
  $("modal-text").classList.toggle("hidden", !text);
  inputEl.classList.toggle("hidden", input === undefined);
  inputEl.value = input ?? "";
  textareaEl.classList.toggle("hidden", textarea === undefined);
  textareaEl.value = textarea ?? "";
  selectEl.classList.toggle("hidden", !select);
  selectEl.replaceChildren(
    ...(select || []).map((value) => Object.assign(document.createElement("option"), { value, textContent: value })),
  );
  listEl.classList.toggle("hidden", !list);
  listEl.replaceChildren(
    ...(list || []).map((item) => {
      const li = document.createElement("li");
      const small = document.createElement("small");
      small.textContent = item.sub;
      li.append(small, item.label);
      li.onclick = () => {
        picked = item.value;
        listEl.querySelectorAll("li").forEach((el) => el.classList.toggle("active", el === li));
      };
      li.ondblclick = () => {
        picked = item.value;
        dialog.close("ok");
      };
      return li;
    }),
  );
  okEl.textContent = okLabel;
  okEl.className = danger ? "strong" : "primary";

  return new Promise((resolve) => {
    dialog.onclose = () => {
      if (dialog.returnValue !== "ok") return resolve(null);
      if (input !== undefined) return resolve(inputEl.value.trim() || null);
      if (textarea !== undefined) return resolve(textareaEl.value);
      if (select) return resolve(selectEl.value);
      if (list) return resolve(picked);
      resolve(true);
    };
    dialog.returnValue = "";
    dialog.showModal();
    if (input !== undefined) inputEl.select();
    if (textarea !== undefined) textareaEl.focus();
    if (danger) dialog.querySelector('button[value="cancel"]').focus();
  });
}

async function call(command, args = {}) {
  try {
    return await invoke(command, args);
  } catch (err) {
    toast(String(err), true);
    throw err;
  }
}

function renderPath(el, value) {
  el.textContent = value ? `\u200e${value}` : "Not set";
  el.title = value || "";
  el.classList.toggle("unset", !value);
}

function renderConfig() {
  renderPath($("save-dir"), state.config.saveDir);
  renderPath($("library-dir"), state.config.libraryDir);
  const last = state.config.lastLoaded;
  $("last-loaded").textContent = last ? `Last loaded: ${groupLabel(last.group)} / ${last.name}` : "";
  $("btn-reload").classList.toggle("hidden", !last);
}

async function pickFolder(current) {
  return openDialog({ directory: true, defaultPath: current || undefined });
}

async function pickSaveDir() {
  const path = await pickFolder(state.config.saveDir);
  if (!path) return;
  state.config = await call("set_save_dir", { path });
  renderConfig();
}

async function detectSaveDir() {
  const candidates = await call("detect_save_dirs");
  if (!candidates.length) {
    toast("No Bloodborne saves found in the usual shadPS4 or bbport places. Pick the folder by hand.", true);
    return;
  }
  const path = await modal({
    title: "Found save folders",
    text: "Pick the folder your game writes to.",
    list: candidates.map((c) => ({
      value: c.path,
      label: c.path,
      sub: `${c.sources.join(" + ")} \u2022 ${formatDate(c.modified)}`,
    })),
    okLabel: "Use folder",
  });
  if (!path) return;
  state.config = await call("set_save_dir", { path });
  renderConfig();
  toast("Save folder set.");
}

async function pickLibraryDir() {
  const path = await pickFolder(state.config.libraryDir);
  if (!path) return;
  state.config = await call("set_library_dir", { path });
  renderConfig();
  await refreshGroups();
  await refreshSaves();
}

function groupLabel(name) {
  return name === BACKUPS ? "Auto-backups" : name;
}

function renderGroups() {
  const list = $("group-list");
  const entries = state.config.libraryDir ? [...state.groups, { name: BACKUPS, special: true }] : [];
  list.replaceChildren(
    ...entries.map((group) => {
      const li = document.createElement("li");
      li.dataset.group = group.name;
      li.classList.toggle("active", group.name === state.group);
      li.classList.toggle("special", !!group.special);
      const name = document.createElement("span");
      name.className = "group-name";
      name.textContent = groupLabel(group.name);
      li.append(name);
      if (!group.special) {
        const count = document.createElement("span");
        count.className = "count";
        count.textContent = group.count;
        li.append(count);
        li.ondblclick = () => renameGroup(group.name);
      }
      li.onclick = () => selectGroup(group.name);
      return li;
    }),
  );
  $("group-title").textContent = state.group ? groupLabel(state.group) : "Saves";
  $("btn-rename-group").disabled = !state.group || state.group === BACKUPS;
  $("btn-delete-group").disabled = !state.group || state.group === BACKUPS;
  $("btn-open-group").disabled = !state.group;
}

async function refreshGroups() {
  state.groups = state.config.libraryDir ? await call("list_groups") : [];
  const exists = state.group === BACKUPS || state.groups.some((g) => g.name === state.group);
  if (!exists) state.group = state.groups[0]?.name ?? null;
  if (!state.config.libraryDir) state.group = null;
  renderGroups();
}

function selectGroup(name) {
  if (state.group !== name) state.selected = null;
  state.group = name;
  localStorage.setItem("group", name);
  renderGroups();
  refreshSaves();
}

function visibleSaves() {
  const q = state.query.toLowerCase();
  if (!q) return state.saves;
  return state.saves.filter((s) => s.name.toLowerCase().includes(q) || s.note.toLowerCase().includes(q));
}

function renderSaves() {
  const list = $("save-list");
  const saves = visibleSaves();
  if (!saves.length) {
    const li = document.createElement("li");
    li.className = "empty";
    li.textContent = !state.config.libraryDir
      ? "Choose a library folder to keep your saves in."
      : state.saves.length
      ? "Nothing matches your search."
      : state.group === BACKUPS
        ? "No auto-backups yet. One is made every time you load a save."
        : "No saves here yet. Use \u201cImport current\u201d to store the game's current state, or drop a save folder here.";
    list.replaceChildren(li);
  } else {
    list.replaceChildren(
      ...saves.map((save) => {
        const li = document.createElement("li");
        li.classList.toggle("active", save.name === state.selected);
        const name = document.createElement("span");
        name.className = "name";
        name.textContent = save.name;
        const date = document.createElement("span");
        date.className = "date";
        date.textContent = formatDate(save.created);
        li.append(name, date);
        if (save.note) {
          const note = document.createElement("span");
          note.className = "note";
          note.textContent = save.note;
          li.append(note);
        }
        li.onclick = () => selectSave(save.name);
        li.ondblclick = () => loadSave(state.group, save.name);
        if (state.group !== BACKUPS) {
          li.onpointerdown = (e) => {
            if (e.button === 0) drag = { name: save.name, x: e.clientX, y: e.clientY, ghost: null, target: null };
          };
        }
        return li;
      }),
    );
  }
  renderActions();
}

let drag = null;

function groupAt(x, y, allowCurrent = false) {
  const li = document.elementFromPoint(x, y)?.closest("#group-list li[data-group]");
  if (!li || li.classList.contains("special")) return null;
  if (!allowCurrent && li.dataset.group === state.group) return null;
  return li;
}

function markDropTarget(target) {
  document.querySelectorAll(".drop-target").forEach((el) => el !== target && el.classList.remove("drop-target"));
  target?.classList.add("drop-target");
}

function onDragMove(e) {
  if (!drag) return;
  if (!drag.ghost) {
    if (Math.hypot(e.clientX - drag.x, e.clientY - drag.y) < 6) return;
    drag.ghost = Object.assign(document.createElement("div"), { className: "drag-ghost", textContent: drag.name });
    document.body.append(drag.ghost);
    document.body.classList.add("dragging");
  }
  drag.ghost.style.transform = `translate(${e.clientX + 14}px, ${e.clientY + 10}px)`;
  drag.target = groupAt(e.clientX, e.clientY);
  markDropTarget(drag.target);
}

function endDrag(drop) {
  if (!drag) return;
  const { name, ghost, target } = drag;
  drag = null;
  if (!ghost) return;
  ghost.remove();
  document.body.classList.remove("dragging");
  markDropTarget(null);
  if (drop && target) moveSave(name, target.dataset.group);
}

function fileDropTarget(position) {
  if (!state.config.libraryDir) return null;
  const x = position.x / window.devicePixelRatio;
  const y = position.y / window.devicePixelRatio;
  const group = groupAt(x, y, true);
  if (group) return group;
  const panel = document.elementFromPoint(x, y)?.closest(".panel.saves");
  return panel && state.group && state.group !== BACKUPS ? panel : null;
}

function dropGroup(target) {
  return target.dataset.group ?? state.group;
}

async function onFileDrop({ payload }) {
  if ($("modal").open) return;
  if (payload.type === "leave") return markDropTarget(null);
  const target = fileDropTarget(payload.position);
  markDropTarget(target);
  if (payload.type !== "drop") return;
  markDropTarget(null);
  if (!target) return;
  const group = dropGroup(target);
  for (const path of payload.paths) {
    try {
      await importDropped(group, path);
    } catch {}
  }
}

async function importDropped(group, path) {
  const folder = await call("inspect_dropped", { path });
  const name = await modal({
    title: "Import save",
    text: `Copies "${folder}" into "${group}". The original folder is left as it is.`,
    input: /^SPRJ/i.test(folder) ? defaultSaveName() : folder,
    okLabel: "Import",
  });
  if (!name) return;
  const saved = await call("import_folder", { group, path, name });
  if (group === state.group) state.selected = saved;
  await refreshGroups();
  await refreshSaves();
  toast(`Imported "${saved}" into "${group}".`);
}

function renderActions() {
  const has = !!state.selected;
  const backups = state.group === BACKUPS;
  for (const id of ["btn-load", "btn-delete", "btn-open-selected"]) $(id).disabled = !has;
  for (const id of ["btn-replace", "btn-rename", "btn-note", "btn-move", "btn-edit"]) $(id).disabled = !has || backups;
  $("btn-import").disabled = !state.group || backups;
}

function selectSave(name) {
  state.selected = name;
  renderSaves();
}

let refreshing = null;

function refreshAll() {
  refreshing ??= (async () => {
    try {
      await refreshGroups();
      await refreshSaves();
    } finally {
      refreshing = null;
    }
  })();
  return refreshing;
}

async function refreshSaves() {
  if (!state.group) {
    state.saves = [];
  } else {
    state.saves = await call("list_saves", { group: state.group });
  }
  if (!state.saves.some((s) => s.name === state.selected)) state.selected = null;
  renderSaves();
}

async function loadSave(group = state.group, name = state.selected) {
  if (!group || !name) return;
  state.config = await call("load_save", { group, name });
  renderConfig();
  if (state.group === BACKUPS || group === BACKUPS) await refreshSaves();
  await refreshGroups();
  toast(`Loaded "${name}". The previous save was backed up.`);
}

async function replaceSave() {
  const name = state.selected;
  if (!name || state.group === BACKUPS) return;
  const ok = await modal({
    title: "Replace save",
    text: `Overwrite "${name}" with the game's current save?`,
    okLabel: "Replace",
    danger: true,
  });
  if (!ok) return;
  await call("replace_save", { group: state.group, name });
  await refreshSaves();
  toast(`"${name}" now holds the current save.`);
}

async function editSave() {
  const name = state.selected;
  if (!name || state.group === BACKUPS) return;
  const characters = await call("list_characters", { group: state.group, name });
  if (!characters.length) return toast("No character found in this save.", true);
  let file = characters[0].file;
  if (characters.length > 1) {
    file = await modal({
      title: "Choose a character",
      list: characters.map((c) => ({
        value: c.file,
        label: `${c.name || "Unnamed"} \u2022 level ${c.level}`,
        sub: `Slot ${Number(c.file.slice(8)) + 1}`,
      })),
      okLabel: "Edit",
    });
    if (!file) return;
  }
  localStorage.setItem("selected", name);
  window.location.href = `editor.html?${new URLSearchParams({ group: state.group, name, file })}`;
}

async function syncConfig() {
  state.config = await call("get_config");
  renderConfig();
}

async function renameSave() {
  const name = state.selected;
  if (!name || state.group === BACKUPS) return;
  const next = await modal({ title: "Rename save", input: name, okLabel: "Rename" });
  if (!next || next === name) return;
  state.selected = await call("rename_save", { group: state.group, old: name, new: next });
  await syncConfig();
  await refreshSaves();
}

async function editNote() {
  const save = state.saves.find((s) => s.name === state.selected);
  if (!save || state.group === BACKUPS) return;
  const note = await modal({
    title: "Note",
    text: save.name,
    textarea: save.note,
    okLabel: "Save note",
  });
  if (note === null) return;
  await call("set_note", { group: state.group, name: save.name, note });
  await refreshSaves();
}

async function moveSave(name = state.selected, to = null) {
  if (!name || state.group === BACKUPS) return;
  if (!to) {
    const targets = state.groups.map((g) => g.name).filter((g) => g !== state.group);
    if (!targets.length) return toast("Create another group first.", true);
    to = await modal({ title: "Move save", text: `Move "${name}" to:`, select: targets, okLabel: "Move" });
    if (!to) return;
  }
  await call("move_save", { group: state.group, name, to });
  if (state.selected === name) state.selected = null;
  await syncConfig();
  await refreshGroups();
  await refreshSaves();
  toast(`Moved "${name}" to "${to}".`);
}

async function deleteSave() {
  const name = state.selected;
  if (!name) return;
  const ok = await modal({
    title: "Delete save",
    text: `Move "${name}" to your system trash?`,
    okLabel: "Delete",
    danger: true,
  });
  if (!ok) return;
  await call("delete_save", { group: state.group, name });
  state.selected = null;
  await syncConfig();
  await refreshGroups();
  await refreshSaves();
  toast(`"${name}" moved to trash.`);
}

function reloadLast() {
  const last = state.config.lastLoaded;
  if (last) loadSave(last.group, last.name);
}

function defaultSaveName() {
  const d = new Date();
  const pad = (n) => String(n).padStart(2, "0");
  return `${d.getFullYear()}-${pad(d.getMonth() + 1)}-${pad(d.getDate())} ${pad(d.getHours())}h${pad(d.getMinutes())}`;
}

async function importSave() {
  if (!state.group || state.group === BACKUPS) return;
  const name = await modal({
    title: "Import current save",
    text: `Copies the game's current save into "${state.group}".`,
    input: defaultSaveName(),
    okLabel: "Import",
  });
  if (!name) return;
  const saved = await call("import_save", { group: state.group, name });
  state.selected = saved;
  await refreshGroups();
  await refreshSaves();
  toast(`Imported "${saved}".`);
}

async function newGroup() {
  const name = await modal({ title: "New group", text: "e.g. No-hit, Any% Speedrun, Boss practice", input: "", okLabel: "Create" });
  if (!name) return;
  const created = await call("create_group", { name });
  await refreshGroups();
  selectGroup(created);
}

async function renameGroup(name = state.group) {
  if (!name || name === BACKUPS) return;
  const next = await modal({ title: "Rename group", input: name, okLabel: "Rename" });
  if (!next || next === name) return;
  const renamed = await call("rename_group", { old: name, new: next });
  if (state.group === name) state.group = renamed;
  await syncConfig();
  await refreshGroups();
  selectGroup(state.group);
}

async function deleteGroup() {
  const name = state.group;
  if (!name || name === BACKUPS) return;
  const ok = await modal({
    title: "Delete group",
    text: `"${name}" and every save inside it will be moved to your system trash.`,
    okLabel: "Delete",
    danger: true,
  });
  if (!ok) return;
  await call("delete_group", { name });
  state.group = null;
  await syncConfig();
  await refreshGroups();
  await refreshSaves();
  toast(`Group "${name}" moved to trash.`);
}

function openFolder(path) {
  if (path) call("open_folder", { path });
}

function moveSelection(step) {
  const saves = visibleSaves();
  if (!saves.length) return;
  const index = saves.findIndex((s) => s.name === state.selected);
  const next = index === -1 ? 0 : Math.min(Math.max(index + step, 0), saves.length - 1);
  selectSave(saves[next].name);
  $("save-list").querySelector("li.active")?.scrollIntoView({ block: "nearest" });
}

function onKey(e) {
  if ($("modal").open) return;
  if (drag && e.key === "Escape") return endDrag(false);
  const typing = ["INPUT", "TEXTAREA", "SELECT"].includes(document.activeElement?.tagName);
  const ctrl = e.ctrlKey || e.metaKey;
  const key = e.key.toLowerCase();
  if (ctrl && key === "f") {
    e.preventDefault();
    $("search").focus();
    return;
  }
  if (ctrl && key === "r") {
    e.preventDefault();
    reloadLast();
    return;
  }
  if (ctrl && key === "s") {
    e.preventDefault();
    importSave();
    return;
  }
  if (ctrl && key === "n") {
    e.preventDefault();
    newGroup();
    return;
  }
  if (e.key === "F5") {
    e.preventDefault();
    refreshAll();
    return;
  }
  if (typing && e.key === "Enter" && document.activeElement.id === "search") {
    e.preventDefault();
    document.activeElement.blur();
    const first = visibleSaves()[0];
    if (first) selectSave(first.name);
    return;
  }
  if (typing) {
    if (e.key === "Escape") {
      $("search").value = "";
      state.query = "";
      document.activeElement.blur();
      renderSaves();
    }
    if (e.key === "ArrowDown" || e.key === "ArrowUp" || e.key === "Enter") {
      document.activeElement.blur();
    } else {
      return;
    }
  }
  const actions = {
    ArrowDown: () => moveSelection(1),
    ArrowUp: () => moveSelection(-1),
    Enter: () => loadSave(),
    F2: () => renameSave(),
    e: () => editSave(),
    Delete: () => deleteSave(),
  };
  if (actions[e.key]) {
    e.preventDefault();
    actions[e.key]();
  }
}

function bind() {
  document.addEventListener("keydown", onKey);
  document.addEventListener("contextmenu", (e) => e.preventDefault());
  document.addEventListener("pointermove", onDragMove);
  document.addEventListener("pointerup", () => endDrag(true));
  document.addEventListener("pointercancel", () => endDrag(false));
  window.addEventListener("blur", () => endDrag(false));
  getCurrentWebview().onDragDropEvent(onFileDrop);
  $("btn-pick-save").onclick = pickSaveDir;
  $("btn-detect").onclick = detectSaveDir;
  $("btn-pick-library").onclick = pickLibraryDir;
  $("btn-open-save").onclick = () => openFolder(state.config.saveDir);
  $("btn-open-library").onclick = () => openFolder(state.config.libraryDir);
  $("btn-new-group").onclick = newGroup;
  $("btn-refresh").onclick = refreshAll;
  window.addEventListener("focus", refreshAll);
  $("btn-rename-group").onclick = () => renameGroup();
  $("btn-delete-group").onclick = deleteGroup;
  $("btn-open-group").onclick = () => state.group && call("open_in_library", { group: state.group, name: null });
  $("btn-open-selected").onclick = () =>
    state.selected && call("open_in_library", { group: state.group, name: state.selected });
  $("btn-import").onclick = importSave;
  $("btn-load").onclick = () => loadSave();
  $("btn-reload").onclick = reloadLast;
  $("btn-replace").onclick = replaceSave;
  $("btn-rename").onclick = renameSave;
  $("btn-move").onclick = () => moveSave();
  $("btn-note").onclick = editNote;
  $("btn-edit").onclick = editSave;
  $("btn-delete").onclick = deleteSave;
  $("search").oninput = (e) => {
    state.query = e.target.value;
    renderSaves();
  };
}

async function init() {
  bind();
  state.config = await call("get_config");
  renderConfig();
  await refreshGroups();
  await refreshSaves();
  const returning = localStorage.getItem("selected");
  localStorage.removeItem("selected");
  if (returning && state.saves.some((s) => s.name === returning)) selectSave(returning);
}

init();
