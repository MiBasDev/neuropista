# NeuroPista · Neuroevolución en el navegador

Coches controlados por redes neuronales diminutas (5→6→2) cuyos pesos **no se entrenan con backpropagation: evolucionan** con un algoritmo genético (selección por torneo, cruce uniforme, mutación y elitismo). Todo corre en el navegador, sin dependencias ni backend.

La simulación (pista, sensores, red, física y genética) está escrita en **Rust y compilada a WebAssembly**. El JavaScript solo dibuja en el canvas, pinta la gráfica y guarda el campeón.

## Cómo funciona

1. **Generación 1**: 60 coches con pesos aleatorios. Chocan casi al instante.
2. **Fitness**: checkpoints superados a lo largo del circuito. Cada coche "ve" con 5 sensores de distancia (raycasting contra los muros) y su red decide giro y acelerador.
3. **Cuando mueren todos** (o completan 3 vueltas): los 4 mejores pasan intactos (elitismo); el resto de la población nace de cruzar padres elegidos por torneo, con mutación configurable en vivo.
4. En ~15–30 generaciones emerge un linaje que completa vueltas.

El mejor genoma de la sesión se guarda en `localStorage` y puede recargarse con el botón «cargar campeón».

Con **turbo máx.** el motor simula todos los ticks que caben en cada frame (~12 ms) y solo se dibuja el último estado. El control **coches** cambia el tamaño de la población (20–400).

## Estructura

```
index.html            estructura de la página
css/estilos.css       estilos
build.sh              compila sim/ a wasm y lo embebe en js/motor-wasm.js
sim/                  motor en Rust (sin dependencias)
├── src/pista.rs      geometría del circuito, muros y raycasting
├── src/red.rs        red neuronal 5-6-2 (evaluación de pesos)
├── src/coche.rs      física, sensores y fitness de cada coche
├── src/evolucion.rs  población, torneo, cruce, mutación y elitismo
├── src/rng.rs        SplitMix64 (evolución reproducible con semilla)
├── src/lib.rs        API exportada a JS (funciones extern "C" + punteros)
└── examples/bench.rs bench nativo
js/
├── motor-wasm.js     el .wasm en base64 (generado, no editar)
├── motor.js          puente JS ↔ wasm (vistas sobre la memoria lineal)
├── grafica.js        gráfica SVG del historial de fitness
├── dibujo.js         render de pista y coches en canvas
├── campeon.js        persistencia del mejor genoma (localStorage)
└── principal.js      bucle de animación, controles y arranque
```

El motor no usa `wasm-bindgen`: exporta funciones planas y el JS lee los buffers (coches, pista, historial) con `Float32Array` sobre `memory.buffer`. El `.wasm` pesa ~50 KB y no tiene imports.

El wasm va embebido en base64 en vez de como fichero suelto para que el proyecto siga funcionando **abriendo `index.html` con doble clic**: desde `file://` el navegador no deja hacer `fetch()` de un `.wasm`.

## Ejecutar

Abre `index.html` en el navegador, o sírvelo con `npx serve .`. No hace falta tener Rust: el motor compilado ya está en `js/motor-wasm.js`. También puede integrarse como iframe o isla estática.

## Compilar el motor

```sh
rustup target add wasm32-unknown-unknown
./build.sh                                   # regenera js/motor-wasm.js
cd sim && cargo test --release               # tests (incluye que el descarte de muros no cambia los sensores)
cargo run --release --example bench -- 200   # 200 generaciones sin dibujar
```

## Rendimiento

Comparado con la versión JS anterior en Node 22 (V8), con 60 coches y midiendo pasos de coche vivo por segundo, el motor wasm va unas **3× más rápido**. V8 ya optimiza muy bien este tipo de bucles numéricos, así que la mejora es real pero no espectacular. Parte de ella viene de que cada coche descarta antes de lanzar los rayos los muros que quedan fuera del alcance de sus sensores (de 128 a ~20), y parte de no reservar memoria en el bucle caliente (la red y los sensores viven en la pila).

Lo que sí cambia es lo que permite: evolucionar sin dibujar a todo lo que da la CPU, poblaciones de cientos de coches y evoluciones reproducibles con semilla.

## Posibles mejoras

- Visualizar la red del líder en tiempo real (activaciones).
- Mover el motor a un Web Worker para que el turbo máx. no comparta hilo con el dibujo.
- Pistas dibujadas por el usuario con el ratón.
- Comparar contra un agente entrenado con RL clásico (DQN) sobre la misma pista.
