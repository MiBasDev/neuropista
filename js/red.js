"use strict";
/* ---------- red neuronal 5-6-2 ---------- */
const NI=5, NH=6, NO=2;
const NPESOS = NI*NH + NH + NH*NO + NO;
function tanh(x){ return Math.tanh(x); }
function evaluar(pesos, entradas){
  let k=0;
  const h = new Array(NH);
  for(let j=0;j<NH;j++){
    let s=0;
    for(let i=0;i<NI;i++) s += entradas[i]*pesos[k++];
    h[j] = tanh(s + pesos[NI*NH + j]);
  }
  k = NI*NH + NH;
  const o = new Array(NO);
  for(let j=0;j<NO;j++){
    let s=0;
    for(let i=0;i<NH;i++) s += h[i]*pesos[k++];
    o[j] = tanh(s + pesos[NI*NH+NH+NH*NO + j]);
  }
  return o; // [giro, acelerador]
}
