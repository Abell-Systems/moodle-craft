"""One-off converter: preguntas.csv of the Atlántica study -> [[questions]] TOML on stdout.

Usage: python3 tools/convert_questions_csv.py preguntas.csv > questions.toml

The CSV was written for the whole course; the example only contains module 3, so
units and criteria outside module 3 fall back to unit 3.10 and the criterion
"Mantenimiento y limitaciones". Criterion names changed since the CSV was written.
"""
import csv
import json
import re
import sys

SOURCES = {"politica": "policy", "convenio-2026": "convention-2026", "convenio-2024": "convention-2024",
           "acuerdo": "agreement", "AUSENTE": "ABSENT"}
KINDS = {"normal": "normal", "ausente": "absent", "derogada": "deprecated", "ambigua": "ambiguous",
         "dos fragmentos": "two_fragments", "límite": "limit", "jerarquía de fuentes": "source_hierarchy"}
CRITERIA = {"Recuperación y uso": "Búsqueda y uso", "Citas y trazabilidad": "Citas y fuentes",
            "Colección y preparación": "Colección y preparación", "Informe y verificación": "Informe y verificación"}
FALLBACK_UNIT, FALLBACK_CRITERION = "3.10", "Mantenimiento y limitaciones"


def unit(raw: str) -> str:
    return next((u for u in re.findall(r"\d+\.\d+", raw) if u.startswith("3.")), FALLBACK_UNIT)


def criterion(raw: str) -> str:
    names = (re.sub(r"^\d+\.\d+ ", "", c.strip()) for c in raw.split(";"))
    return next((CRITERIA[n] for n in names if n in CRITERIA), FALLBACK_CRITERION)


def check(raw: str) -> str:
    source, rest = raw.split("#", 1)
    return f"{SOURCES[source]}#{rest}"


def main(path: str) -> None:
    s = lambda v: json.dumps(v, ensure_ascii=False)
    with open(path, encoding="utf-8", newline="") as f:
        for row in csv.DictReader(f):
            checks = ", ".join(s(check(c)) for c in row["verificaciones"].split(";"))
            print(f"[[questions]]\nn = {row['n']}\nprompt = {s(row['pregunta'])}\nkind = {s(KINDS[row['tipo']])}\n"
                  f"answer = {s(row['respuesta_esperada'])}\nunit = {s(unit(row['unidad']))}\n"
                  f"criterion = {s(criterion(row['criterio_rubrica']))}\nchecks = [{checks}]\n")


if __name__ == "__main__":
    main(sys.argv[1])
