"use strict";
/* ---------- dibujo ---------- */
const cv = document.getElementById('lienzo');
const cx = cv.getContext('2d');
const W = cv.width, H = cv.height;

function dibujarPista(){
  const { ext, int: int_, checkpoints } = Motor.pista;
  cx.fillStyle = '#232f40'; cx.fillRect(0,0,W,H);
  // asfalto
  cx.beginPath();
  cx.moveTo(ext[0].x, ext[0].y);
  for(const p of ext) cx.lineTo(p.x,p.y);
  cx.closePath();
  cx.moveTo(int_[0].x, int_[0].y);
  for(let i=int_.length-1;i>=0;i--) cx.lineTo(int_[i].x,int_[i].y);
  cx.closePath();
  cx.fillStyle = '#2e3c52'; cx.fill('evenodd');
  // bordes
  for(const anillo of [ext,int_]){
    cx.beginPath();
    cx.moveTo(anillo[0].x, anillo[0].y);
    for(const p of anillo) cx.lineTo(p.x,p.y);
    cx.closePath();
    cx.strokeStyle = '#e8e4d8'; cx.lineWidth = 2; cx.stroke();
  }
  // meta
  const m = checkpoints[0];
  cx.fillStyle = '#f2a541';
  cx.fillRect(m.x-4, m.y-26, 8, 52);
}

const COLOR_ESTADO = ['rgba(209,96,94,.35)', 'rgba(127,182,133,.8)', '#e8e4d8']; // muerto, vivo, meta

function dibujarCoche(d, o, esLider){
  const x = d[o], y = d[o+1], ang = d[o+2], estado = d[o+3];
  cx.save();
  cx.translate(x, y); cx.rotate(ang);
  if (esLider && estado === 1){
    // sensores del líder
    const { ANGULOS, ALCANCE } = Motor.K;
    cx.strokeStyle = 'rgba(242,165,65,.35)';
    for(let s=0;s<ANGULOS.length;s++){
      const r = d[o+5+s]*ALCANCE;
      cx.beginPath(); cx.moveTo(0,0);
      cx.lineTo(Math.cos(ANGULOS[s])*r, Math.sin(ANGULOS[s])*r);
      cx.stroke();
    }
  }
  cx.fillStyle = esLider && estado !== 0 ? '#f2a541' : COLOR_ESTADO[estado];
  cx.fillRect(-9,-5,18,10);
  cx.restore();
}

function dibujarCoches(){
  const { datos, stride } = Motor.coches(), lider = Motor.lider;
  const n = datos.length / stride;
  for(let i=0;i<n;i++) if (i !== lider) dibujarCoche(datos, i*stride, false);
  dibujarCoche(datos, lider*stride, true);
}
