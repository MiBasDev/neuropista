"use strict";
/* ---------- gráfica de fitness ---------- */
function dibujarHistorial(){
  const svg = document.getElementById('grafFitness');
  const historial = Motor.historial();
  if (historial.length < 2){ svg.innerHTML = ''; return; }
  const W=928, H=190, m={t:12, r:14, b:24, l:38};
  const max = Math.max(...historial.map(h=>h.mejor)) * 1.08 || 1;
  const x = i => m.l + i*(W-m.l-m.r)/(historial.length-1);
  const y = v => H-m.b - v*(H-m.t-m.b)/max;
  let ejes = '';
  for(let k=0;k<=3;k++){
    const v = max*k/3;
    ejes += `<line x1="${m.l}" y1="${y(v)}" x2="${W-m.r}" y2="${y(v)}" stroke="#2c394e"/>`
          + `<text x="${m.l-6}" y="${y(v)+3}" text-anchor="end" font-size="10" fill="#8fa0b8" font-family="Courier New">${Math.round(v)}</text>`;
  }
  const linea = serie => historial.map((h,i)=>`${i?'L':'M'}${x(i).toFixed(1)},${y(h[serie]).toFixed(1)}`).join('');
  const etiqueta = i => `<text x="${x(i)}" y="${H-6}" text-anchor="middle" font-size="10" fill="#8fa0b8" font-family="Courier New">g${i+1}</text>`;
  svg.innerHTML = ejes
    + `<path d="${linea('media')}" fill="none" stroke="#7fb685" stroke-width="1.6" opacity=".85"/>`
    + `<path d="${linea('mejor')}" fill="none" stroke="#f2a541" stroke-width="2.2"/>`
    + etiqueta(0) + etiqueta(Math.floor((historial.length-1)/2)) + etiqueta(historial.length-1);
}
