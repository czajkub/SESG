# /// script
# requires-python = ">=3.11"
# dependencies = ["openpyxl"]
# ///
"""Generate data/adjectives.csv: common English adjectives usable before a noun.

Run:  uv run scripts/gen_adjectives.py

Pipeline (raw sources are downloaded into data/raw/ only if missing; that dir is gitignored):

1. Selection + frequency order - NGSL 1.2 lemmas whose dominant PoS in SUBTLEX-US
   is "Adjective" (same as gen_nouns.py / gen_verbs.py).
2. Wiktionary adjective entries - per-word files from kaikki.org, only the selected
   words are fetched; slimmed English adjective entries are cached in
   data/raw/kaikki-adjectives/.
3. Dropped: adjectives whose main (first non-archaic) sense is tagged "predicative",
   i.e. they cannot stand before a noun (afraid, alone, asleep: *"the afraid dog"*),
   and words with no Wiktionary adjective entry.
4. use_an - true if the word starts with a vowel *sound*, from Wiktionary IPA
   (an old dog, a useful tool); spelling-based fallback if no IPA is available.
"""

import csv
import json
import sys
import time
import urllib.error
import urllib.request
from collections import defaultdict

from sources import RAW, ROOT, USER_AGENT, ngsl_lemmas, subtlex_dominant_pos

OUT = ROOT / "data" / "adjectives.csv"
CACHE = RAW / "kaikki-adjectives"
KAIKKI_WORD_URL = "https://kaikki.org/dictionary/English/meaning/{a}/{ab}/{word}.jsonl"

SKIP_SENSE_TAGS = {
    "obsolete", "archaic", "rare", "dialectal", "nonstandard", "dated",
    "form-of", "alt-of", "humorous", "nonce-word",
}
# only these fields are cached; full entries carry megabytes of translations
KEEP_KEYS = ("word", "pos", "lang_code", "etymology_number", "head_templates", "sounds")

IPA_VOWELS = set("aeiouæɑɒɔəɛɜɪʊʌɐøœɘɵɞɨʉɯɤ")
IPA_SKIP = set("/[ˈˌ.(")


def slim(entry: dict) -> dict:
    out = {k: entry[k] for k in KEEP_KEYS if k in entry}
    out["senses"] = [{"tags": s["tags"]} if "tags" in s else {} for s in entry.get("senses", [])]
    return out


def wiktionary_adjectives(word: str) -> list[dict]:
    """English adjective entries for `word`, fetched once and cached."""
    path = CACHE / f"{word}.jsonl"
    if not path.exists():
        url = KAIKKI_WORD_URL.format(a=word[0], ab=word[:2], word=word)
        req = urllib.request.Request(url, headers={"User-Agent": USER_AGENT})
        try:
            with urllib.request.urlopen(req) as resp:
                lines = resp.read().decode("utf-8").splitlines()
        except urllib.error.HTTPError as e:
            if e.code != 404:
                raise
            lines = []
        keep = [slim(e) for l in lines
                if (e := json.loads(l)).get("lang_code") == "en" and e.get("pos") == "adj"]
        CACHE.mkdir(parents=True, exist_ok=True)
        path.write_text("".join(json.dumps(e) + "\n" for e in keep), encoding="utf-8")
        time.sleep(0.2)  # be polite to kaikki.org
    entries = [json.loads(l) for l in path.read_text(encoding="utf-8").splitlines()]
    entries.sort(key=lambda e: e.get("etymology_number") or 0)
    return entries


def predicative_only(entries: list[dict]) -> bool:
    """True if the main (first non-archaic) sense is tagged "predicative"."""
    for e in entries:
        for s in e.get("senses", []):
            tags = set(s.get("tags", []))
            if tags & SKIP_SENSE_TAGS:
                continue
            return "predicative" in tags
    return False


def starts_with_vowel_sound(word: str, entries: list[dict]) -> bool:
    for e in entries:
        for s in e.get("sounds", []):
            ipa = s.get("ipa")
            if not ipa:
                continue
            first = next((c for c in ipa if c not in IPA_SKIP), None)
            if first:
                return first in IPA_VOWELS
    return word[0] in "aeiou"


def main() -> None:
    pos = subtlex_dominant_pos()
    candidates = [w for w in ngsl_lemmas() if pos.get(w) == "Adjective" and w.isalpha()]

    rows, dropped = [], defaultdict(list)
    for i, word in enumerate(candidates, 1):
        print(f"\r[{i}/{len(candidates)}] {word:<20}", end="", file=sys.stderr)
        entries = wiktionary_adjectives(word)
        if not entries:
            dropped["no Wiktionary adjective entry"].append(word)
            continue
        if predicative_only(entries):
            dropped["predicative only"].append(word)
            continue
        rows.append([word, "true" if starts_with_vowel_sound(word, entries) else "false", i])
    print(file=sys.stderr)

    with OUT.open("w", newline="") as f:
        w = csv.writer(f)
        w.writerow(["adjective", "use_an", "freq_rank"])
        w.writerows(rows)
    print(f"wrote {len(rows)} adjectives to {OUT.relative_to(ROOT)}")
    for reason, words in dropped.items():
        print(f"dropped {len(words)} ({reason}): {' '.join(words)}")


if __name__ == "__main__":
    main()
