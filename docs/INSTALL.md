# Installing Moodle Craft

Moodle Craft is one program (`moodle-craft`): no installer, no terminal.

## Where to download

Releases: the **Releases** page of the GitHub repository. Pick the file for your system:

- Windows: `moodle-craft-windows-x86_64.zip` (contains `moodle-craft.exe`).
- Linux: `moodle-craft-linux-x86_64.tar.gz` (contains `moodle-craft`, `moodle-craft.desktop` and `moodle-craft.png`; needs a desktop with X11 or Wayland and OpenGL).

Any pull request also uploads both files as artifacts of its `release` run (Actions tab), so a build can be tried before a release exists.

## Windows warning

The program is not code-signed (a certificate costs money and needs an identity). Windows SmartScreen may say "Windows protected your PC": click **More info**, then **Run anyway**. Once.

## First run

1. Unzip it anywhere (for example the Desktop) and double-click `moodle-craft.exe`.
2. Click **Abrir curso…** and choose the `course.toml` of your course. A folder with spaces, accents or on OneDrive is fine.
3. Tabs: **Curso** (is it sound?), **Fuentes** (what was read from each document), **Preguntas** (each question next to the highlighted passage that backs it), **Revisión** (approve or reject proposed questions), **Construir** (create the files).
4. **Construir curso** writes `build/course.mbz` and `build/report.md` next to `course.toml`. With errors it writes nothing and says what to fix.

### Linux: menu entry (optional)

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

---

## Para la profesora (una página)

1. Descarga el archivo y descomprímelo. Haz doble clic en **moodle-craft**.
2. Si Windows avisa de «programa no reconocido»: **Más información** y luego **Ejecutar de todos modos**.
3. Pulsa **Abrir curso…** y elige el archivo `course.toml` que te ha dado Valentín.
4. En **Preguntas** verás cada pregunta junto al texto del documento en que se apoya, con la frase resaltada en amarillo. Lee y comprueba que respalda la respuesta.
5. En **Revisión** aparecen las preguntas nuevas. Escribe tu nombre y pulsa **Aprobar** o **Rechazar**.
6. En **Construir** pulsa **Construir curso**. Se crean `course.mbz` (para subir a Moodle: Administración del curso > Restaurar) y `report.md` (el informe de revisión), en la carpeta `build` de tu curso.
