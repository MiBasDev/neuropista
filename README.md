# NeuroPista · Neuroevolución en el navegador

Coches controlados por redes neuronales diminutas (5→6→2) cuyos pesos **no se entrenan con backpropagation: evolucionan** con un algoritmo genético (selección por torneo, cruce uniforme, mutación gaussiana y elitismo). Todo corre en el navegador, sin dependencias ni backend.

## Cómo funciona

1. **Generación 1**: 60 coches con pesos aleatorios. Chocan casi al instante.
2. **Fitness**: checkpoints superados a lo largo del circuito. Cada coche "ve" con 5 sensores de distancia (raycasting contra los muros) y su red decide giro y acelerador.
3. **Cuando mueren todos**: los 4 mejores pasan intactos (elitismo); el resto de la población nace de cruzar padres elegidos por torneo, con mutación configurable en vivo.
4. En ~15–30 generaciones emerge un linaje que completa vueltas.

El mejor genoma de la sesión se guarda en `localStorage` y puede recargarse con el botón «cargar campeón».

## Estructura

```
index.html          estructura de la página
css/estilos.css     estilos
js/
├── pista.js        geometría del circuito, muros y raycasting
├── red.js          red neuronal 5-6-2 (evaluación de pesos)
├── coche.js        física, sensores y fitness de cada coche
├── evolucion.js    población, torneo, cruce, mutación y elitismo
├── grafica.js      gráfica SVG del historial de fitness
├── campeon.js      persistencia del mejor genoma (localStorage)
├── dibujo.js       render de pista y coches en canvas
└── principal.js    bucle de animación, controles y arranque
```

Los scripts se cargan en orden y comparten ámbito global (sin bundler a propósito: el proyecto se ejecuta abriendo `index.html`).

## Ejecutar

Sin dependencias: abre `index.html` en el navegador, o sírvelo con `npx serve .`. También puede integrarse como iframe o isla estática.

## Posibles mejoras

- Visualizar la red del líder en tiempo real (activaciones).
- Pistas dibujadas por el usuario con el ratón.
- Comparar contra un agente entrenado con RL clásico (DQN) sobre la misma pista.
