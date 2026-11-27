document.addEventListener("DOMContentLoaded", () => {
  const invoke = window.__TAURI__?.core?.invoke;
  const listen = window.__TAURI__?.event?.listen;

  const toastEl = document.getElementById("toast");
  const navButtons = Array.from(document.querySelectorAll(".nav-btn"));
  const views = {
    panel: document.getElementById("view-panel"),
    projects: document.getElementById("view-projects"),
    history: document.getElementById("view-history"),
    settings: document.getElementById("view-settings"),
  };

  function showToast(msg, isError = false) {
    if (!toastEl) return;
    toastEl.textContent = msg;
    toastEl.hidden = false;
    toastEl.className = isError ? "toast is-err" : "toast";
    setTimeout(() => {
      toastEl.hidden = true;
    }, 5000);
  }

  function applySavedTheme() {
    const saved = localStorage.getItem("pushbot-theme") || "dark";
    document.documentElement.setAttribute("data-theme", saved);
  }

  document.getElementById("theme-toggle")?.addEventListener("click", () => {
    const current = document.documentElement.getAttribute("data-theme") || "dark";
    const next = current === "dark" ? "light" : "dark";
    document.documentElement.setAttribute("data-theme", next);
    localStorage.setItem("pushbot-theme", next);
  });

  function switchView(target) {
    navButtons.forEach((btn) => {
      const active = btn.dataset.view === target;
      btn.classList.toggle("is-active", active);
      btn.setAttribute("aria-selected", active ? "true" : "false");
    });
    Object.entries(views).forEach(([key, el]) => {
      if (el) el.hidden = key !== target;
    });
  }

  navButtons.forEach((btn) => {
    btn.addEventListener("click", () => {
      const view = btn.dataset.view;
      if (view) switchView(view);
      if (view === "projects") loadProjects();
      if (view === "history") loadHistory();
      if (view === "settings") loadConfig();
    });
  });

  async function safeInvoke(cmd, args = {}) {
    if (typeof invoke !== "function") {
      throw new Error("Tauri IPC no disponible fuera de la aplicación.");
    }
    return invoke(cmd, args);
  }

  async function loadPing() {
    const metaEl = document.getElementById("ipc-meta");
    try {
      const resp = await safeInvoke("ping");
      if (metaEl) {
        metaEl.textContent = `${resp.app_name} v${resp.version} · IPC ${resp.status}`;
      }
    } catch (err) {
      if (metaEl) metaEl.textContent = String(err);
    }
  }

  async function loadDashboard() {
    try {
      const snap = await safeInvoke("get_dashboard_state");
      const pushesEl = document.getElementById("kpi-pushes");
      const dateEl = document.getElementById("kpi-date");
      const nextEl = document.getElementById("kpi-next-slot");
      const slotsEl = document.getElementById("kpi-slots-list");
      const stateEl = document.getElementById("kpi-engine-state");
      const modesEl = document.getElementById("kpi-modes");
      const pauseBtn = document.getElementById("btn-pause");
      const approvalCard = document.getElementById("approval-card");

      if (pushesEl) pushesEl.textContent = `${snap.pushes_hechos} / ${snap.pushes_planeados}`;
      if (dateEl) dateEl.textContent = snap.fecha;
      if (nextEl) nextEl.textContent = snap.next_slot || "Completado";
      if (slotsEl) {
        slotsEl.textContent = snap.scheduled_slots.length
          ? `Ranuras: ${snap.scheduled_slots.join(", ")}`
          : "Sin ranuras";
      }
      if (stateEl) {
        stateEl.textContent = snap.running
          ? "Ejecutando"
          : snap.paused
          ? "Pausado"
          : "Activo";
      }
      if (pauseBtn) {
        pauseBtn.textContent = snap.paused ? "Reanudar" : "Pausar";
      }
      if (modesEl) {
        const flags = [];
        if (snap.confirmation_mode) flags.push("Confirmación manual");
        if (snap.dry_run) flags.push("Dry-run");
        modesEl.textContent = flags.length ? flags.join(" · ") : "Automático";
      }

      if (approvalCard) {
        if (snap.pending_approval) {
          approvalCard.hidden = false;
          const p = snap.pending_approval;
          const meta = document.getElementById("approval-meta");
          const msg = document.getElementById("approval-commit-msg");
          const diff = document.getElementById("approval-diff");
          if (meta) {
            meta.textContent = `Proyecto: ${p.project_name} · Fase #${p.phase_order}: ${p.phase_title} (${p.diff.changed_files.length} archivos, ${p.diff.total_bytes} bytes)`;
          }
          if (msg) msg.textContent = p.commit_message;
          if (diff) diff.textContent = p.diff.diff_text || "(sin diff textual)";
        } else {
          approvalCard.hidden = true;
        }
      }
    } catch (err) {
      showToast(String(err), true);
    }
  }

  document.getElementById("btn-pause")?.addEventListener("click", async () => {
    try {
      await safeInvoke("toggle_pause", { paused: null });
      await loadDashboard();
    } catch (err) {
      showToast(String(err), true);
    }
  });

  document.getElementById("btn-run-now")?.addEventListener("click", async (ev) => {
    const btn = ev.currentTarget;
    btn.disabled = true;
    try {
      const res = await safeInvoke("run_now");
      showToast(res.message, res.kind === "failed");
      await loadDashboard();
    } catch (err) {
      showToast(String(err), true);
    } finally {
      btn.disabled = false;
    }
  });

  document.getElementById("btn-approve")?.addEventListener("click", async (ev) => {
    const btn = ev.currentTarget;
    btn.disabled = true;
    try {
      const res = await safeInvoke("approve_pending_push");
      showToast(res.message, res.kind === "failed");
      await loadDashboard();
    } catch (err) {
      showToast(String(err), true);
    } finally {
      btn.disabled = false;
    }
  });

  document.getElementById("btn-reject")?.addEventListener("click", async () => {
    try {
      await safeInvoke("reject_pending_push");
      showToast("Cambios rechazados y revertidos.");
      await loadDashboard();
    } catch (err) {
      showToast(String(err), true);
    }
  });

  async function loadProjects() {
    const container = document.getElementById("projects-list");
    if (!container) return;
    container.textContent = "";

    try {
      const projects = await safeInvoke("listar_proyectos");
      if (!projects.length) {
        const empty = document.createElement("p");
        empty.className = "muted";
        empty.textContent = "Aún no hay proyectos creados.";
        container.appendChild(empty);
        return;
      }

      for (const item of projects) {
        const p = item.project;
        const card = document.createElement("article");
        card.className = "card";

        const head = document.createElement("div");
        head.className = "view-header";
        const titleWrap = document.createElement("div");
        const h3 = document.createElement("h3");
        h3.textContent = `${p.nombre} (${p.stack})`;
        const ideaP = document.createElement("p");
        ideaP.className = "muted";
        ideaP.textContent = p.idea;
        titleWrap.append(h3, ideaP);

        const badge = document.createElement("span");
        badge.className = "pill pill-ok";
        badge.textContent = `${item.completed_phases}/${item.total_phases} fases · ${p.estado}`;
        head.append(titleWrap, badge);

        const bar = document.createElement("div");
        bar.className = "progress-bar";
        const fill = document.createElement("div");
        fill.className = "progress-fill";
        const pct = item.total_phases ? Math.round((item.completed_phases / item.total_phases) * 100) : 0;
        fill.style.width = `${pct}%`;
        bar.appendChild(fill);

        const toggleBtn = document.createElement("button");
        toggleBtn.type = "button";
        toggleBtn.className = "btn btn-secondary";
        toggleBtn.textContent = "Ver fases";

        const phaseList = document.createElement("ul");
        phaseList.className = "phase-list";
        phaseList.hidden = true;

        toggleBtn.addEventListener("click", async () => {
          if (!phaseList.hidden) {
            phaseList.hidden = true;
            toggleBtn.textContent = "Ver fases";
            return;
          }
          const phases = await safeInvoke("obtener_fases_proyecto", { projectId: p.id });
          phaseList.textContent = "";
          for (const ph of phases) {
            const li = document.createElement("li");
            li.className = "phase-item";
            const left = document.createElement("span");
            left.textContent = `#${ph.orden} · ${ph.titulo}`;
            const right = document.createElement("span");
            right.className = "pill";
            right.textContent = ph.commit_sha
              ? `${ph.estado} (${ph.commit_sha.slice(0, 7)})`
              : ph.estado;
            li.append(left, right);
            phaseList.appendChild(li);
          }
          phaseList.hidden = false;
          toggleBtn.textContent = "Ocultar fases";
        });

        card.append(head, bar, toggleBtn, phaseList);
        container.appendChild(card);
      }
    } catch (err) {
      showToast(String(err), true);
    }
  }

  document.getElementById("project-form")?.addEventListener("submit", async (ev) => {
    ev.preventDefault();
    const btn = document.getElementById("btn-create-project");
    if (btn) btn.disabled = true;
    try {
      const nombre = document.getElementById("proj-name").value;
      const stack = document.getElementById("proj-stack").value;
      const idea = document.getElementById("proj-idea").value;
      const repoUrl = document.getElementById("proj-repo").value || null;
      const created = await safeInvoke("crear_proyecto", { nombre, idea, stack, repoUrl });
      showToast(`Proyecto '${created.project.nombre}' creado con ${created.phases.length} fases.`);
      ev.target.reset();
      await loadProjects();
    } catch (err) {
      showToast(String(err), true);
    } finally {
      if (btn) btn.disabled = false;
    }
  });

  async function loadHistory() {
    const runsTbody = document.getElementById("runs-tbody");
    const actTbody = document.getElementById("activity-tbody");
    if (!runsTbody || !actTbody) return;

    try {
      const hist = await safeInvoke("obtener_historial");
      runsTbody.textContent = "";
      for (const run of hist.runs) {
        const tr = document.createElement("tr");
        [
          run.fecha,
          String(run.pushes_planeados),
          String(run.pushes_hechos),
          run.scheduled_slots.join(", "),
          run.notas || "-",
        ].forEach((val) => {
          const td = document.createElement("td");
          td.textContent = val;
          tr.appendChild(td);
        });
        runsTbody.appendChild(tr);
      }

      actTbody.textContent = "";
      for (const act of hist.activity) {
        const tr = document.createElement("tr");
        [
          act.timestamp,
          act.level,
          act.commit_sha ? act.commit_sha.slice(0, 7) : "-",
          act.commit_message || act.error_message || "-",
        ].forEach((val) => {
          const td = document.createElement("td");
          td.textContent = val;
          tr.appendChild(td);
        });
        actTbody.appendChild(tr);
      }
    } catch (err) {
      showToast(String(err), true);
    }
  }

  document.getElementById("btn-refresh-history")?.addEventListener("click", loadHistory);

  function renderSecretBadges(secrets) {
    const ghBadge = document.getElementById("badge-gh-secret");
    const llmBadge = document.getElementById("badge-llm-secret");
    if (ghBadge) {
      ghBadge.textContent = secrets.has_github_token ? "Configurado" : "Sin configurar";
      ghBadge.className = secrets.has_github_token ? "pill pill-ok" : "pill pill-warn";
    }
    if (llmBadge) {
      llmBadge.textContent = secrets.has_llm_api_key ? "Configurado" : "Sin configurar";
      llmBadge.className = secrets.has_llm_api_key ? "pill pill-ok" : "pill pill-warn";
    }
  }

  let currentConfig = null;

  async function loadConfig() {
    try {
      const snap = await safeInvoke("get_config");
      currentConfig = snap.config;
      renderSecretBadges(snap.secrets);

      document.getElementById("cfg-base-url").value = snap.config.base_url;
      document.getElementById("cfg-model").value = snap.config.model;
      document.getElementById("cfg-gh-user").value = snap.config.github_user;
      document.getElementById("cfg-gh-email").value = snap.config.github_email;
      document.getElementById("cfg-min-pushes").value = snap.config.min_pushes_per_day;
      document.getElementById("cfg-max-pushes").value = snap.config.max_pushes_per_day;
      document.getElementById("cfg-start-hour").value = snap.config.allowed_start_hour;
      document.getElementById("cfg-end-hour").value = snap.config.allowed_end_hour;
      document.getElementById("cfg-max-bytes").value = snap.config.max_commit_bytes;
      document.getElementById("cfg-confirm").checked = snap.config.confirmation_mode;
      document.getElementById("cfg-dry-run").checked = snap.config.dry_run;
      document.getElementById("cfg-autostart").checked = snap.config.autostart;
    } catch (err) {
      showToast(String(err), true);
    }
  }

  document.getElementById("settings-form")?.addEventListener("submit", async (ev) => {
    ev.preventDefault();
    try {
      const updated = {
        ...(currentConfig || {}),
        app_name: currentConfig?.app_name || "PushBot",
        log_level: currentConfig?.log_level || "info",
        base_url: document.getElementById("cfg-base-url").value.trim(),
        model: document.getElementById("cfg-model").value.trim(),
        github_user: document.getElementById("cfg-gh-user").value.trim(),
        github_email: document.getElementById("cfg-gh-email").value.trim(),
        min_pushes_per_day: Number(document.getElementById("cfg-min-pushes").value),
        max_pushes_per_day: Number(document.getElementById("cfg-max-pushes").value),
        allowed_start_hour: Number(document.getElementById("cfg-start-hour").value),
        allowed_end_hour: Number(document.getElementById("cfg-end-hour").value),
        max_commit_bytes: Number(document.getElementById("cfg-max-bytes").value),
        confirmation_mode: document.getElementById("cfg-confirm").checked,
        dry_run: document.getElementById("cfg-dry-run").checked,
        autostart: document.getElementById("cfg-autostart").checked,
      };
      const snap = await safeInvoke("save_config", { config: updated });
      currentConfig = snap.config;
      showToast("Configuración guardada.");
      await loadDashboard();
    } catch (err) {
      showToast(String(err), true);
    }
  });

  async function saveSecretFromInput(key, inputId) {
    const input = document.getElementById(inputId);
    if (!input) return;
    try {
      const status = await safeInvoke("set_secret", { key, value: input.value });
      input.value = "";
      renderSecretBadges(status);
      showToast("Secreto guardado en el llavero del sistema.");
    } catch (err) {
      showToast(String(err), true);
    }
  }

  async function deleteSecretKey(key) {
    try {
      const status = await safeInvoke("delete_secret", { key });
      renderSecretBadges(status);
      showToast("Secreto eliminado del llavero.");
    } catch (err) {
      showToast(String(err), true);
    }
  }

  document.getElementById("btn-save-gh-secret")?.addEventListener("click", () => {
    saveSecretFromInput("git_hub_token", "input-gh-secret");
  });
  document.getElementById("btn-del-gh-secret")?.addEventListener("click", () => {
    deleteSecretKey("git_hub_token");
  });
  document.getElementById("btn-save-llm-secret")?.addEventListener("click", () => {
    saveSecretFromInput("free_llm_api_key", "input-llm-secret");
  });
  document.getElementById("btn-del-llm-secret")?.addEventListener("click", () => {
    deleteSecretKey("free_llm_api_key");
  });

  if (typeof listen === "function") {
    listen("pushbot:state-changed", () => {
      loadDashboard();
    });
  }

  applySavedTheme();
  loadPing();
  loadDashboard();
  loadConfig();
});
