import sys,unittest
from pathlib import Path
SCRIPTS=Path(__file__).resolve().parents[1]
if str(SCRIPTS) not in sys.path:sys.path.insert(0,str(SCRIPTS))
import check_notices

class NoticeInventoryTests(unittest.TestCase):
    def test_coverage_is_distinct_from_missing_text_and_legal_approval(self):
        metadata={"packages":[{"name":"one","version":"1.0.0","source":"registry+https://example.invalid"}]}
        result=check_notices.inventory(metadata,"one 1.0.0 | MIT | no top-level notice file in crate archive\n")
        self.assertTrue(result["coverage_matches"]);self.assertFalse(result["legal_approval"])
        self.assertEqual(result["notice_text_gaps"],["one 1.0.0"])
    def test_missing_extra_or_duplicate_rows_are_errors(self):
        metadata={"packages":[{"name":"one","version":"1.0.0","source":"registry+https://example.invalid"}]}
        for text in ["", "two 1.0.0 | MIT | LICENSE [text]\n", "one 1.0.0 | MIT | LICENSE\none 1.0.0 | MIT | LICENSE\n"]:
            with self.subTest(text=text):
                with self.assertRaises(ValueError):check_notices.inventory(metadata,text)
if __name__=="__main__":unittest.main()
