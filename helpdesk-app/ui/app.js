const invoke = window.__TAURI__.core.invoke;

const state = {
  tab: "peers",
  user: null,
  peers: [],
  addressBook: [],
  collections: [],
  tags: [],
  serverTime: 0,
  serverUrl: "https://desk.itcr.pl",
  selectedTag: "",
  search: "",
  onlyOnline: false,
  autoRefresh: true,
  refreshTimer: null,
  editingAliasPeer: null,
  editingAbItem: null,
};

const el = (id) => document.getElementById(id);

let toastTimer = null;
function showToast(msg) {
  const box = el("toast");
  box.textContent = msg;
  box.classList.remove("hidden");
  clearTimeout(toastTimer);
  toastTimer = setTimeout(() => box.classList.add("hidden"), 2500);
}

function escapeHtml(str) {
  return String(str ?? "")
    .replace(/&/g, "&amp;")
    .replace(/</g, "&lt;")
    .replace(/>/g, "&gt;")
    .replace(/"/g, "&quot;");
}

function formatPeerId(id) {
  const digits = String(id ?? "").trim();
  if (/^\d{9,10}$/.test(digits)) {
    return digits.replace(/(\d{3})(?=\d)/g, "$1 ").trim();
  }
  return digits;
}

function formatRelativeTime(unixTs, serverTime) {
  if (!unixTs || unixTs <= 0) return "brak danych";
  const now = serverTime || Math.floor(Date.now() / 1000);
  const diff = Math.max(0, now - unixTs);
  if (diff < 60) return "przed chwilą";
  if (diff < 3600) return `${Math.floor(diff / 60)} min temu`;
  if (diff < 86400) return `${Math.floor(diff / 3600)} godz. temu`;
  return `${Math.floor(diff / 86400)} dni temu`;
}

function updateClientStatus(clientPath) {
  const dot = el("client-dot");
  const label = el("client-path-label");
  if (clientPath) {
    dot.className = "status-dot ok";
    label.textContent = `Klient: ${clientPath}`;
  } else {
    dot.className = "status-dot warn";
    label.textContent = "Nie znaleziono ConfigDesk.exe — wskaż plik ręcznie";
  }
}

function showView(view) {
  if (view === "app") {
    el("login-view").classList.add("hidden");
    el("app-view").classList.remove("hidden");
  } else {
    el("app-view").classList.add("hidden");
    el("login-view").classList.remove("hidden");
  }
}

function startAutoRefresh() {
  stopAutoRefresh();
  if (!state.autoRefresh) return;
  state.refreshTimer = setInterval(() => {
    if (!el("app-view").classList.contains("hidden")) {
      loadDashboard({ quiet: true });
    }
  }, 15000);
}

function stopAutoRefresh() {
  if (state.refreshTimer) {
    clearInterval(state.refreshTimer);
    state.refreshTimer = null;
  }
}

function applyDashboardPayload(data) {
  state.user = data.user;
  state.peers = data.peers || [];
  state.addressBook = data.address_book || [];
  state.collections = data.collections || [];
  state.tags = data.tags || [];
  state.serverTime = data.server_time || Math.floor(Date.now() / 1000);

  const displayUser =
    data.user?.nickname || data.user?.username || "Technik";
  el("user-badge").textContent = data.user?.is_admin
    ? `${displayUser} (Admin)`
    : displayUser;

  const onlineCount = state.peers.filter((p) => p.online).length;
  el("badge-peers").textContent = `${onlineCount} / ${state.peers.length}`;
  el("badge-ab").textContent = String(state.addressBook.length);
  el("last-sync-label").textContent = `Odświeżono: ${new Date().toLocaleTimeString("pl-PL")}`;

  renderTagFilters();
  renderTable();
}

async function loadDashboard({ quiet = false } = {}) {
  const errBox = el("dashboard-error");
  if (!quiet) {
    errBox.classList.add("hidden");
    el("refresh-btn").disabled = true;
  }
  try {
    const data = await invoke("fetch_dashboard");
    applyDashboardPayload(data);
    errBox.classList.add("hidden");
  } catch (err) {
    const msg = String(err);
    if (msg.includes("wygasła") || msg.includes("Brak zapisanej sesji")) {
      stopAutoRefresh();
      showView("login");
      el("login-error").textContent = msg;
      el("login-error").classList.remove("hidden");
    } else {
      errBox.textContent = msg;
      errBox.classList.remove("hidden");
    }
  } finally {
    el("refresh-btn").disabled = false;
  }
}

function getPeerOnlineMap() {
  const map = new Map();
  for (const p of state.peers) {
    map.set(p.id, p);
  }
  return map;
}

function renderTagFilters() {
  const bar = el("tag-filter-bar");
  if (state.tab !== "ab") {
    bar.classList.add("hidden");
    return;
  }
  const tagSet = new Set();
  for (const t of state.tags) {
    if (t.name) tagSet.add(t.name);
  }
  for (const item of state.addressBook) {
    for (const t of item.tags || []) {
      if (t) tagSet.add(t);
    }
  }
  const allTags = Array.from(tagSet).sort();
  if (allTags.length === 0) {
    bar.classList.add("hidden");
    return;
  }
  bar.classList.remove("hidden");
  bar.innerHTML = [
    `<button type="button" class="tag-pill ${state.selectedTag === "" ? "active" : ""}" data-tag="">Wszystkie</button>`,
    ...allTags.map(
      (tag) =>
        `<button type="button" class="tag-pill ${state.selectedTag === tag ? "active" : ""}" data-tag="${escapeHtml(tag)}">${escapeHtml(tag)}</button>`
    ),
  ].join("");
}

function renderTable() {
  const head = el("table-head");
  const body = el("table-body");
  const empty = el("empty-state");
  const q = state.search.trim().toLowerCase();
  const abIds = new Set(state.addressBook.map((a) => a.id));
  const peerMap = getPeerOnlineMap();

  if (state.tab === "peers") {
    el("add-ab-btn").classList.add("hidden");
    head.innerHTML = `
      <tr>
        <th>Status</th>
        <th>ID</th>
        <th>Urządzenie / Alias</th>
        <th>Użytkownik / System</th>
        <th>Wersja / IP</th>
        <th style="text-align:right">Akcje</th>
      </tr>
    `;

    const filtered = state.peers
      .filter((p) => (!state.onlyOnline ? true : p.online))
      .filter((p) => {
        if (!q) return true;
        return [p.id, p.alias, p.hostname, p.username, p.os, p.last_online_ip, p.version]
          .join(" ")
          .toLowerCase()
          .includes(q);
      })
      .sort((a, b) => {
        if (a.online !== b.online) return a.online ? -1 : 1;
        return (b.last_online_time || 0) - (a.last_online_time || 0);
      });

    if (filtered.length === 0) {
      body.innerHTML = "";
      empty.classList.remove("hidden");
      return;
    }
    empty.classList.add("hidden");

    body.innerHTML = filtered
      .map((p) => {
        const title = p.alias ? `${p.alias}` : p.hostname || "(bez nazwy)";
        const sub = p.alias && p.hostname ? p.hostname : "";
        const inAb = abIds.has(p.id);
        return `
          <tr>
            <td>
              <span class="status-pill ${p.online ? "online" : "offline"}">
                <span class="status-dot ${p.online ? "ok" : ""}"></span>
                ${p.online ? "Online" : "Offline"}
              </span>
              <div class="device-sub">${escapeHtml(formatRelativeTime(p.last_online_time, state.serverTime))}</div>
            </td>
            <td>
              <button type="button" class="id-chip" data-copy-id="${escapeHtml(p.id)}" title="Kliknij, aby skopiować ID">
                ${escapeHtml(formatPeerId(p.id))}
              </button>
            </td>
            <td>
              <div class="device-title">${escapeHtml(title)}</div>
              ${sub ? `<div class="device-sub">${escapeHtml(sub)}</div>` : ""}
            </td>
            <td>
              <div>${escapeHtml(p.username || "—")}</div>
              <div class="device-sub">${escapeHtml(p.os || "—")}</div>
            </td>
            <td>
              <div>${escapeHtml(p.version || "—")}</div>
              <div class="device-sub">${escapeHtml(p.last_online_ip || "—")}</div>
            </td>
            <td>
              <div class="row-actions">
                <button type="button" class="btn btn-primary btn-small" data-connect-id="${escapeHtml(p.id)}" data-mode="connect">Połącz</button>
                <button type="button" class="btn btn-secondary btn-small" data-connect-id="${escapeHtml(p.id)}" data-mode="file">Pliki</button>
                ${
                  state.user?.is_admin
                    ? `<button type="button" class="btn btn-ghost btn-small" data-edit-alias="${escapeHtml(p.id)}">Alias</button>`
                    : ""
                }
                ${
                  inAb
                    ? `<span class="ab-tag">W książce</span>`
                    : `<button type="button" class="btn btn-secondary btn-small" data-add-from-peer="${escapeHtml(p.id)}">+ Książka</button>`
                }
              </div>
            </td>
          </tr>
        `;
      })
      .join("");
    return;
  }

  // Address Book tab
  el("add-ab-btn").classList.remove("hidden");
  head.innerHTML = `
    <tr>
      <th>Status</th>
      <th>ID</th>
      <th>Alias / Komputer</th>
      <th>Użytkownik / Platforma</th>
      <th>Tagi</th>
      <th style="text-align:right">Akcje</th>
    </tr>
  `;

  const filtered = state.addressBook
    .map((item) => {
      const peer = peerMap.get(item.id);
      const online = peer ? peer.online : Boolean(item.online);
      return { ...item, _online: online };
    })
    .filter((item) => (!state.onlyOnline ? true : item._online))
    .filter((item) => {
      if (!state.selectedTag) return true;
      return (item.tags || []).includes(state.selectedTag);
    })
    .filter((item) => {
      if (!q) return true;
      return [
        item.id,
        item.alias,
        item.hostname,
        item.username,
        item.platform,
        ...(item.tags || []),
      ]
        .join(" ")
        .toLowerCase()
        .includes(q);
    })
    .sort((a, b) => {
      if (a._online !== b._online) return a._online ? -1 : 1;
      return (a.alias || a.hostname || a.id).localeCompare(b.alias || b.hostname || b.id, "pl");
    });

  if (filtered.length === 0) {
    body.innerHTML = "";
    empty.classList.remove("hidden");
    return;
  }
  empty.classList.add("hidden");

  body.innerHTML = filtered
    .map((item) => {
      const title = item.alias || item.hostname || "(bez nazwy)";
      const sub = item.alias && item.hostname ? item.hostname : "";
      const tagsHtml = (item.tags || [])
        .map((t) => `<span class="ab-tag">${escapeHtml(t)}</span>`)
        .join("");
      return `
        <tr>
          <td>
            <span class="status-pill ${item._online ? "online" : "offline"}">
              <span class="status-dot ${item._online ? "ok" : ""}"></span>
              ${item._online ? "Online" : "Offline"}
            </span>
          </td>
          <td>
            <button type="button" class="id-chip" data-copy-id="${escapeHtml(item.id)}" title="Kliknij, aby skopiować ID">
              ${escapeHtml(formatPeerId(item.id))}
            </button>
          </td>
          <td>
            <div class="device-title">${escapeHtml(title)}</div>
            ${sub ? `<div class="device-sub">${escapeHtml(sub)}</div>` : ""}
          </td>
          <td>
            <div>${escapeHtml(item.username || "—")}</div>
            <div class="device-sub">${escapeHtml(item.platform || "—")}</div>
          </td>
          <td>${tagsHtml || `<span class="device-sub">—</span>`}</td>
          <td>
            <div class="row-actions">
              <button type="button" class="btn btn-primary btn-small" data-connect-id="${escapeHtml(item.id)}" data-mode="connect">Połącz</button>
              <button type="button" class="btn btn-secondary btn-small" data-connect-id="${escapeHtml(item.id)}" data-mode="file">Pliki</button>
              <button type="button" class="btn btn-ghost btn-small" data-edit-ab="${item.row_id}">Edytuj</button>
              <button type="button" class="btn btn-danger btn-small" data-delete-ab="${item.row_id}" data-ab-id="${escapeHtml(item.id)}">Usuń</button>
            </div>
          </td>
        </tr>
      `;
    })
    .join("");
}

async function launchConnection(peerId, mode) {
  try {
    await invoke("launch_connection", { peerId, mode });
    showToast(`Uruchamianie ConfigDesk (${formatPeerId(peerId)})...`);
  } catch (err) {
    showToast(String(err));
  }
}

function openAbModal({ rowId = "", id = "", alias = "", hostname = "", username = "", platform = "Windows", tags = [], item = null } = {}) {
  state.editingAbItem = item || null;
  el("ab-modal-title").textContent = rowId
    ? "Edytuj wpis w książce adresowej"
    : "Dodaj do książki adresowej";
  el("ab-row-id").value = rowId ? String(rowId) : "";
  el("ab-id").value = id;
  el("ab-id").readOnly = Boolean(rowId);
  el("ab-alias").value = alias;
  el("ab-hostname").value = hostname;
  el("ab-username").value = username;
  el("ab-platform").value = ["Windows", "Linux", "macOS", "Android"].includes(platform)
    ? platform
    : "Windows";
  el("ab-tags").value = Array.isArray(tags) ? tags.join(", ") : "";
  el("ab-modal-error").classList.add("hidden");
  el("ab-modal").classList.remove("hidden");
  el("ab-alias").focus();
}

function closeAbModal() {
  state.editingAbItem = null;
  el("ab-modal").classList.add("hidden");
}

function openAliasModal(peer) {
  state.editingAliasPeer = peer;
  el("alias-peer-summary").textContent = `${formatPeerId(peer.id)} — ${peer.hostname || "(bez nazwy)"}`;
  el("alias-input").value = peer.alias || "";
  el("alias-modal").classList.remove("hidden");
  el("alias-input").focus();
}

function closeAliasModal() {
  state.editingAliasPeer = null;
  el("alias-modal").classList.add("hidden");
}

function switchTab(tab) {
  state.tab = tab;
  el("nav-peers").classList.toggle("active", tab === "peers");
  el("nav-ab").classList.toggle("active", tab === "ab");
  renderTagFilters();
  renderTable();
}

async function init() {
  try {
    const info = await invoke("get_app_info");
    el("login-version").textContent = `v${info.version}`;
    el("app-version-pill").textContent = `v${info.version}`;
    state.serverUrl = info.server_url || "https://desk.itcr.pl";
    updateClientStatus(info.client_path);

    const session = await invoke("get_saved_session");
    el("login-server").value = session.server_url || "https://desk.itcr.pl";
    el("login-username").value = session.username || "";

    if (session.has_token) {
      showView("app");
      await loadDashboard();
      startAutoRefresh();
    } else {
      showView("login");
    }
  } catch (err) {
    showView("login");
    el("login-error").textContent = String(err);
    el("login-error").classList.remove("hidden");
  }
}

document.addEventListener("DOMContentLoaded", () => {
  init();

  el("login-form").addEventListener("submit", async (e) => {
    e.preventDefault();
    const errBox = el("login-error");
    errBox.classList.add("hidden");
    const submitBtn = el("login-submit");
    submitBtn.disabled = true;
    submitBtn.textContent = "Logowanie...";
    try {
      const serverUrl = el("login-server").value.trim();
      const username = el("login-username").value.trim();
      const password = el("login-password").value;
      const data = await invoke("login", { serverUrl, username, password });
      state.serverUrl = serverUrl.replace(/\/+$/, "");
      el("login-password").value = "";
      applyDashboardPayload(data);
      showView("app");
      startAutoRefresh();
    } catch (err) {
      errBox.textContent = String(err);
      errBox.classList.remove("hidden");
    } finally {
      submitBtn.disabled = false;
      submitBtn.textContent = "Zaloguj się";
    }
  });

  el("logout-btn").addEventListener("click", async () => {
    stopAutoRefresh();
    await invoke("logout");
    showView("login");
  });

  el("refresh-btn").addEventListener("click", () => loadDashboard());

  el("quick-connect-form").addEventListener("submit", (e) => {
    e.preventDefault();
    const id = el("quick-id-input").value.trim();
    if (id) launchConnection(id, "connect");
  });

  el("quick-files-btn").addEventListener("click", () => {
    const id = el("quick-id-input").value.trim();
    if (id) launchConnection(id, "file");
  });

  el("nav-peers").addEventListener("click", () => switchTab("peers"));
  el("nav-ab").addEventListener("click", () => switchTab("ab"));

  el("open-admin-btn").addEventListener("click", async () => {
    try {
      await invoke("open_external_url", { url: `${state.serverUrl}/_admin/` });
    } catch (err) {
      showToast(String(err));
    }
  });

  el("search-input").addEventListener("input", (e) => {
    state.search = e.target.value;
    renderTable();
  });

  el("only-online-cb").addEventListener("change", (e) => {
    state.onlyOnline = e.target.checked;
    renderTable();
  });

  el("auto-refresh-cb").addEventListener("change", (e) => {
    state.autoRefresh = e.target.checked;
    if (state.autoRefresh) startAutoRefresh();
    else stopAutoRefresh();
  });

  el("tag-filter-bar").addEventListener("click", (e) => {
    const btn = e.target.closest("[data-tag]");
    if (!btn) return;
    state.selectedTag = btn.dataset.tag || "";
    renderTagFilters();
    renderTable();
  });

  el("add-ab-btn").addEventListener("click", () => openAbModal());

  el("pick-client-btn").addEventListener("click", async () => {
    try {
      const path = await invoke("pick_client_exe");
      updateClientStatus(path);
      if (path) showToast("Zapisano ścieżkę ConfigDesk.exe");
    } catch (err) {
      showToast(String(err));
    }
  });

  el("table-body").addEventListener("click", async (e) => {
    const copyBtn = e.target.closest("[data-copy-id]");
    if (copyBtn) {
      const id = copyBtn.dataset.copyId;
      await navigator.clipboard.writeText(id);
      showToast(`Skopiowano ID: ${formatPeerId(id)}`);
      return;
    }

    const connBtn = e.target.closest("[data-connect-id]");
    if (connBtn) {
      launchConnection(connBtn.dataset.connectId, connBtn.dataset.mode || "connect");
      return;
    }

    const addPeerBtn = e.target.closest("[data-add-from-peer]");
    if (addPeerBtn) {
      const peer = state.peers.find((p) => p.id === addPeerBtn.dataset.addFromPeer);
      if (peer) {
        const platform = (peer.os || "").toLowerCase().includes("linux")
          ? "Linux"
          : (peer.os || "").toLowerCase().includes("mac")
          ? "macOS"
          : "Windows";
        openAbModal({
          id: peer.id,
          alias: peer.alias || peer.hostname,
          hostname: peer.hostname,
          username: peer.username,
          platform,
        });
      }
      return;
    }

    const aliasBtn = e.target.closest("[data-edit-alias]");
    if (aliasBtn) {
      const peer = state.peers.find((p) => p.id === aliasBtn.dataset.editAlias);
      if (peer) openAliasModal(peer);
      return;
    }

    const editAbBtn = e.target.closest("[data-edit-ab]");
    if (editAbBtn) {
      const rowId = Number(editAbBtn.dataset.editAb);
      const item = state.addressBook.find((a) => a.row_id === rowId);
      if (item) {
        openAbModal({
          rowId: item.row_id,
          id: item.id,
          alias: item.alias,
          hostname: item.hostname,
          username: item.username,
          platform: item.platform,
          tags: item.tags,
          item,
        });
      }
      return;
    }

    const delAbBtn = e.target.closest("[data-delete-ab]");
    if (delAbBtn) {
      const rowId = Number(delAbBtn.dataset.deleteAb);
      const peerId = delAbBtn.dataset.abId;
      if (!confirm(`Usunąć urządzenie ${formatPeerId(peerId)} z książki adresowej?`)) {
        return;
      }
      try {
        await invoke("delete_ab_entry", {
          isAdmin: Boolean(state.user?.is_admin),
          rowId,
          peerId,
        });
        showToast("Usunięto wpis z książki adresowej.");
        await loadDashboard({ quiet: true });
      } catch (err) {
        showToast(String(err));
      }
    }
  });

  el("ab-modal-close").addEventListener("click", closeAbModal);
  el("ab-cancel-btn").addEventListener("click", closeAbModal);
  el("ab-form").addEventListener("submit", async (e) => {
    e.preventDefault();
    const errBox = el("ab-modal-error");
    errBox.classList.add("hidden");
    const rowIdRaw = el("ab-row-id").value;
    const tags = el("ab-tags")
      .value.split(",")
      .map((s) => s.trim())
      .filter(Boolean);
    const base = state.editingAbItem;
    const form = {
      row_id: rowIdRaw ? Number(rowIdRaw) : null,
      id: el("ab-id").value.trim(),
      alias: el("ab-alias").value.trim(),
      hostname: el("ab-hostname").value.trim(),
      username: el("ab-username").value.trim(),
      platform: el("ab-platform").value,
      tags,
      collection_id: base?.collection_id || 0,
      user_id: base?.user_id || 0,
      password: base?.password || "",
      hash: base?.hash || "",
      forceAlwaysRelay: Boolean(base?.forceAlwaysRelay),
      rdpPort: base?.rdpPort || "",
      rdpUsername: base?.rdpUsername || "",
      online: Boolean(base?.online),
      loginName: base?.loginName || "",
      sameServer: Boolean(base?.sameServer),
    };
    try {
      await invoke(rowIdRaw ? "update_ab_entry" : "create_ab_entry", {
        isAdmin: Boolean(state.user?.is_admin),
        form,
      });
      closeAbModal();
      showToast(rowIdRaw ? "Zapisano zmiany." : "Dodano do książki adresowej.");
      await loadDashboard({ quiet: true });
    } catch (err) {
      errBox.textContent = String(err);
      errBox.classList.remove("hidden");
    }
  });

  el("alias-modal-close").addEventListener("click", closeAliasModal);
  el("alias-cancel-btn").addEventListener("click", closeAliasModal);
  el("alias-form").addEventListener("submit", async (e) => {
    e.preventDefault();
    if (!state.editingAliasPeer) return;
    try {
      await invoke("update_peer_alias", {
        peer: state.editingAliasPeer,
        alias: el("alias-input").value.trim(),
      });
      closeAliasModal();
      showToast("Zaktualizowano alias urządzenia.");
      await loadDashboard({ quiet: true });
    } catch (err) {
      showToast(String(err));
    }
  });
});
