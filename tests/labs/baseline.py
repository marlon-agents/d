#!/usr/bin/env python3
"""Fase 0 baseline: measure the Python document stack so the README never
invents numbers. Usage: python3 baseline.py <lab_dir>"""
import sys, time, json

def bench(fn):
    t0 = time.perf_counter()
    out = fn()
    return {"seconds": round(time.perf_counter() - t0, 4), "ok": bool(out)}

def main():
    lab = sys.argv[1] if len(sys.argv) > 1 else "?"
    # TODO: implement per-lab baseline (pdfplumber, openpyxl) and print JSON.
    print(json.dumps({"lab": lab, "status": "not-implemented-yet"}))

if __name__ == "__main__":
    main()
