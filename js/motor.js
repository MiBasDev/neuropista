"use strict";
/* ---------- puente con el motor Rust (WebAssembly) ----------
   El motor exporta funciones planas y punteros a su memoria lineal. Las vistas
   Float32Array/Float64Array se crean en cada llamada y no se guardan: si la memoria
   del wasm crece, las vistas antiguas se quedan apuntando a un buffer separado. */
const Motor = (() => {
  let x = null, K = null, pistaCache = null;
  const f32 = (ptr, n) => new Float32Array(x.memory.buffer, ptr, n);
  const f64 = (ptr, n) => new Float64Array(x.memory.buffer, ptr, n);

  function leerPista(){
    const P = K.PUNTOS, v = f32(x.pista_ptr(), P*6);
    const anillo = off => Array.from({length:P}, (_, i) => ({x:v[off+i*2], y:v[off+i*2+1]}));
    pistaCache = { ext: anillo(0), int: anillo(P*2), checkpoints: anillo(P*4) };
  }

  return {
    async cargar(){
      const bin = Uint8Array.from(atob(NEUROPISTA_WASM), c => c.charCodeAt(0));
      const { instance } = await WebAssembly.instantiate(bin, {});
      x = instance.exports;
      const c = f32(x.constantes_ptr(), 10);
      K = { ALCANCE:c[0], ANGULOS:Array.from(c.subarray(1,6)), PUNTOS:c[6],
            NPESOS:c[7], ELITE:c[8], MAX_VUELTAS:c[9] };
    },
    get K(){ return K; },

    iniciar(semilla, poblacion, ancho, alto){
      x.iniciar(semilla, Math.random()*2**32, poblacion, ancho, alto);
      leerPista();
    },
    /** Avanza `pasos` ticks; devuelve cuántas generaciones se han cerrado. */
    avanzar(pasos, dt){ return x.avanzar(pasos, dt); },
    setMutacion(t){ x.set_mutacion(t); },

    get gen(){ return x.generacion(); },
    get vivos(){ return x.vivos(); },
    get record(){ return x.record(); },
    get mejorGen(){ return x.mejor_generacion(); },
    get lider(){ return x.lider(); },
    get numCoches(){ return x.num_coches(); },
    get semilla(){ return x.semilla_pista(); },
    get pista(){ return pistaCache; },

    /** [x, y, ang, estado, fitness, s0..s4] por coche. estado: 0 muerto, 1 vivo, 2 meta */
    coches(){ return { datos: f32(x.coches_ptr(), x.num_coches()*x.stride_coche()), stride: x.stride_coche() }; },

    historial(){
      const n = x.historial_len(), v = f32(x.historial_ptr(), n*2);
      return Array.from({length:n}, (_, i) => ({mejor: v[i*2], media: v[i*2+1]}));
    },

    /** Mejor genoma de la sesión, o null si aún no ha cerrado ninguna generación. */
    campeon(){
      const f = x.campeon_fitness();
      if (f < 0) return null;
      return { pesos: Array.from(f64(x.campeon_ptr(), K.NPESOS)), fitness: f, gen: x.campeon_generacion() };
    },

    /** Reconstruye la pista de `semilla` y siembra la población con `pesos`. */
    sembrar(pesos, semilla){
      f64(x.entrada_ptr(), K.NPESOS).set(pesos.slice(0, K.NPESOS));
      x.sembrar_campeon(semilla, Math.random()*2**32);
      leerPista();
    },
  };
})();
