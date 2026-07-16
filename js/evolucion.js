"use strict";
/* ---------- genética ---------- */
const POBLACION = 60;
let coches = [], gen = 1, recordGlobal = 0, mejorGen = 0;
let tasaMutacion = 0.08, turbo = 1, semilla = 1;
let historial = []; // {mejor, media} por generación

function nuevaPoblacion(){
  coches = Array.from({length:POBLACION}, () => new Coche());
}
function torneo(pool){
  let mejor = pool[Math.floor(Math.random()*pool.length)];
  for(let i=0;i<2;i++){
    const rival = pool[Math.floor(Math.random()*pool.length)];
    if (rival.fitness > mejor.fitness) mejor = rival;
  }
  return mejor;
}
function siguienteGeneracion(){
  coches.sort((a,b)=>b.fitness-a.fitness);
  mejorGen = coches[0].fitness;
  recordGlobal = Math.max(recordGlobal, mejorGen);
  const media = coches.reduce((s,c)=>s+c.fitness,0) / coches.length;
  historial.push({mejor: mejorGen, media});
  guardarCampeon(coches[0]);
  dibujarHistorial();
  const elite = coches.slice(0, 4);
  const nuevos = [];
  // elitismo: los 4 mejores pasan intactos
  for(const e of elite){ const c = new Coche(e.pesos.slice()); nuevos.push(c); }
  while(nuevos.length < POBLACION){
    const pa = torneo(coches), ma = torneo(coches);
    const hijo = pa.pesos.map((w,i)=> Math.random()<0.5 ? w : ma.pesos[i]);
    for(let i=0;i<hijo.length;i++)
      if (Math.random() < tasaMutacion) hijo[i] += (Math.random()*2-1)*0.6;
    nuevos.push(new Coche(hijo));
  }
  coches = nuevos;
  gen++;
}
