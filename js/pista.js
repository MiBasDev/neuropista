"use strict";
const cv = document.getElementById('lienzo');
const cx = cv.getContext('2d');
const W = cv.width, H = cv.height;

/* ---------- pista: anillo deformado por ruido ---------- */
const CX = W/2, CY = H/2;
const PUNTOS = 64;
let ext = [], int_ = [], checkpoints = [];
function construirPista(semilla){
  ext = []; int_ = []; checkpoints = [];
  const rBase = Math.min(W,H)*0.42, ancho = 62;
  let fase1 = semilla*7.3, fase2 = semilla*3.1;
  for(let i=0;i<PUNTOS;i++){
    const a = i/PUNTOS*Math.PI*2;
    const r = rBase + Math.sin(a*3+fase1)*34 + Math.cos(a*5+fase2)*18;
    const rx = 1.28, ry = 0.9; // achatar a lo ancho del canvas
    ext.push({x:CX+Math.cos(a)*(r+ancho/2)*rx, y:CY+Math.sin(a)*(r+ancho/2)*ry});
    int_.push({x:CX+Math.cos(a)*(r-ancho/2)*rx, y:CY+Math.sin(a)*(r-ancho/2)*ry});
    checkpoints.push({x:CX+Math.cos(a)*r*rx, y:CY+Math.sin(a)*r*ry});
  }
}

/* segmentos de muro (ext + int) */
let muros = [];
function construirMuros(){
  muros = [];
  for(const anillo of [ext, int_])
    for(let i=0;i<anillo.length;i++)
      muros.push([anillo[i], anillo[(i+1)%anillo.length]]);
}

/* intersección rayo-segmento (devuelve distancia o null) */
function rayoSeg(px,py,dx,dy,a,b){
  const x1=a.x,y1=a.y,x2=b.x,y2=b.y;
  const den = (x1-x2)*(-dy) - (y1-y2)*(-dx);
  if (Math.abs(den) < 1e-9) return null;
  const t = ((x1-px)*(-dy) - (y1-py)*(-dx)) / den;
  const u = ((x1-px)*(y1-y2) - (y1-py)*(x1-x2)) / den;
  if (t>=0 && t<=1 && u>0) return u;
  return null;
}
