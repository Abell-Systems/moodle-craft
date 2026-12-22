import tempfile
import unittest
import zipfile
from pathlib import Path

from moodle_craft.sources import label, load_articles
from moodle_craft.spec import SpecError

A = 'xmlns:a="http://schemas.openxmlformats.org/drawingml/2006/main" xmlns:p="http://schemas.openxmlformats.org/presentationml/2006/main"'


def slide(*paragraphs):
    body = "".join("<a:p>" + "".join(f"<a:r><a:t>{run}</a:t></a:r>" for run in runs) + "</a:p>" for runs in paragraphs)
    return f"<p:sld {A}><p:cSld><p:spTree><p:sp><p:txBody>{body}</p:txBody></p:sp></p:spTree></p:cSld></p:sld>"


def make_pptx(path: Path, slides_in_show_order: list[str]):
    """File names follow creation order; the show order is slideN reversed, like a deck whose slides were moved."""
    n = len(slides_in_show_order)
    with zipfile.ZipFile(path, "w") as z:
        rels = "".join(f'<Relationship Id="rId{i}" Target="slides/slide{i}.xml"/>' for i in range(1, n + 1))
        z.writestr("ppt/_rels/presentation.xml.rels",
                   f'<Relationships xmlns="http://schemas.openxmlformats.org/package/2006/relationships">{rels}</Relationships>')
        ids = "".join(f'<p:sldId id="{255 + i}" r:id="rId{i}"/>' for i in range(n, 0, -1))
        z.writestr("ppt/presentation.xml",
                   f'<p:presentation {A} xmlns:r="http://schemas.openxmlformats.org/officeDocument/2006/relationships"><p:sldIdLst>{ids}</p:sldIdLst></p:presentation>')
        for i, xml in enumerate(slides_in_show_order[::-1], 1):
            z.writestr(f"ppt/slides/slide{i}.xml", xml)


class SourceFormatsTest(unittest.TestCase):
    def setUp(self):
        tmp = tempfile.TemporaryDirectory()
        self.addCleanup(tmp.cleanup)
        self.dir = Path(tmp.name)

    def test_shouldSplitPagesByFormFeedWhenTextHasNoArticles(self):
        path = self.dir / "book.txt"
        path.write_text("Capítulo 1\nla oferta\f\nla demanda\f\n", encoding="utf-8")
        self.assertEqual(load_articles(path), {"p1": "Capítulo 1\nla oferta", "p2": "la demanda"})

    def test_shouldKeepArticlesWhenTextHasArticlesAndFormFeeds(self):
        path = self.dir / "law.txt"
        path.write_text("**Art. 1. Uno.** texto\f\n\n**Art. 2. Dos.** otro", encoding="utf-8")
        self.assertEqual(list(load_articles(path)), ["1", "2"])

    def test_shouldReadSlidesInPresentationOrder(self):
        path = self.dir / "deck.pptx"
        make_pptx(path, [slide(["Elasticidad"]), slide(["Precio ", "y cantidad"], ["segunda línea"])])
        slides = load_articles(path)
        self.assertEqual(list(slides), ["s1", "s2"])
        self.assertEqual(slides["s1"], "Elasticidad")
        self.assertEqual(slides["s2"], "Precio y cantidad\nsegunda línea")

    def test_shouldRaiseSpecErrorWhenPresentationIsNotAPptx(self):
        path = self.dir / "bad.pptx"
        path.write_text("no soy un zip", encoding="utf-8")
        with self.assertRaises(SpecError):
            load_articles(path)

    def test_shouldNameEachKindOfPlace(self):
        self.assertEqual([label("12"), label("12a"), label("p3"), label("s5")], ["art. 12", "art. 12a", "pág. 3", "diapositiva 5"])


if __name__ == "__main__":
    unittest.main()
