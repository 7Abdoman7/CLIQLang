import sys, os, cairosvg
from PIL import Image
FACE="#2563EB"; EXT="#7DD3FC"
G={"C":[".####","#....","#....","#....",".####"],"L":["#....","#....","#....","#....","#####"],
   "I":["#####","..#..","..#..","..#..","#####"],"Q":[".###.","#...#","#.#.#","#..##",".####"]}
def px(word,x0,y0,s,face,ext,depth=0.5,steps=5,gap=1):
    out=[];cells=[];x=0
    for ch in word:
        for r,row in enumerate(G[ch]):
            for c,v in enumerate(row):
                if v=="#":cells.append((x+c,r))
        x+=5+gap
    w=x-gap
    for i in range(steps,0,-1):
        d=depth*i/steps*s
        for c,r in cells:out.append(f'<rect x="{x0+c*s+d:.2f}" y="{y0+r*s+d:.2f}" width="{s+0.5}" height="{s+0.5}" fill="{ext}"/>')
    for c,r in cells:out.append(f'<rect x="{x0+c*s}" y="{y0+r*s}" width="{s+0.5}" height="{s+0.5}" fill="{face}"/>')
    return "".join(out),w*s+depth*s,5*s+depth*s
def stroke(d,sw,x,y,face,ext,depth=7,steps=7,extra=""):
    o=[]
    for i in range(steps,0,-1):
        k=depth*i/steps
        o.append(f'<path d="{d}" transform="translate({x+k:.2f},{y+k:.2f})" fill="none" stroke="{ext}" stroke-width="{sw}" stroke-linecap="square" stroke-linejoin="miter" {extra}/>')
    o.append(f'<path d="{d}" transform="translate({x},{y})" fill="none" stroke="{face}" stroke-width="{sw}" stroke-linecap="square" stroke-linejoin="miter" {extra}/>')
    return "".join(o)
def svg(w,h,body,bg=None,rx=0):
    b=f'<rect x="1" y="1" width="{w-2}" height="{h-2}" rx="{rx}" fill="{bg}" stroke="#94A3B8" stroke-opacity="0.45" stroke-width="2"/>' if bg else ""
    return f'<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 {w} {h}" width="{w}" height="{h}">{b}{body}</svg>'
THEME={"light":dict(face=FACE,ext=EXT,tile="#FFFFFF",tilestroke="#E2E8F0"),
       "dark":dict(face="#3B82F6",ext="#7DD3FC",tile="#0B1220",tilestroke="#1E293B")}
# icon = 128x128 tile
def iconA(t):  # block Q on tile
    s=15;g,w,h=px("Q",0,0,s,t["face"],t["ext"]);ox=(128-w)/2;oy=(128-h)/2
    return svg(128,128,f'<g transform="translate({ox:.1f},{oy:.1f})">{g}</g>',t["tile"],28)
def lockup(t):
    ic=iconA(t).replace('<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 128 128" width="128" height="128">','<g>').rsplit("</svg>",1)[0]+"</g>"
    s=14;g,w,h=px("CLIQ",0,0,s,t["face"],t["ext"])
    W=128+28+w+8
    return svg(round(W),128,ic+f'<g transform="translate({128+28},{(128-h)/2:.1f})">{g}</g>')

O=sys.argv[1];os.makedirs(O+"/png",exist_ok=True)
def w(n,s):open(f"{O}/{n}","w").write(s)
def png(s,n,wd=None,bg=None):cairosvg.svg2png(bytestring=s.encode(),write_to=f"{O}/png/{n}.png",output_width=wd,background_color=bg)
for tn,t in THEME.items():
    ic=iconA(t);lk=lockup(t)
    # mark: no tile
    s=15;g,wd,h=px("Q",0,0,s,t["face"],t["ext"])
    mark=svg(round(wd),round(h),g)
    # wordmark only
    g2,w2,h2=px("CLIQ",0,0,14,t["face"],t["ext"]);wm=svg(round(w2),round(h2),g2)
    for n,s_ in(("icon",ic),("mark",mark),("lockup",lk),("wordmark",wm)):
        w(f"cliq-{n}-{tn}.svg",s_)
    for z in(16,32,48,64,128,256,512):png(ic,f"cliq-icon-{tn}-{z}",z)
    png(lk,f"cliq-lockup-{tn}",1200);png(lk,f"cliq-lockup-{tn}@2x",2400)
    png(mark,f"cliq-mark-{tn}-512",512);png(wm,f"cliq-wordmark-{tn}",1200)
# favicon: tile-less mark reads best small, use dark tile icon
ic=iconA(THEME["dark"]);w("favicon.svg",ic)
for z in(16,32,48):png(ic,f"favicon-{z}",z)
ims=[Image.open(f"{O}/png/favicon-{z}.png") for z in(16,32,48)]
ims[2].save(f"{O}/favicon.ico",sizes=[(16,16),(32,32),(48,48)],append_images=ims[:2])
# social preview 1280x640
t=THEME["dark"];g,wd,h=px("CLIQ",0,0,26,t["face"],t["ext"])
ic_=iconA(t).split(">",1)[1].rsplit("</svg>",1)[0]
sc=2.0;tw=wd
body=f'<g transform="translate({(1280-tw)/2:.1f},200)">{g}</g><text x="640" y="450" text-anchor="middle" font-family="DejaVu Sans Mono, monospace" font-size="34" fill="#94A3B8">quantum circuits, right in your terminal</text>'
soc=svg(1280,640,body,"#0B1220",0).replace('x="1" y="1" width="1278" height="638" rx="0"','width="1280" height="640"').replace('stroke="#94A3B8" stroke-opacity="0.45" stroke-width="2"','')
w("social-preview.svg",soc);png(soc,"social-preview",1280)
