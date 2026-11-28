"""Unit tests for the comment lint scanner."""

import sys
import unittest
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parent))
import comment_lint as cl


def bodies(text):
    return [body for _, body in cl.rust_comments(text)]


class RustScanner(unittest.TestCase):
    def test_finds_line_doc_and_block_comments(self):
        text = "//! m\n/// d\nlet a = 1; // t\n/* b /* nested */ */\n"
        self.assertEqual(bodies(text), ["//! m", "/// d", "// t", "/* */"])

    def test_ignores_slashes_inside_strings_chars_and_lifetimes(self):
        text = 'let u = "https://x"; let r = r#"a // b "# ; let c = \'/\'; fn f<\'a>(x: &\'a str) {}\nlet e = "\\" // still string";\n'
        self.assertEqual(bodies(text), [])

    def test_reports_line_numbers_after_multiline_strings(self):
        self.assertEqual(cl.rust_comments('let s = "a\nb";\n// here\n'), [(3, "// here")])


class Exemptions(unittest.TestCase):
    def test_safety_block_and_its_continuation_are_exempt(self):
        path = Path(__file__).resolve().parent / "_fixture.rs"
        path.write_text("// SAFETY: one\n// two\nunsafe {}\n// plain\n")
        try:
            self.assertEqual(cl.comments(path.relative_to(cl.ROOT).as_posix()), [(4, "// plain")])
        finally:
            path.unlink()


class PythonScanner(unittest.TestCase):
    def test_hash_in_string_is_not_a_comment(self):
        self.assertEqual(cl.python_comments('x = "#no"  # yes\n'), [(1, "# yes")])


if __name__ == "__main__":
    unittest.main()
