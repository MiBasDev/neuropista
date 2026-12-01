"use strict";
/* ---------- bucle ---------- */
const DT = 1.6;
const PRESUPUESTO_TURBO_MS = 12; // deja margen para dibujar dentro de un frame de 16 ms
let turbo = 1, turboMax = false, poblacion = 60;

const $ = id => document.getElementById(id);
const $gen=$('gen'), $vivos=$('vivos'), $rec=$('record'), $mej=$('mejor'), $ritmo=$('ritmo');
let ritmo = { t: performance.now(), gen: 1 };

function frame(){
  let cerradas = 0;
  if (turboMax){
    // sin límite: tantos ticks como quepan en el presupuesto del frame
    const t0 = performance.now();
    do { cerradas += Motor.avanzar(40, DT); } while (performance.now() - t0 < PRESUPUESTO_TURBO_MS);
  } else {
    cerradas = Motor.avanzar(turbo, DT);
  }
  if (cerradas){ guardarCampeon(); dibujarHistorial(); }

  dibujarPista();
  dibujarCoches();

  $gen.textContent = Motor.gen;
  $vivos.textContent = Motor.vivos;
  $rec.textContent = Motor.record;
  $mej.textContent = Motor.mejorGen;
  const ahora = performance.now();
  if (ahora - ritmo.t > 1000){
    $ritmo.textContent = ((Motor.gen - ritmo.gen) * 1000 / (ahora - ritmo.t)).toFixed(1);
    ritmo = { t: ahora, gen: Motor.gen };
  }
  requestAnimationFrame(frame);
}

function reiniciar(semilla){
  Motor.iniciar(semilla, poblacion, W, H);
  Motor.setMutacion(+$('mutacion').value/100);
  ritmo = { t: performance.now(), gen: 1 };
  dibujarHistorial();
}

/* ---------- controles ---------- */
$('mutacion').addEventListener('input', e=>{
  Motor.setMutacion(e.target.value/100);
  $('mutval').textContent = e.target.value+'%';
});
$('turbo').addEventListener('input', e=>{
  turbo = +e.target.value;
  $('turboval').textContent = '×'+e.target.value;
});
$('turbomax').addEventListener('change', e=>{
  turboMax = e.target.checked;
  $('turbo').disabled = turboMax;
});
$('poblacion').addEventListener('input', e=>{ $('pobval').textContent = e.target.value; });
$('poblacion').addEventListener('change', e=>{
  poblacion = +e.target.value;
  reiniciar(Motor.semilla);                // cambiar el tamaño reinicia la evolución en la misma pista
});
$('reiniciar').addEventListener('click', ()=> reiniciar(Math.random()*100));
$('campeon').addEventListener('click', cargarCampeon);

Motor.cargar().then(()=>{
  reiniciar(1);
  refrescarBotonCampeon();
  requestAnimationFrame(frame);
}).catch(err=>{
  console.error(err);
  $('lienzo').insertAdjacentHTML('afterend',
    '<p class="nota">No se ha podido cargar el motor WebAssembly en este navegador.</p>');
});
