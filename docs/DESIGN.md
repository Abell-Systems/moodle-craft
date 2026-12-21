# Compilador de curso: diseño

> **Estado:** pendiente de aprobación de Valentín (2026-12-21). Hasta entonces no se escribe código. Las decisiones que son del autor van marcadas como **decidido**; las que he tomado yo, como **mi decisión**, para que se puedan corregir.

## 1. Intención
Automatizar el proceso de diseñar un curso: estructura, sistema de evaluación, tests y banco de preguntas. Y que sea **transparente**: cualquier persona que valide el curso (Ana, la university, un revisor externo) puede comprobar de dónde sale cada elemento y por qué, sin tener que creérselo. Primero lo usa Valentín para sus cursos; después, otros autores. **Decidido.**

Por qué ahora: este curso ya tiene la mitad del sistema hecho a mano (`curso/horas.toml`, trazabilidad por módulo, 13 preguntas del corpus con comprobación contra el texto, generador de la estructura en Moodle). Falta unirlo en una sola herramienta, ampliarlo a tests y banco de preguntas y dejarlo en un formato que otro autor pueda usar.

## 2. Objetivos, no objetivos y antiobjetivos
**Objetivos**
1. Un archivo de datos describe el curso; de él salen la estructura en Moodle, las rúbricas, el banco de preguntas, las tablas de trazabilidad y las comprobaciones.
2. **Cada pregunta y cada criterio de evaluación se pueden seguir hasta su origen:** resultado de aprendizaje, unidad, y fragmento exacto del documento fuente que respalda la respuesta. Una herramienta lo comprueba y falla si no se cumple.
3. La IA puede proponer borradores, pero **nada entra en el curso sin aprobación del autor**, y cada propuesta guarda quién la hizo, cuándo, con qué entrada y quién la aprobó.
4. Funciona con herramientas ya presentes en la máquina del autor (Python estándar, Docker para Moodle local). Sin servicios de pago ni cuentas.

**No objetivos (por ahora)**
- Interfaz web, cuentas de usuario o alojamiento para otros autores.
- Generar el contenido didáctico completo (vídeos, textos largos). Primero estructura, evaluación y banco de preguntas.
- Conectarse al Moodle de la university con el rol actual (docente colaborador sin edición).

**Antiobjetivos** (aunque «funcione», sería un fallo)
- Preguntas o rúbricas que suenan bien pero no se pueden rastrear a una fuente.
- Un proceso que oculta qué hizo la IA y qué hizo el autor.
- Contenido de relleno generado en bloque sin revisión humana, que es justo lo que se quiere evitar en este curso.

## 3. Restricciones
- El rol actual en el Moodle de la university no permite editar ni, probablemente, importar preguntas o restaurar copias (`docs/MOODLE-UNIVERSITY.md`). La herramienta debe generar archivos que otra persona con permisos pueda cargar.
- Datos ficticios en pruebas; ningún dato personal ni contraseña en el repositorio.
- Debe convivir con `curso/horas.toml` y `tools/check_horas.py` sin romperlos.

## 4. Enfoques considerados
| Enfoque | Qué es | Resultado |
|---|---|---|
| **A. Compilador de curso** | Un archivo de datos define el curso; generadores deterministas producen los archivos; la IA solo propone borradores aprobables | **Elegido por Valentín** |
| B. Asistente conversacional | Un agente genera todo y el autor corrige | Descartado: trazabilidad débil, contradice la transparencia |
| C. Aplicación web para otros autores | Formularios, cuentas, alojamiento | Descartado por ahora: es prematuro; se reconsidera si otros autores lo piden |

## 5. Diseño (enfoque A)
### 5.1 Flujo
`spec del curso` → **validar** (comprobaciones de coherencia y de fuentes) → **generar** (Moodle, banco de preguntas, trazabilidad, informe) → **informe de auditoría** legible para el validador.
Las propuestas de la IA entran por una carpeta aparte, `propuestas/`, y pasan a la spec solo con una marca de aprobación del autor.

### 5.2 Qué contiene la spec (mi decisión: TOML)
- **Resultados de aprendizaje** y su relación con módulos.
- **Módulos y unidades:** horas, puntos y evaluación (ya existe en `horas.toml`).
- **Fuentes:** documentos con versión y estado (vigente, derogado) y un nombre corto para citarlas. Ejemplo: `convenio-2026`, `convenio-2024` (derogado, no es fuente).
- **Rúbricas:** criterios, niveles y puntos (como las de M3 y M6).
- **Preguntas:** enunciado, tipo, respuesta esperada, unidad, criterio de rúbrica y **verificaciones**: lista de `fuente#artículo#fragmento literal`, que es el formato que ya usa `preguntas.csv`.

TOML porque ya se usa en el proyecto y se lee con la biblioteca estándar de Python, sin dependencias. Si la spec crece, se reparte en varios archivos por módulo.

### 5.3 Validaciones («transparencia» ejecutable)
1. Las horas y los puntos suman lo que debe (la lógica actual de `check_horas.py`).
2. Cada resultado de aprendizaje tiene al menos una unidad, una actividad y un criterio de evaluación.
3. Cada criterio de rúbrica tiene evidencia en alguna unidad.
4. **Cada pregunta tiene verificaciones y todas se cumplen:** el artículo existe y el fragmento aparece literal. Una pregunta cuya respuesta cita una fuente derogada se rechaza o se marca como «trampa deliberada».
5. Las preguntas de tipo «ausente» comprueban que el fragmento no está en ninguna fuente.
6. Cobertura: informe de qué artículos de las fuentes no tienen ninguna pregunta.

### 5.4 Generadores
- **Banco de preguntas en formato Moodle XML**, para importar con permisos de edición. *(Mi decisión: XML porque conserva categorías, retroalimentación y varios tipos de pregunta; GIFT es más simple pero pierde metadatos.)*
- **Estructura del curso y rúbricas:** lo que hace hoy `tools/moodle/`, pasando a leer la spec nueva.
- **Tablas de trazabilidad** por módulo (el equivalente a `TRAZABILIDAD.md`), generadas, no escritas a mano.
- **Informe de auditoría:** una página que lista cada elemento, su origen, quién lo propuso, quién lo aprobó y qué comprobaciones pasó.

### 5.5 Propuestas de la IA
Una propuesta es un archivo con: contenido sugerido, entrada usada (por ejemplo, un artículo del convenio), modelo y fecha, y estado (`propuesta`, `aprobada`, `rechazada`). Solo las aprobadas se incorporan. Aprobar implica que las verificaciones pasan. **La herramienta no llama a ningún servicio de IA por sí misma en esta primera versión:** las propuestas las genera la persona o un asistente como Claude trabajando con ella, y se guardan en la carpeta. *(Mi decisión: evita claves de API y costes y mantiene el control.)*

## 6. Primer tramo (mi decisión)
**Banco de preguntas y sistema de evaluación del módulo 3**, porque ya tiene corpus, 13 preguntas verificadas y una rúbrica de cinco criterios. Incluye:
1. Pasar `preguntas.csv` a la spec con el esquema de 5.2.
2. Las validaciones 3 a 6, con pruebas.
3. El generador de Moodle XML y el informe de auditoría.
4. Que `tools/moodle/build_course.php` lea la spec.
No incluye todavía M1, M2, M4, M5 y M6, ni los materiales.

## 7. Ubicación (decidido por Valentín)
**En un repositorio nuevo e independiente**, no en `course-repo`. Este curso será su primer ejemplo y su primer usuario. El repositorio se llama `moodle-craft` (elegido por Valentín, 2026-12-21; todos los nombres del código, en inglés); el plan de construcción está en `docs/superpowers/plans/2026-12-21-compilador-de-curso.md`.

## 8. Qué queda para quien lo construya
- Elegir los nombres definitivos del formato (campos y claves) manteniendo compatibilidad con `horas.toml`.
- Tipos de pregunta además de respuesta corta (opción múltiple, verdadero/falso, emparejar) y su mapeo a Moodle XML.
- Cómo marcar las preguntas «trampa» (fuente derogada, ausente, ambigua) para que el test las espere.
- Probar la importación del XML en el Moodle local 5.1.
- Documentar el formato para que otro autor lo use sin preguntar.

## 9. Preguntas abiertas
- ¿El rol que tengas en la university permitirá importar preguntas? Se confirma con el university IT service (`docs/MOODLE-UNIVERSITY.md`). Mientras tanto, el XML se prueba en local.
