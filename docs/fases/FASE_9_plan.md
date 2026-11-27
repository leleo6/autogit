# FASE 9 — Plan: Interfaz gráfica vanilla

## 1. Objetivo
Construir la interfaz completa de PushBot en HTML5 + CSS3 + JavaScript vanilla (sin frameworks ni bundler), accesible, responsive, con tema claro/oscuro y cuatro vistas operativas conectadas por IPC a `src-tauri`.

## 2. Alcance
- Vistas en `ui/`:
  - **Panel**: resumen de pushes de hoy (`hechos / planeados`), próximo push programado, estado del programador, acciones (`Ejecutar ahora`, `Pausar/Reanudar`) y flujo de **Modo Confirmación** (mostrar `git diff` y mensaje de commit con botones Aprobar / Rechazar antes del push).
  - **Proyectos**: formulario para crear proyectos (`crear_proyecto`), lista de proyectos con barra de progreso y detalle de fases.
  - **Historial**: historial de `runs` diarios, commits realizados (`commit_sha`) y errores registrados.
  - **Configuración**: gestión segura de secretos (`GITHUB_TOKEN`, clave FreeLLMAPI), `base_url`, `model`, usuario/email GitHub, min/max pushes, horario, `dry_run`, modo confirmación y `autostart`.

## 3. Archivos a crear o modificar
- `ui/index.html`, `ui/styles.css`, `ui/app.js`
- `src-tauri/src/commands.rs`, `src-tauri/src/lib.rs` (comandos IPC completos para vistas y aprobación/rechazo)

## 4. Criterios de aceptación
- Cero scripts o estilos en línea (compatible con CSP estricta).
- Navegación por teclado, etiquetas ARIA, diseño responsive y cambio de tema claro/oscuro.

## 5. Riesgos y mitigaciones
- Escapar correctamente texto proveniente de diffs/errores en el DOM usando `textContent` (nunca `innerHTML` con datos no confiables) para prevenir XSS.
