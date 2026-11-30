from pathlib import Path
import json, re, math
from fontTools.pens.svgPathPen import SVGPathPen
from fontTools.pens.transformPen import TransformPen
from fontTools.svgLib.path import parse_path
from fontTools.ttLib import TTFont
from fontTools.varLib.instancer import instantiateVariableFont
P=Path(__file__).resolve().parents[1]; S=P/'svg'
D='M118 28 C65 28 28 60 28 106 C28 137 47 160 75 160 C98 160 114 146 114 126 C114 113 107 104 96 99 Q91 97 96 93 C111 81 133 75 154 72 C164 70 170 62 168 51 C165 36 145 28 118 28 Z'
def tr(d,m):
 pen=SVGPathPen(None); parse_path(d,TransformPen(pen,m)); return pen.getCommands()
def fpath(d,color): return f'<path fill="{color}" d="{d}"/>'
def mark(color='#c9772e',small=False,reverse=False):
 a=D; b=tr(D,(-1,0,0,-1,256,256))
 if small:
  a=tr(a,(1,0,0,1,-2,-2)); b=tr(b,(1,0,0,1,2,2))
 if reverse:
  a=tr(a,(.985,0,0,.985,1.44,1.41)); b=tr(b,(.985,0,0,.985,2.4,2.43))
 return fpath(a,color)+fpath(b,color)
def svg(content,vb='0 0 256 256',title='Atlas / Перекличка'):
 return f'<svg xmlns="http://www.w3.org/2000/svg" viewBox="{vb}" role="img" aria-labelledby="title"><title id="title">{title}</title>{content}</svg>'
font=instantiateVariableFont(TTFont(P/'source/Manrope.ttf'),{'wght':650},inplace=False); glyphs=font.getGlyphSet(); cmap=font.getBestCmap(); U=font['head'].unitsPerEm
# Optical pair spacing in font units, adjusted only for this fixed lockup.
def word(x,y,size,color):
 out=[]; advance=0; sc=size/U
 for i,c in enumerate('Atlas'):
  n=cmap[ord(c)]; pen=SVGPathPen(glyphs); glyphs[n].draw(TransformPen(pen,(sc,0,0,-sc,x+advance,y)))
  out.append(fpath(pen.getCommands(),color)); advance+=font['hmtx'][n][0]*sc+[-2.4,-1.7,-1.4,-1.3,0][i]*(size/92)
 return ''.join(out),advance
colors={'amber':'#c9772e','black':'#000000','white':'#ffffff','ink':'#201c16','jade':'#2f8f6e','violet':'#7b5ec9'}
for name,c in colors.items():
 reverse=name=='white'
 (S/f'atlas-symbol-{name}.svg').write_text(svg(mark(c,reverse=reverse)))
 w,ww=word(196,157,104,c if name in ['black','white'] else '#201c16')
 (S/f'atlas-horizontal-{name}.svg').write_text(svg(f'<g transform="translate(16 44) scale(.6)">{mark(c,reverse=reverse)}</g>'+w,'0 0 480 256'))
 w,ww=word(0,0,78,c if name in ['black','white'] else '#201c16')
 # Wordmark baseline and centring are fixed independently of the symbol.
 w,_=word((320-ww)/2,332,78,c if name in ['black','white'] else '#201c16')
 (S/f'atlas-stacked-{name}.svg').write_text(svg(f'<g transform="translate(32 0)">{mark(c,reverse=reverse)}</g>'+w,'0 0 320 364'))
 w,ww=word(8,88,104,c)
 (S/f'atlas-wordmark-{name}.svg').write_text(svg(w,'0 0 275 112'))
# Portable, CSS-inheriting master for product integration.
(S/'atlas-symbol-currentcolor.svg').write_text(svg(mark('currentColor')))
(S/'atlas-symbol-small.svg').write_text(svg(mark('#c9772e',small=True),'16 16 224 224'))
# Full-bleed app assets use a square background; platform supplies its own mask.
for name,bg,fg in [('amber','#c9772e','#fffaf3'),('dark','#131110','#c9772e'),('light','#f7f5f1','#c9772e')]:
 tile=f'<path fill="{bg}" d="M0 0H1024V1024H0Z"/><g transform="translate(192 192) scale(2.5)">{mark(fg,reverse=(name=="amber"))}</g>'
 (S/f'atlas-app-icon-{name}.svg').write_text(svg(tile,'0 0 1024 1024'))
# Body-less, outlined wordmark only files and symbol assets above have no font dependency.
config={'brand':'Atlas','industry':'consumer-app','final':True,'greyscale':False,'brand_color':'#c9772e','tile_color':'#c9772e','brief':'Сохранить S-образную пластику двух реплик и довести выбранный знак для цифрового продукта.','adjectives':['Живой','Мягкий','Собранный'],'nav':['Мессенджер','Возможности','Скачать'],'criteria':'Раздельные формы, читаемый зазор, монохром и малые размеры.','concepts':[{'name':'Перекличка','symbol':'../svg/atlas-symbol-amber.svg','lockup':'../svg/atlas-horizontal-amber.svg','stacked':'../svg/atlas-stacked-amber.svg','symbol_on_tile':'../svg/atlas-symbol-white.svg','symbol_on_dark':'../svg/atlas-symbol-amber.svg','lockup_on_dark':'../svg/atlas-horizontal-white.svg','idea':'Две реплики складываются в один S-образный знак.','rationale':['Сохранён выбранный силуэт.','Внутренние повороты смягчены.','Основной акцент amber из палитры Atlas.']}],'recommendation':'Выбранная пользователем концепция.','next_steps':['Проверить на реальных экранах продукта.','Провести проверку товарных знаков перед внедрением.']}
(P/'source/presentation-spec.json').write_text(json.dumps(config,ensure_ascii=False,indent=2))
# Contrast calculations for documented actual colour pairs.
def lum(h):
 v=[int(h[i:i+2],16)/255 for i in (1,3,5)]; return sum(w*(c/12.92 if c<=.04045 else ((c+.055)/1.055)**2.4) for c,w in zip(v,[.2126,.7152,.0722]))
def contrast(a,b):
 x,y=sorted([lum(a),lum(b)]); return (y+.05)/(x+.05)
pairs=[('#c9772e','#f7f5f1'),('#c9772e','#131110'),('#fffaf3','#c9772e'),('#201c16','#f7f5f1')]
(P/'docs/contrast.json').write_text(json.dumps([{'foreground':a,'background':b,'ratio':round(contrast(a,b),2)} for a,b in pairs],indent=2))
print('SVG assets:',len(list(S.glob('*.svg')))); print((P/'docs/contrast.json').read_text())
