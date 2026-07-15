# NeuroPista · Neuroevolución en el navegador

Coches controlados por redes neuronales diminutas (5→6→2) cuyos pesos **no se entrenan con backpropagation: evolucionan** con un algoritmo genético (selección por torneo, cruce uniforme, mutación gaussiana y elitismo).

## Cómo funciona
1. **Generación 1**: 60 coches con pesos aleatorios. Chocan casi al instante.
2. **Fitness**: checkpoints superados a lo largo del circuito.
3. **Cuando mueren todos**: los 4 mejores pasan intactos (elitismo); el resto de la población nace de cruzar padres elegidos por torneo, con mutación configurable.
4. En ~15–30 generaciones emerge un linaje que completa vueltas.

## Ejecutar
Es un único `index.html` sin dependencias. Ábrelo en el navegador o intégralo en el portfolio como iframe / isla estática.

## Ideas de mejora (para iterar en el blog)
- Guardar el mejor genoma en `localStorage` y botón «cargar campeón».
- Visualizar la red del líder en tiempo real (activaciones).
- Pistas generadas por el usuario dibujando con el ratón.
