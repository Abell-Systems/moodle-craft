# moodle-craft

Herramienta de línea de comandos para profesorado. A partir de un archivo de datos del curso (TOML) valida la coherencia (puntos, resultados de aprendizaje, fuentes), genera el banco de preguntas en Moodle XML y un informe de auditoría que permite seguir cada pregunta hasta su fuente.

No hace llamadas de red ni a servicios de IA. Solo biblioteca estándar de Python 3.12.

## Pruebas
```
python3 -m unittest discover -s tests -v
```

## Diseño
Ver [docs/DESIGN.md](docs/DESIGN.md).
