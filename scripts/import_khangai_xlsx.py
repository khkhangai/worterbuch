"""
Convert Khangai math Woerter.xlsx (col B = German, col C = Mongolian) to dictpress CSV.
Usage: py -3.12 scripts/import_khangai_xlsx.py [path/to/file.xlsx] [output.csv]
"""
from __future__ import annotations

import csv
import sys
from pathlib import Path

try:
    import openpyxl
except ImportError:
    print("Install openpyxl: pip install openpyxl", file=sys.stderr)
    sys.exit(1)

DEFAULT_XLSX = Path.home() / "Downloads" / "Khangai math Woerter.xlsx"


def main() -> None:
    xlsx = Path(sys.argv[1]) if len(sys.argv) > 1 else DEFAULT_XLSX
    out = Path(sys.argv[2]) if len(sys.argv) > 2 else Path(__file__).resolve().parent.parent / "data" / "import_khangai.csv"

    if not xlsx.is_file():
        print(f"File not found: {xlsx}", file=sys.stderr)
        sys.exit(1)

    out.parent.mkdir(parents=True, exist_ok=True)

    wb = openpyxl.load_workbook(xlsx, read_only=True, data_only=True)
    ws = wb.active
    n = 0
    with out.open("w", encoding="utf-8", newline="") as f:
        w = csv.writer(f, quoting=csv.QUOTE_MINIMAL)
        for row in ws.iter_rows(values_only=True):
            if row is None or len(row) < 3:
                continue
            de = row[1]
            mn = row[2]
            if de is None or mn is None:
                continue
            de_s = str(de).strip()
            mn_s = str(mn).strip()
            if not de_s or not mn_s:
                continue
            # Main entry (German headword) + one definition (Mongolian).
            w.writerow(
                ["-", "", de_s, "german", "", "default:german", "", "", "", "", "{}"]
            )
            w.writerow(
                ["^", "", mn_s, "mongolian", "", "default:simple", "", "", "", "noun", "{}"]
            )
            n += 1
    wb.close()
    print(f"Wrote {n} headwords ({n * 2} CSV lines) to {out}")


if __name__ == "__main__":
    main()
