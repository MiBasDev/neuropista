"use strict";
/* ---------- campeón persistente (localStorage) ----------
   Mismo formato que la versión JS: el orden de los pesos, la pista y la física
   no han cambiado, así que los campeones guardados antes siguen valiendo. */
const CLAVE_CAMPEON = 'neuropista_campeon';
function guardarCampeon(){
  const c = Motor.campeon();
  if (!c) return;
  try{
    const previo = JSON.parse(localStorage.getItem(CLAVE_CAMPEON) || 'null');
    if (!previo || c.fitness > previo.fitness){
      localStorage.setItem(CLAVE_CAMPEON, JSON.stringify({
        pesos: c.pesos, fitness: c.fitness, semilla: Motor.semilla, gen: c.gen,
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
  if (!c || !Array.isArray(c.pesos)) return;
  Motor.sembrar(c.pesos, c.semilla);       // el campeón aprendió ESTE circuito
  dibujarHistorial();
}
