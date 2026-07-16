"use strict";
/* ---------- campeón persistente (localStorage) ---------- */
const CLAVE_CAMPEON = 'neuropista_campeon';
function guardarCampeon(c){
  try{
    const previo = JSON.parse(localStorage.getItem(CLAVE_CAMPEON) || 'null');
    if (!previo || c.fitness > previo.fitness){
      localStorage.setItem(CLAVE_CAMPEON, JSON.stringify({
        pesos: c.pesos, fitness: c.fitness, semilla, gen,
        fecha: new Date().toISOString().slice(0,10),
      }));
      refrescarBotonCampeon();
    }
  }catch(e){ /* modo privado o storage lleno: la demo sigue sin persistencia */ }
}
function refrescarBotonCampeon(){
  const b = document.getElementById('campeon');
  try{
    const c = JSON.parse(localStorage.getItem(CLAVE_CAMPEON) || 'null');
    if (c){
      b.style.display = 'inline-block';
      b.textContent = `cargar campeón (${c.fitness} cp · ${c.fecha})`;
    }
  }catch(e){}
}
function cargarCampeon(){
  let c;
  try{ c = JSON.parse(localStorage.getItem(CLAVE_CAMPEON) || 'null'); }catch(e){}
  if (!c) return;
  semilla = c.semilla;                    // el campeón aprendió ESTE circuito
  construirPista(semilla); construirMuros();
  gen = 1; recordGlobal = 0; mejorGen = 0; historial = [];
  dibujarHistorial();
  // población sembrada con el campeón: una copia intacta + variaciones suaves
  coches = Array.from({length: POBLACION}, (_, i) => {
    const p = c.pesos.slice();
    if (i > 0)
      for(let k=0;k<p.length;k++)
        if (Math.random() < 0.05) p[k] += (Math.random()*2-1)*0.3;
    return new Coche(p);
  });
}
