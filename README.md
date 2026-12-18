# Keychron Battery Tray

Indicador de batería para ratones Keychron en el área de notificación de Windows. Escrito en Rust con Win32 y el backend nativo de Windows de `hidapi`. Funciona sin navegador, conexión a Internet ni servicio residente adicional.

[![Windows CI](https://github.com/Mancuerna/keychron-battery/actions/workflows/ci.yml/badge.svg)](https://github.com/Mancuerna/keychron-battery/actions/workflows/ci.yml)

**[Descargar para Windows x64](https://github.com/Mancuerna/keychron-battery/releases/latest/download/KeychronBatteryTray.exe)** · [Todas las versiones y sus sumas SHA-256](https://github.com/Mancuerna/keychron-battery/releases) · [Novedades](CHANGELOG.md)

Guarda `KeychronBatteryTray.exe` en una carpeta estable y ábrelo directamente. Para actualizar, selecciona **Salir** en el menú, sustituye el ejecutable y vuelve a abrirlo.

## Uso

![Ejemplos del icono con carga normal, baja, crítica, en carga y sin conexión](docs/indicadores.png)

El número dentro de la batería indica el porcentaje actual. La barra inferior representa la carga restante. Pasa el cursor por encima para consultar también el modelo, la conexión y el estado de carga. Si Windows coloca el icono en el menú **^**, arrástralo junto al reloj para dejarlo visible.

| Indicador | Significado |
| --- | --- |
| Verde | Más del 25 % |
| Ámbar | Entre el 11 y el 25 % |
| Rojo | 10 % o menos |
| Azul | Cargando |
| Guion | Sin lectura actual |

Haz clic en el icono para **Actualizar ahora**, activar o desactivar **Iniciar con Windows** o **Salir**. La aplicación consulta el dispositivo cada 60 segundos. Si pierde la conexión, reintenta cada 15 segundos. Si el ratón está en reposo, muévelo y pulsa **Actualizar ahora**.

El inicio automático es opcional y viene desactivado. Al activarlo se guarda la ruta del ejecutable en el valor `KeychronBatteryTray` de `HKCU\Software\Microsoft\Windows\CurrentVersion\Run`. Desactívalo antes de mover o borrar el archivo. Solo se ejecuta una instancia de la bandeja por sesión.

## Compatibilidad

| Ratón | Conexión | Verificación |
| --- | --- | --- |
| G6 HE 8K · `3434:D09D` | TurboLink 8K · `3434:D05A` | Probado en Windows x64 con hardware real |
| G6 HE 8K · `3434:D09D` | Cable USB | Implementado, pendiente de prueba física |
| M6 8K · `3434:D049` | Cable USB o Ultra-Link 8K · `3434:D028` | Experimental |
| M6 · `3434:D064` | Cable USB o Link-KM · `3434:D026` | Experimental |

La aplicación muestra un solo ratón y da prioridad al cable. Se consulta la batería instalada en el ratón. Quedan fuera de esta versión Bluetooth, la batería de repuesto de la base y los protocolos 1K y 4K. Otros modelos o revisiones de firmware pueden necesitar comandos diferentes.

## Compilación

En Windows, instala [Rust con la cadena MSVC](https://www.rust-lang.org/tools/install) y las herramientas de compilación de Visual Studio con C++ para escritorio y el SDK de Windows. Desde la raíz del proyecto, ejecuta en PowerShell

```powershell
cargo build --release --locked
.\target\release\keychron-battery-tray.exe
```

Para consultar una sola vez sin abrir otro icono, usa una tubería en PowerShell porque el ejecutable pertenece al subsistema gráfico de Windows.

```powershell
.\target\release\keychron-battery-tray.exe --status | Out-String
```

El comando devuelve 0 si recibe una lectura válida y 1 si no la consigue. Para comprobar el proyecto localmente, ejecuta

```powershell
cargo fmt --check
cargo clippy --locked --all-targets -- -D warnings
cargo test --locked
```

## Publicar una versión

Los cambios que llegan a `main` con mensajes de [Conventional Commits](https://www.conventionalcommits.org/es/v1.0.0/) alimentan la propuesta de [Release Please](https://github.com/googleapis/release-please-action). Usa `fix:` para correcciones y `feat:` para funciones nuevas. Revisa la versión, el historial y las pruebas de Windows antes de fusionar la propuesta.

Tras la fusión, GitHub Actions compila la etiqueta de versión, comprueba los metadatos de Windows y adjunta el ejecutable y su SHA-256 al borrador. Descarga y coteja ambos archivos antes de publicar. Para reintentar una publicación interrumpida, selecciona **Actions → Release → Run workflow** e indica la etiqueta existente, por ejemplo `v0.2.0`. El flujo rechaza versiones que ya estén publicadas.

Para probar el empaquetado localmente, ejecuta `./scripts/build.ps1` con PowerShell 7.4 o posterior. Los archivos se generan en `dist/`.

## Cómo se obtiene la batería

La [guía de Keychron](https://www.keychron.com/blogs/news/keychron-launcher-guide) explica el uso de WebHID. Los comandos de esta aplicación proceden del comportamiento observado en [Launcher](https://launcher.keychron.com/) y de la comprobación de las respuestas con el receptor. No se ha encontrado una API oficial documentada para leer este porcentaje. El protocolo puede cambiar con el firmware.

La aplicación abre la colección HID de fabricante con página de uso `0xFFC1` y uso `0x0001`. Los índices empiezan en cero e incluyen el identificador de informe que Windows coloca en el primer byte. Solo se envían consultas de estado, sin cambios de configuración ni de firmware.

| Consulta | Solicitud | Respuesta | Interpretación |
| --- | --- | --- | --- |
| Estado del receptor | `B5 03` | `B6 03` | Tres registros de cinco bytes desde el índice 3. Cada registro contiene VID y PID en orden little-endian y un byte de conexión. |
| Información del ratón | `B3 06` | `B4 06` | El byte 20 contiene el porcentaje en los siete bits inferiores y el indicador de carga en el bit superior. |

Por ejemplo, `0x36` representa 54 % en batería y `0xB6` representa 54 % cargando. El lector descarta valores superiores a 100 y respuestas vacías. Consulta [el lector y sus pruebas](src/battery.rs) para ver el tratamiento de los informes.

Otras referencias técnicas son [el controlador de BatteryHub](https://github.com/maoleng/Wireless-Device-Battery-Monitor/blob/main/src/drivers/keychron.cpp), [keychronctl](https://github.com/impact112/keychronctl), [keychron-battery](https://github.com/xdarklight/keychron-battery) y la [documentación de Shell_NotifyIconW](https://learn.microsoft.com/en-us/windows/win32/api/shellapi/nf-shellapi-shell_notifyiconw).

Proyecto independiente sin afiliación con Keychron.
