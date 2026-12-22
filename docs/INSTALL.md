# Installing Moodle Craft

Moodle Craft is one program (`moodle-craft`), with a Windows installer (MSI), a Debian/Ubuntu package (`.deb`) and portable downloads. No terminal needed.

## Where to download

Releases: the **Releases** page of the GitHub repository. Pick the file for your system:

- Windows 11: **`moodle-craft-windows-x86_64.msi`** (Windows Installer: installs in `Program Files`, adds a Start menu entry and appears in Settings > Apps, where it is uninstalled; a newer MSI upgrades the old one). Portable alternative: `moodle-craft-windows-x86_64.zip` (contains `moodle-craft.exe`).
- Debian, Ubuntu and derivatives: **`moodle-craft-linux-x86_64.deb`** (`sudo apt install ./moodle-craft-linux-x86_64.deb`; adds the menu entry and icon; `sudo apt remove moodle-craft` uninstalls). Portable alternative: `moodle-craft-linux-x86_64.tar.gz` (contains `moodle-craft`, `moodle-craft.desktop` and `moodle-craft.png`). Needs a desktop with X11 or Wayland and OpenGL.

Any pull request also uploads both files as artifacts of its `release` run (Actions tab), so a build can be tried before a release exists.

## Windows warning

The MSI and the program are not code-signed (a certificate costs money and needs an identity), which is also why there is no MSIX yet: Windows only installs an MSIX signed by a trusted certificate. Windows SmartScreen may say "Windows protected your PC": click **More info**, then **Run anyway**. To avoid the warning, right-click the downloaded file, **Properties**, tick **Unblock**, **OK** (or `Unblock-File .\moodle-craft-windows-x86_64.msi` in PowerShell) before opening it.

## Updates

When the window opens it asks `api.github.com` for the latest release of `Abell-Systems/moodle-craft` (one anonymous request, no course data). If it is newer, a banner says **Hay una versión nueva**. On Windows, **Actualizar ahora** downloads the MSI, checks its SHA-256 against the one GitHub publishes, runs it (Windows asks for administrator rights, and SmartScreen may warn as for any unsigned installer) and closes the window; the new MSI replaces the old one in place and the courses are untouched. On Linux the banner opens the download page, because a `.deb` needs root. If the check fails (offline, rate limit) nothing is shown. Turn it off with **Herramientas > Buscar actualizaciones al abrir**; **Herramientas > Buscar actualizaciones ahora** checks by hand, and **Ayuda > Acerca de Moodle Craft** and the bar at the bottom of the window show the version. For releases, raise the version in `Cargo.toml` before tagging: the release workflow refuses a tag that disagrees, and CI installs an old MSI and then this one over it.

## First run

1. Windows: double-click the `.msi`, accept the administrator prompt, then open **Moodle Craft** from the Start menu. (With the `.zip`: unzip anywhere and double-click `moodle-craft.exe`.)
2. Click **Abrir curso…** and choose the `course.toml` of your course. A folder with spaces, accents or on OneDrive is fine.
3. Tabs: **Curso** (is it sound?), **Fuentes** (what was read from each document), **Preguntas** (each question next to the highlighted passage that backs it), **Revisión** (approve or reject proposed questions), **Construir** (create the files).
4. **Construir curso** writes `build/course.mbz` and `build/report.md` next to `course.toml`. With errors it writes nothing and says what to fix.

### Linux: menu entry without the `.deb` (optional)

```sh
install -Dm755 moodle-craft ~/.local/bin/moodle-craft
install -Dm644 moodle-craft.png ~/.local/share/icons/hicolor/512x512/apps/moodle-craft.png
install -Dm644 moodle-craft.desktop ~/.local/share/applications/moodle-craft.desktop
```

### Shortcuts and memory

- **Ctrl+O** opens a course; dropping a course folder (or its `course.toml`) on the window opens it too.
- The last course opens by itself next time. It is remembered in `%APPDATA%\moodle-craft` (Windows) or `~/.config/moodle-craft` (Linux).
- The theme follows the system (light or dark).

To check the install without opening a window: `moodle-craft --version`.

Every package also contains `moodle-craft-mcp` (next to `moodle-craft`), the console program an AI client starts to draft a course: see `docs/AI.md`.

---

## Para la profesora (una página)

1. Descarga el archivo **.msi** y haz doble clic. Acepta el aviso de administrador. Después abre **Moodle Craft** desde el menú Inicio.
2. Si Windows avisa de «programa no reconocido»: **Más información** y luego **Ejecutar de todos modos**. Para que no avise, antes de abrir el archivo: clic derecho, **Propiedades**, marca **Desbloquear** y **Aceptar**.
3. Cuando salga un aviso amarillo **«Hay una versión nueva»**, pulsa **Actualizar ahora**: se instala sola y los cursos no se tocan.
4. Pulsa **Abrir curso…** y elige el archivo `course.toml` que te ha dado Valentín.
5. En **Preguntas** verás cada pregunta junto al texto del documento en que se apoya, con la frase resaltada en amarillo. Lee y comprueba que respalda la respuesta.
6. En **Revisión** aparecen las preguntas nuevas. Escribe tu nombre y pulsa **Aprobar** o **Rechazar**.
7. En **Construir** pulsa **Construir curso**. Se crean `course.mbz` (para subir a Moodle: Administración del curso > Restaurar) y `report.md` (el informe de revisión), en la carpeta `build` de tu curso.
