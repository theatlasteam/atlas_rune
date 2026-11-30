from pathlib import Path
import pymupdf as fitz
P=Path(__file__).resolve().parents[1]
for name in ['atlas-horizontal-amber','atlas-symbol-amber','atlas-horizontal-black','atlas-stacked-amber']:
 d=fitz.open(stream=(P/'svg'/f'{name}.svg').read_bytes(),filetype='svg')
 pdf=fitz.open('pdf',d.convert_to_pdf());pdf.save(P/'pdf'/f'{name}.pdf');pdf.close();d.close()
