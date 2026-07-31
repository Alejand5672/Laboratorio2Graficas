# Luis Alejandro Hernandez Marquez (241424)
# Laboratorio 2: Conway's Game of Life
# prof. Pablo Koch

Implementación del **Juego de la Vida de Conway** utilizando Rust y Raylib.

El proyecto simula la evolución de diferentes organismos dentro de un framebuffer de baja resolución. Cada célula puede estar viva o muerta, y su estado cambia en cada generación según la cantidad de vecinos vivos que posee.

## Demostración

![Demostración del Juego de la Vida](docs/lab2.gif)

## Ejecución

Se requiere Rust y Cargo. Desde la raíz del proyecto ejecutar:

```bash
cargo run
```