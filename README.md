# Patrykcode

Personalización de escritorio para Windows basada en [OpenCode](https://github.com/anomalyco/opencode/tree/61d5b366b6a64218a36c7840d07554f419d05972). Incluye ajustes de apariencia, efectos ambientales y fondos opcionales.

## Compilación

Desde Windows con Rust, Cargo y las herramientas de compilación de Visual Studio, sigue los requisitos de [Desktop](packages/desktop/AGENTS.md). Ejecuta desde la raíz del proyecto.

```powershell
Set-Location packages/desktop
cargo build --locked --profile release-quick -p opencode-desktop --bin patrykcode --no-default-features --features embed-plugins,office
.\target\release-quick\patrykcode.exe --live --patrykcode
```

Para el servidor local se necesita la CLI de OpenCode. El empaquetado MSI opcional usa Python 3.12 de 64 bits y los archivos del motor de OpenCode instalados localmente.

## Recursos locales

Esta copia utiliza el icono de OpenCode y el fondo predeterminado. Los clips, el audio, las conversaciones y las preferencias personales se mantienen fuera del repositorio. Los fondos opcionales se cargan desde `packages/desktop/apps/desktop/assets/backgrounds/`. Cada archivo `.glass.mp4` contiene la imagen y su versión desenfocada una junto a otra. La pista `.wav` usa el mismo nombre base.

La opción auto JB requiere un archivo local `JB.txt` en la raíz. Al activarla, su contenido se comparte con el servidor y el modelo como instrucciones de sesión. No incluyas secretos.

Se conserva la [licencia del proyecto original](LICENSE).
