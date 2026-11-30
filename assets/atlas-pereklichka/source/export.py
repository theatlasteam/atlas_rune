from pathlib import Path
import pymupdf as fitz
P=Path(__file__).resolve().parents[1]
def render(src,dst,w,h):
 d=fitz.open(stream=Path(src).read_bytes(),filetype='svg'); page=d[0]
 pix=page.get_pixmap(matrix=fitz.Matrix(w/page.rect.width,h/page.rect.height),alpha=True);pix.save(str(dst));d.close();return 'MuPDF'
if __name__=='__main__':
 for f in (P/'svg').glob('*.svg'):
  if 'currentcolor' in f.name:continue
  widths=[1024] if 'app-icon' in f.name else [1200] if 'horizontal' in f.name else [768] if 'stacked' in f.name else [1100] if 'wordmark' in f.name else [512,1024]
  d=fitz.open(stream=f.read_bytes(),filetype='svg');r=d[0].rect;ratio=r.height/r.width;d.close()
  for w in widths:render(f,P/'png'/f'{f.stem}-{w}.png',w,round(w*ratio))
 print('PNG export complete')
