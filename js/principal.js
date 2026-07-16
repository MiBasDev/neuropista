"use strict";
/* ---------- bucle ---------- */
const $gen=document.getElementById('gen'), $vivos=document.getElementById('vivos'),
      $rec=document.getElementById('record'), $mej=document.getElementById('mejor');
function frame(){
  for(let t=0;t<turbo;t++){
    let vivos = 0, lider = null;
    for(const c of coches){
      c.paso(1.6);
      if(c.vivo) vivos++;
      if(!lider || c.fitness > lider.fitness) lider = c;
    }
    if (vivos === 0) siguienteGeneracion();
  }
  dibujarPista();
  let lider = coches[0];
  for(const c of coches) if (c.fitness > lider.fitness) lider = c;
  for(const c of coches) if (c!==lider) dibujarCoche(c,false);
  dibujarCoche(lider,true);
  $gen.textContent = gen;
  $vivos.textContent = coches.filter(c=>c.vivo).length;
  $rec.textContent = recordGlobal;
  $mej.textContent = mejorGen;
  requestAnimationFrame(frame);
}

/* ---------- controles ---------- */
document.getElementById('mutacion').addEventListener('input', e=>{
  tasaMutacion = e.target.value/100;
  document.getElementById('mutval').textContent = e.target.value+'%';
});
document.getElementById('turbo').addEventListener('input', e=>{
  turbo = +e.target.value;
  document.getElementById('turboval').textContent = '×'+e.target.value;
});
document.getElementById('reiniciar').addEventListener('click', ()=>{
  semilla = Math.random()*100;
  gen = 1; recordGlobal = 0; mejorGen = 0; historial = [];
  dibujarHistorial();
  construirPista(semilla); construirMuros(); nuevaPoblacion();
});
document.getElementById('campeon').addEventListener('click', cargarCampeon);

construirPista(semilla); construirMuros(); nuevaPoblacion();
refrescarBotonCampeon();
requestAnimationFrame(frame);
