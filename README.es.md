<p align="center">
  <img src="docs/images/luma.png" width="74" height="74" alt="">
</p>

<h1 align="center">Luma</h1>

<p align="center">
  <strong>Recupera el menú Inicio con mosaicos que puedes organizar a tu gusto en Windows 11.</strong><br>
  Busca aplicaciones por su nombre o en pinyin y deja tus herramientas favoritas a mano.
</p>

<p align="center">
  <img src="docs/badges/version.svg" alt="version v0.16.1">
  <img src="docs/badges/windows.svg" alt="Windows 11 x64">
  <img src="docs/badges/rust.svg" alt="built with Rust">
  <img src="docs/badges/render.svg" alt="UI Direct2D">
  <img src="docs/badges/size.svg" alt="exe 3.61 MiB">
  <a href="LICENSE"><img src="docs/badges/license.svg" alt="license AGPL-3.0-only"></a>
</p>

<p align="center">
  <a href="README.en.md">English</a> ·
  <a href="README.md">简体中文</a> ·
  <a href="README.zh-TW.md">繁體中文</a> ·
  <a href="README.ja.md">日本語</a> ·
  <a href="README.de.md">Deutsch</a> ·
  <strong>Español</strong> ·
  <a href="README.pt-BR.md">Português (Brasil)</a> ·
  <a href="README.ru.md">Русский</a> ·
  <a href="README.fr.md">Français</a> ·
  <a href="README.ko.md">한국어</a>
</p>

<p align="center">
  <picture>
    <source media="(prefers-color-scheme: dark)" srcset="docs/images/menu-dark.gif">
    <img src="docs/images/menu-light.gif" width="860" alt="Luma se despliega desde el botón Inicio. Un halo sigue al puntero y el menú vuelve a plegarse hacia el botón.">
  </picture>
</p>

<p align="center">
  <a href="#primeros-pasos">Primeros pasos</a> ·
  <a href="#funciones-en-acción">Funciones en acción</a> ·
  <a href="#preguntas-frecuentes">Preguntas frecuentes</a> ·
  <a href="#compilar-desde-el-código-fuente">Compilar desde el código fuente</a> ·
  <a href="docs/guide.md">Manual (chino simplificado)</a>
</p>

## Primeros pasos

**[Descargar Luma.exe · Windows 11 x64](https://github.com/ZeroByteReaper/Luma/releases/download/v0.16.1/Luma.exe)**

Haz doble clic en `Luma.exe` para abrir Luma. El icono está integrado en el ejecutable. No hace falta instalar nada ni descargar otros archivos. También puedes [compilar Luma desde el código fuente](#compilar-desde-el-código-fuente).

Luma admite los 10 idiomas indicados arriba. La opción predeterminada **Usar el idioma del sistema** usa el idioma de pantalla de Windows o el inglés si ese idioma no está disponible. Para cambiarlo, pulsa el globo terráqueo de la parte superior de la guía. El cambio se aplica de inmediato y se guarda por separado de los ajustes de inicio. En la vista previa no se guarda.

La primera vez, elige cómo abrir Luma en «Inicio» y pulsa «Empezar». Para probarlo, conserva el menú de Windows, escribe el nombre de una aplicación y pulsa <kbd>Enter</kbd> para abrirla.

| Opción de inicio | Abrir u ocultar Luma | Al hacer clic en Inicio en la barra de tareas |
| --- | --- | --- |
| Mantener el menú Inicio de Windows (opción predeterminada en instalaciones nuevas) | <kbd>Ctrl</kbd> + <kbd>Win</kbd> | Se abre el menú de Windows |
| Reemplazar el menú Inicio | <kbd>Win</kbd> o <kbd>Ctrl</kbd> + <kbd>Esc</kbd> | Se abre o se oculta Luma |

**Si sustituyes el menú, basta con pulsar <kbd>Win</kbd>.** En este modo, <kbd>Ctrl</kbd> + <kbd>Win</kbd> deja de abrir Luma. Para cambiar de idioma o de modo de inicio, haz clic en el engranaje de la esquina superior derecha y selecciona «Idioma, inicio y guía». Al elegir «Salir de Luma», el menú de Windows vuelve a estar disponible de inmediato.

## Por qué usar Luma

- **Deja cada mosaico en su sitio.** Pon el terminal junto al editor, elige el formato ancho para el reloj y deja un hueco para tu próxima herramienta. Luma recuerda la distribución.
- **Escribe lo que recuerdes del nombre.** Para encontrar la calculadora, escribe `Calculadora` o `calc`. Las aplicaciones nuevas aparecen en «Recién agregadas». Haz clic en «A–Z» para saltar a una letra.
- **Busca aplicaciones y archivos en el mismo cuadro.** Pulsa <kbd>Enter</kbd> para abrir la aplicación seleccionada o <kbd>Ctrl</kbd> + <kbd>Enter</kbd> para enviar el nombre del archivo a [Arke](https://github.com/Koimsurai/Arke). Luma aprovecha el índice de archivos de Arke.
- **El menú se despliega desde el botón Inicio de la pantalla actual y vuelve a él al cerrarse.** Puedes desactivar el efecto genio en **Efectos visuales**. Luma lo omite si las animaciones de Windows están desactivadas.
- **Luma libera recursos gráficos al ocultarse.** La interfaz usa Rust, Direct2D y DirectWrite y funciona sin WebView2. Puedes desactivar por separado el efecto de cristal líquido, el halo que sigue al puntero y el arrastre elástico.
- **Accede a tus carpetas desde la barra inferior.** Abre el escritorio, las descargas, los documentos o las imágenes con un clic. El menú de energía permite bloquear, hibernar, apagar y reiniciar el equipo.

## Funciones en acción

<table>
  <tr>
    <td width="50%" valign="top">
      <img src="docs/images/search.gif" width="100%" alt="Se escribe jsq para encontrar la calculadora y luego 报告.pdf para buscar el archivo con Ctrl + Enter"><br>
      <strong>Búsqueda en pinyin y búsqueda de archivos</strong><br>
      Filtra las aplicaciones con las iniciales en pinyin. Para buscar un archivo, pulsa «Buscar en Arke» y consulta los resultados en Arke.
    </td>
    <td width="50%" valign="top">
      <img src="docs/images/tiles.gif" width="100%" alt="Al arrastrar el mosaico del Explorador de archivos, el de Configuración se desliza al hueco libre"><br>
      <strong>Mosaicos que dejan espacio al arrastrar</strong><br>
      Arrastra una aplicación desde la izquierda a un grupo. Con el botón derecho puedes elegir el tamaño pequeño, mediano, ancho o grande. Suelta para guardar o pulsa Esc para cancelar.
    </td>
  </tr>
  <tr>
    <td width="50%" valign="top">
      <img src="docs/images/glass.gif" width="100%" alt="Las montañas tras el cristal cambian al ajustar la transparencia y el desenfoque"><br>
      <strong>Ajusta el cristal a tu escritorio</strong><br>
      Dos controles independientes regulan la transparencia y el desenfoque del fondo. El menú sigue el tema claro u oscuro de Windows.
    </td>
    <td width="50%" valign="top">
      <img src="docs/images/keys.gif" width="100%" alt="Ctrl + Win abre Luma si conservas el menú de Windows. Al sustituirlo, basta con Win"><br>
      <strong>Elige cómo abrir Luma</strong><br>
      Prueba Ctrl + Win antes de decidir si quieres que el botón Inicio abra Luma. Puedes configurar el inicio automático por separado.
    </td>
  </tr>
  <tr>
    <td width="50%" valign="middle">
      <img src="docs/images/genie.gif" width="100%" alt="Luma se despliega desde el botón Inicio y vuelve a él siguiendo una curva al cerrarse">
    </td>
    <td width="50%" valign="middle">
      <strong>Efecto genio</strong><br>
      El menú se despliega desde el botón Inicio, tanto si está a la izquierda como si está centrado. Al abrir una aplicación o cerrar el menú, este vuelve al botón siguiendo una curva. Prueba al instante distintas velocidades entre 0,5× y 2,0× con el deslizador. La velocidad predeterminada es de 0,6×.<br><br>
      <strong>Vista previa y velocidad</strong> · Conoce Luma → Efecto genio<br>
      <strong>Activar o desactivar</strong> · Engranaje → Efectos visuales → Efecto genio
    </td>
  </tr>
</table>

Estas animaciones forman parte de la guía de Luma. Para volver a verlas, abre el menú del engranaje y elige «Idioma, inicio y guía → Conoce Luma».

### Buscar archivos con Arke

1. Instala el [gestor de archivos Arke](https://github.com/Koimsurai/Arke) y abre Ajustes → Búsqueda. Las opciones descritas corresponden a Arke 0.15.1.
2. Activa la búsqueda en todo el equipo y selecciona al menos una unidad fija local entre las unidades de búsqueda.
3. En Luma, escribe un nombre de archivo o una palabra clave, por ejemplo `报告.pdf`, y pulsa <kbd>Ctrl</kbd> + <kbd>Enter</kbd>.

Luma solo envía la consulta a través de la [interfaz de línea de comandos de Arke](https://github.com/Koimsurai/Arke/blob/v0.15.1/docs/integration.md) cuando solicitas una búsqueda de archivos. Arke gestiona el índice y los resultados. La búsqueda de aplicaciones funciona aunque no tengas Arke instalado.

## Preguntas frecuentes

<details>
<summary><strong>¿Cómo vuelvo a mi idioma si no entiendo el menú?</strong></summary>

Abre PowerShell en la carpeta de Luma y ejecuta `.\Luma.exe --guide`. Haz clic en el globo junto a Luma, arriba a la izquierda, y elige **Español**. La primera opción de la lista restablece **Usar el idioma del sistema**.

Windows proporciona los nombres de las aplicaciones. Luma traduce los nombres predeterminados de los grupos de mosaicos y conserva los que elegiste.

<img src="docs/images/language-menu.png" width="720" alt="Lista de idiomas junto a Luma con el idioma del sistema en primer lugar">

</details>

<details>
<summary><strong>¿Cómo busco actualizaciones de Luma o desactivo la búsqueda automática?</strong></summary>

Abre el menú del engranaje y busca actualizaciones junto al número de versión, en la parte inferior. Un punto rojo en el engranaje indica que hay una nueva versión estable. Tras leer las novedades, puedes pedir otro aviso en 24 horas u omitir esta versión hasta la siguiente. La búsqueda manual sigue mostrando la versión omitida.

La búsqueda automática está activada de forma predeterminada. Luma consulta [GitHub Releases](https://github.com/ZeroByteReaper/Luma/releases) en segundo plano 30 segundos después de iniciarse y luego cada 24 horas. Si falla, no muestra avisos. Para desactivarla, abre «Inicio» en la guía, desactiva la búsqueda automática y pulsa «Empezar» para guardar.

La página de GitHub solo se abre al pulsar el botón. Luma no descarga ni instala actualizaciones automáticamente. La comprobación no envía archivos locales, listas de aplicaciones ni búsquedas. Los modos de vista previa y diagnóstico no se conectan a GitHub. El estado se guarda en `updates-v1.json`.

</details>

<details>
<summary><strong>¿Cómo recupero el menú Inicio de Windows o salgo de Luma?</strong></summary>

En «Idioma, inicio y guía», elige «Mantener el menú Inicio de Windows» y pulsa «Empezar». Si tampoco quieres que Luma se ejecute al iniciar sesión, desactiva «Iniciar con Windows», guarda los cambios y selecciona «Salir de Luma» en el menú del engranaje.

Si el atajo no responde, vuelve a ejecutar `Luma.exe` para abrir el menú o ejecuta `.\Luma.exe --quit` desde la carpeta del programa para salir.

</details>

<details>
<summary><strong>¿Por qué no aparece una aplicación recién instalada?</strong></summary>

Luma detecta cambios en los accesos directos del menú Inicio y en los paquetes de aplicaciones de Windows. La lista se actualiza cuando Windows termina de registrar la aplicación. También puedes actualizarla desde el engranaje con «Actualizar lista de aplicaciones». Los programas portátiles sin una entrada en el menú Inicio podrían no aparecer.

</details>

<details>
<summary><strong>¿Por qué no veo el botón «Buscar en Arke»?</strong></summary>

Comprueba que la búsqueda en todo el equipo esté activada en Arke y que hayas seleccionado una unidad. Borra el contenido del cuadro de búsqueda de Luma y vuelve a escribir la consulta. Luma comprueba el registro de instalación y las carpetas predeterminadas de Arke. Puede que no detecte la versión portátil en otra carpeta.

</details>

<details>
<summary><strong>¿Por qué sigue apareciendo Luma en el Administrador de tareas al ocultar el menú?</strong></summary>

Luma espera el atajo de teclado en segundo plano y conserva el índice de aplicaciones y los iconos originales. Tras 3 segundos con el menú oculto, libera los mapas de bits grandes. A los 15 segundos libera también la caché de composición de texto y las capas de cristal. Si vuelves a abrir el menú antes, Luma puede reutilizar esos recursos.

</details>

<details>
<summary><strong>¿Dónde se guardan la distribución y los ajustes?</strong></summary>

Escribe `%LOCALAPPDATA%\LumaStart` en la barra de direcciones del Explorador de archivos. Copia `layout-v2.json` para guardar la distribución de los mosaicos. El idioma, la apariencia, el modo de apertura y la lista de aplicaciones recién añadidas se guardan en archivos independientes de esa carpeta. Windows gestiona el inicio automático para la cuenta actual.

</details>

## Compilar desde el código fuente

En Windows 11 x64, instala la versión estable de Rust (MSVC) y Visual Studio C++ Build Tools con el SDK de Windows. Ejecuta estos comandos en PowerShell desde la raíz del proyecto.

```powershell
cargo test --release --locked
cargo build --release --locked
.\target\release\Luma.exe --guide
```

## Documentación y comentarios

<a href="docs/images/menu-light.png">Tema claro</a> · <a href="docs/images/menu-dark.png">Tema oscuro</a>

[Manual en chino simplificado](docs/guide.md) · [Compatibilidad y diagnóstico](docs/guide.md#兼容性与诊断) · [Licencias de terceros](THIRD-PARTY.txt)

[Guía de contribución](CONTRIBUTING.md) · [Código de conducta](CODE_OF_CONDUCT.md) · [Informar de un problema de seguridad](SECURITY.md)

Al informar de un problema, incluye las versiones de Luma y Windows, el modo de apertura y los pasos para reproducirlo. Si es un problema visual, indica también la escala de la pantalla y los efectos activados. Antes de compartir capturas o registros de diagnóstico, comprueba si contienen datos personales.

## Star history

[![Luma Star History](https://api.star-history.com/svg?repos=ZeroByteReaper/Luma&type=Date)](https://www.star-history.com/#ZeroByteReaper/Luma&Date)

## Licencia

Luma se distribuye bajo la [GNU Affero General Public License, solo la versión 3](LICENSE) (`AGPL-3.0-only`).
