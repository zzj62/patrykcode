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

## Recursos de la aplicación

Se incluyen el icono del conejo y seis fondos con audio. En el menú Fondo puedes elegir un vídeo o volver al fondo predeterminado. Usa Ctrl + coma para retroceder y Ctrl + punto para avanzar.

Los archivos de `packages/desktop/apps/desktop/assets/backgrounds/` contienen el vídeo y su versión desenfocada en un mismo MP4. Cada pista WAV se reproduce en bucle junto con su vídeo.

## Ajustes personales

Las preferencias, las conversaciones y las credenciales se mantienen fuera del repositorio.

La opción auto JB requiere un archivo local `JB.txt` junto a `patrykcode.exe`. Al activarla, su contenido se comparte con el servidor y el modelo como instrucciones de sesión. No incluyas secretos.

Se conserva la [licencia del proyecto original](LICENSE).
