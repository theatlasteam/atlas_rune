from pathlib import Path
import base64
P=Path(__file__).resolve().parents[1]
def data(f):return 'data:image/svg+xml;base64,'+base64.b64encode((P/f).read_bytes()).decode()
def im(f,cl='',extra=''):return f'<img class="{cl}" src="{data(f)}" alt="Atlas" {extra}>'
font=base64.b64encode((P/'source/Manrope.ttf').read_bytes()).decode()
style=f'''@font-face{{font-family:Manrope;src:url(data:font/ttf;base64,{font})}}*{{box-sizing:border-box}}body{{margin:0;font-family:Manrope,Arial,sans-serif;background:#f7f5f1;color:#201c16}}.page{{width:1600px;height:1100px;padding:60px 72px}}h1{{font-size:36px;letter-spacing:-1px;margin:0}}.sub{{font-size:18px;color:#5c564c;margin-top:12px}}.hero{{display:flex;align-items:center;justify-content:center;height:476px}}.hero img{{width:840px;height:448px}}.row{{display:grid;grid-template-columns:1fr 1fr 1fr;gap:24px}}.panel{{height:334px;border-top:1px solid #e7e3db;padding-top:20px}}h2{{font-size:17px;font-weight:600;margin:0 0 20px}}.icon-bg{{height:252px;display:flex;align-items:center;justify-content:center;background:#131110;border-radius:20px}}.app{{width:190px;height:190px;border-radius:42px}}.mono{{height:252px;display:flex}}.mono>div{{width:50%;display:flex;justify-content:center;align-items:center}}.mono img{{width:155px;height:155px}}.mono .dark{{background:#131110;border-radius:0 20px 20px 0}}.mono .light{{background:#fff;border-radius:20px 0 0 20px}}.accents{{display:flex;align-items:center;justify-content:space-around;height:166px}}.accents img{{width:112px;height:112px}}.sizes{{height:86px;display:flex;gap:30px;align-items:center;justify-content:center;font-size:14px;color:#5c564c}}.sizes img{{display:block;margin:auto auto 8px}}.footer{{margin-top:34px;font-size:14px;color:#5c564c;display:flex;justify-content:space-between}}'''
html=f'<!doctype html><html lang="ru"><meta charset="utf-8"><title>Atlas · Перекличка</title><style>{style}</style><main class="page"><h1>Atlas / Перекличка</h1><p class="sub">Доведённый знак · S-образная форма сохранена · Manrope</p><div class="hero">'+im('svg/atlas-horizontal-amber.svg')+'</div><section class="row"><div class="panel"><h2>Иконка приложения</h2><div class="icon-bg">'+im('svg/atlas-app-icon-amber.svg','app')+'</div></div><div class="panel"><h2>Один цвет</h2><div class="mono"><div class="light">'+im('svg/atlas-symbol-black.svg')+'</div><div class="dark">'+im('svg/atlas-symbol-white.svg')+'</div></div></div><div class="panel"><h2>Акценты Atlas</h2><div class="accents">'+''.join(im(f'svg/atlas-symbol-{c}.svg') for c in ['amber','jade','violet'])+'</div><div class="sizes">'+''.join(f'<div>{im("svg/atlas-symbol-small.svg",extra=f"width={s} height={s}")}{s} px</div>' for s in [16,24,32])+'</div></div></section><div class="footer"><span>Amber #C9772E · Ink #201C16 · Paper #F7F5F1</span><span>SVG / PNG / PDF / Web icons</span></div></main></html>'
(P/'overview.html').write_text(html)
# Inspect all colour/lockup combinations on suitable backgrounds.
css='''body{margin:0;background:#f7f5f1;font:16px Arial;color:#201c16;padding:24px}h1{font-size:24px;margin:0 0 20px}.grid{display:grid;grid-template-columns:repeat(4,1fr);gap:10px}.cell{height:180px;background:white;border:1px solid #e7e3db;padding:10px;display:flex;align-items:center;justify-content:center;position:relative}.cell img{width:90%;height:130px}.cell small{position:absolute;left:10px;bottom:8px;color:#5c564c}.dark{background:#131110}.dark small{color:#b8b0a0}'''
h=f'<!doctype html><html><meta charset="utf-8"><style>{css}</style><h1>Atlas / Все векторные версии</h1><div class="grid">'
for c in ['amber','black','white','ink','jade','violet']:
 for kind in ['symbol','horizontal','stacked','wordmark']:
  h+=f'<div class="cell {"dark" if c=="white" else ""}">{im(f"svg/atlas-{kind}-{c}.svg")}<small>{kind} / {c}</small></div>'
h+='</div></html>'
(P/'source/qa-variants.html').write_text(h)
h=f'<!doctype html><html><meta charset="utf-8"><style>{css}.cell{{height:210px}}</style><h1>Atlas / Иконки и малые размеры</h1><div class="grid">'
for name in ['amber','dark','light']:
 h+=f'<div class="cell">{im(f"svg/atlas-app-icon-{name}.svg")}<small>app / {name}</small></div>'
h+=f'<div class="cell">{im("svg/atlas-symbol-small.svg")}<small>small master</small></div>'
for name in ['favicon-16.png','favicon-32.png','favicon-48.png','apple-touch-icon.png','icon-192.png','icon-512.png','maskable-512.png']:
 uri='data:image/png;base64,'+base64.b64encode((P/'web'/name).read_bytes()).decode()
 true=16 if '16.' in name else 32 if '32.' in name else 48 if '48.' in name else 130
 h+=f'<div class="cell"><img src="{uri}" style="width:{true}px;height:{true}px"><small>{name}</small></div>'
h+='</div></html>'; (P/'source/qa-icons.html').write_text(h)
