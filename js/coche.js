"use strict";
/* ---------- coche ---------- */
const ANGULOS_SENSOR = [-Math.PI/2.2, -Math.PI/4.4, 0, Math.PI/4.4, Math.PI/2.2];
const ALCANCE = 130;
class Coche{
  constructor(pesos){
    this.pesos = pesos || Array.from({length:NPESOS}, () => (Math.random()*2-1));
    this.reset();
  }
  reset(){
    const p0 = checkpoints[0], p1 = checkpoints[1];
    this.x = p0.x; this.y = p0.y;
    this.ang = Math.atan2(p1.y-p0.y, p1.x-p0.x);
    this.v = 0; this.vivo = true;
    this.fitness = 0; this.cp = 1; this.vueltas = 0;
    this.ocioso = 0;
    this.sensores = [0,0,0,0,0];
  }
  leerSensores(){
    for(let s=0;s<ANGULOS_SENSOR.length;s++){
      const a = this.ang + ANGULOS_SENSOR[s];
      const dx = Math.cos(a)*ALCANCE, dy = Math.sin(a)*ALCANCE;
      let min = 1;
      for(const [m1,m2] of muros){
        const u = rayoSeg(this.x,this.y,dx,dy,m1,m2);
        if(u!==null && u<min) min = u;
      }
      this.sensores[s] = min; // 0 = pegado al muro, 1 = libre
    }
  }
  paso(dt){
    if(!this.vivo) return;
    this.leerSensores();
    const [giro, acel] = evaluar(this.pesos, this.sensores);
    this.ang += giro * 0.065 * dt;
    this.v += (acel*0.5+0.55) * 0.14 * dt;   // sesgo a avanzar
    this.v *= 0.965;
    this.x += Math.cos(this.ang)*this.v*dt;
    this.y += Math.sin(this.ang)*this.v*dt;

    // choque: sensor central o laterales casi a cero
    if (Math.min(...this.sensores)*ALCANCE < 7) { this.vivo=false; return; }

    // progreso por checkpoints
    const obj = checkpoints[this.cp % PUNTOS];
    const d = Math.hypot(obj.x-this.x, obj.y-this.y);
    if (d < 46){
      this.cp++; this.fitness++;
      if (this.cp % PUNTOS === 0) this.vueltas++;
      this.ocioso = 0;
    } else {
      this.ocioso += dt;
      if (this.ocioso > 260) this.vivo = false; // se ha quedado dando vueltas
    }
  }
}
