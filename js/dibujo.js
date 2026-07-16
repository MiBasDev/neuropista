"use strict";
/* ---------- dibujo ---------- */
function dibujarPista(){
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
function dibujarCoche(c, esLider){
  cx.save();
  cx.translate(c.x, c.y); cx.rotate(c.ang);
  if (esLider && c.vivo){
    // sensores del líder
    for(let s=0;s<ANGULOS_SENSOR.length;s++){
      cx.strokeStyle = 'rgba(242,165,65,.35)';
      cx.beginPath(); cx.moveTo(0,0);
      cx.lineTo(Math.cos(ANGULOS_SENSOR[s])*c.sensores[s]*ALCANCE,
                Math.sin(ANGULOS_SENSOR[s])*c.sensores[s]*ALCANCE);
      cx.stroke();
    }
  }
  cx.fillStyle = !c.vivo ? 'rgba(209,96,94,.35)'
               : esLider ? '#f2a541' : 'rgba(127,182,133,.8)';
  cx.fillRect(-9,-5,18,10);
  cx.restore();
}
