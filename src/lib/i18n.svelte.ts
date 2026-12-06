import { app } from './store.svelte';
import type { Language } from './types';

/**
 * English source strings are the lookup keys. The Spanish catalogue maps them to
 * Spanish text; when a key is missing the English source is shown unchanged.
 */
const es: Record<string, string> = {
  ".": ".",
  "Loading identity configuration…": "Cargando configuración de identidad…",
  Updates: "Actualizaciones",
  "GitHub releases": "Releases de GitHub",
  "Up to date": "Actualizado",
  "Installed version": "Versión instalada",
  "Latest version": "Última versión",
  Source: "Origen",
  "Check for updates": "Buscar actualizaciones",
  "Update now": "Actualizar ahora",
  "Refresh process list": "Actualizar lista de procesos",
  "Monitored process": "Proceso a detectar",
  "Exact executable name to detect, for example game.exe. ABJ never inspects other processes.":
    "Nombre exacto del ejecutable a detectar, por ejemplo game.exe. ABJ nunca inspecciona otros procesos.",
  Apply: "Aplicar",
  "Use an executable name only, for example game.exe":
    "Usa solo el nombre del ejecutable, por ejemplo game.exe",
  Language: "Idioma",
  "Interface language. Technical log details remain in English.":
    "Idioma de la interfaz. Los detalles técnicos de los registros permanecen en inglés.",
  "Preview 15s": "Vista previa 15 s",
  "Preview activity": "Probar actividad",
  "Previewing…": "Mostrando…",
  Overview: "Resumen",
  Presence: "Presencia",
  "Monitor paused": "Monitor en pausa",
  "Monitor active": "Monitor activo",
  "Monitor offline": "Monitor apagado",
  "Discord ready": "Discord listo",
  "Discord offline": "Discord desconectado",
  "Identity session live": "Sesión de identidad activa",
  "Identity armed": "Identidad preparada",
  "Identity disabled": "Identidad desactivada",
  "Discord only displays them if those exact assets exist in your application.":
    "Discord solo las muestra si esos assets exactos existen en tu aplicación.",
  "ABJ cannot start or verify Medal recording":
    "ABJ no puede iniciar ni verificar la grabación de Medal",
  "ABJ could not start": "ABJ no pudo iniciarse",
  "Third-party names": "Nombres de terceros",
  "Game names, logos and trademarks belong to their respective owners. ABJ only uses the identity labels and executable names configured by the user; no game files are accessed or modified.":
    "Los nombres, logos y marcas de los juegos pertenecen a sus respectivos propietarios. ABJ solo usa las etiquetas de identidad y nombres de ejecutable configurados por el usuario; no se accede ni se modifican archivos de juego.",
  About: "Acerca de",
  "Accent color": "Color de acento",
  "Accent color and motion": "Color de acento y movimiento",
  Access: "Acceso",
  Activity: "Actividad",
  "Activity configuration": "Configuración de actividad",
  "Activity name": "Nombre de actividad",
  "Adds a reversible entry to the current user's Run key. No administrator rights required.":
    "Añade una entrada reversible a la clave Run del usuario actual. No requiere permisos de administrador.",
  "Adds the session start timestamp to the Discord activity while the identity session is active.":
    "Añade la hora de inicio de la sesión a la actividad de Discord mientras la sesión de identidad está activa.",
  "An independent Windows companion that runs the Game Identity Engine, detects a configurable process and publishes a Discord Rich Presence activity over Discord's local IPC channel. It does not modify the game, inject code, use bots, or store Discord user tokens.":
    "Un acompañante independiente para Windows que ejecuta el Motor de Identidad de Juego, detecta un proceso configurable y publica una actividad de Discord Rich Presence por el canal IPC local de Discord. No modifica el juego, no inyecta código, no usa bots ni guarda tokens de usuario de Discord.",
  Appearance: "Apariencia",
  Application: "Aplicación",
  "Application logs": "Registros de la aplicación",
  "Associated process": "Proceso asociado",
  Auto: "Automático",
  "Automatic detection": "Detección automática",
  "Autostart entry": "Entrada de inicio automático",
  "Begin monitoring the configured process when ABJ starts. You can also pause it from the Detection section.":
    "Empieza a vigilar el proceso configurado cuando ABJ arranca. También puedes pausarlo desde la sección Detección.",
  "Build and runtime environment": "Entorno de compilación y ejecución",
  "Build profile": "Perfil de compilación",
  "Button label": "Etiqueta del botón",
  Cancel: "Cancelar",
  Capture: "Captura",
  "Capture preference": "Preferencia de captura",
  "Capture sources": "Fuentes de captura",
  "Changes are applied to new or reconnected presence sessions.":
    "Los cambios se aplican a sesiones de presencia nuevas o reconectadas.",
  "Check interval": "Intervalo de comprobación",
  Clear: "Limpiar",
  "Clear logs": "Limpiar registros",
  "Clears the Application ID, activity texts, art keys, detection interval and preferences. Logs are not deleted.":
    "Borra el Application ID, los textos de actividad, las claves de arte, el intervalo de detección y las preferencias. Los registros no se eliminan.",
  "Clears the published presence, closes the Discord IPC connection and stops the process monitor.":
    "Limpia la presencia publicada, cierra la conexión IPC con Discord y detiene el monitor de procesos.",
  Close: "Cerrar",
  "Close logs": "Cerrar registros",
  "Closing the window hides it in the notification area instead of exiting. Quit from the tray menu or the About section.":
    "Al cerrar la ventana se oculta en el área de notificación en lugar de salir. Sal desde el menú de bandeja o la sección Acerca de.",
  "Command center": "Centro de control",
  "Configuration file": "Archivo de configuración",
  "Configure the activity ABJ publishes over Discord's local IPC for the active game identity. Art asset keys must match the assets uploaded to your Discord application.":
    "Configura la actividad que ABJ publica por el IPC local de Discord para la identidad de juego activa. Las claves de arte deben coincidir con los assets subidos a tu aplicación de Discord.",
  "Confirm reset": "Confirmar restablecimiento",
  "Connection facts": "Datos de conexión",
  "Controls the verbosity written to the log files.":
    "Controla el detalle escrito en los archivos de registro.",
  "Credits & licenses": "Créditos y licencias",
  "Current configuration": "Configuración actual",
  "Custom accent color": "Color de acento personalizado",
  "Custom color": "Color personalizado",
  "Daily logs with timestamp, level, component and message. Kept locally under AppData.":
    "Registros diarios con fecha, nivel, componente y mensaje. Se guardan localmente en AppData.",
  Dashboard: "Panel",
  "Data directory": "Directorio de datos",
  "Data folder": "Carpeta de datos",
  "Designed and implemented as an independent desktop application. MIT License.":
    "Diseñada e implementada como aplicación de escritorio independiente. Licencia MIT.",
  "Desktop / window": "Escritorio / ventana",
  "Desktop capture": "Captura de escritorio",
  Details: "Detalles",
  Detection: "Detección",
  "Detection interval": "Intervalo de detección",
  "Detection safety": "Seguridad de la detección",
  Diagnostics: "Diagnóstico",
  "Disables glow animations and transitions for a calmer interface.":
    "Desactiva las animaciones de brillo y las transiciones para una interfaz más tranquila.",
  "Discord Application ID": "Application ID de Discord",
  "Discord button": "Botón de Discord",
  "Discord details": "Detalles de Discord",
  "Discord IPC handshake": "Handshake IPC de Discord",
  "Discord preview": "Vista previa de Discord",
  "Discord state": "Estado de Discord",
  "Dismiss notification": "Descartar notificación",
  "Each stage performs a real operation against the current backend and Discord IPC. No result is marked correct unless the expected response was received.":
    "Cada etapa realiza una operación real contra el backend actual y el IPC de Discord. Ningún resultado se marca como correcto salvo que se haya recibido la respuesta esperada.",
  "elapsed 00:00": "transcurrido 00:00",
  "End session": "Finalizar sesión",
  Folder: "Carpeta",
  "Game files": "Archivos del juego",
  "Game Identity": "Identidad de juego",
  "Game Identity Engine": "Motor de identidad de juego",
  "Game Identity session": "Sesión de identidad de juego",
  "Game identity status": "Estado de la identidad de juego",
  "Game name": "Nombre del juego",
  "Game server link": "Enlace del servidor",
  Handshake: "Handshake",
  "How often the backend refreshes the process list. Shorter intervals react faster; longer intervals use fewer resources.":
    "Con qué frecuencia el backend actualiza la lista de procesos. Intervalos cortos reaccionan antes; intervalos largos consumen menos recursos.",
  Identity: "Identidad",
  "Identity changes are applied immediately.":
    "Los cambios de identidad se aplican al instante.",
  "Identity configuration": "Configuración de identidad",
  "Identity state": "Estado de identidad",
  "Identity status": "Estado de identidad",
  "Identity, process, Discord and capture": "Identidad, proceso, Discord y captura",
  Injection: "Inyección",
  "Inspect backend events and errors": "Inspecciona eventos y errores del backend",
  Integrations: "Integraciones",
  "IPC, handshake and activity probes": "Pruebas de IPC, handshake y actividad",
  "Join server": "Unirse al servidor",
  "Jump to a real operation": "Ir a una operación real",
  "Large image key": "Clave de imagen grande",
  "Large image tooltip": "Texto de imagen grande",
  "Last check": "Última comprobación",
  "Last process check": "Última comprobación del proceso",
  "Launch minimized": "Iniciar minimizado",
  License: "Licencia",
  "Live output from the Rust backend": "Salida en vivo del backend Rust",
  "Live state of the Game Identity Engine, the Discord IPC connection and your capture integrations.":
    "Estado en vivo del Motor de Identidad de Juego, la conexión IPC con Discord y tus integraciones de captura.",
  "Loading identity configuration.": "Cargando configuración de identidad.",
  "Local diagnostics": "Diagnóstico local",
  "Local IPC protocol implemented directly against Discord's named pipes. Discord is a trademark of Discord Inc. This project is not affiliated with Discord.":
    "Protocolo IPC local implementado directamente sobre los named pipes de Discord. Discord es una marca de Discord Inc. Este proyecto no está afiliado a Discord.",
  "Log directory": "Directorio de registros",
  "Log files": "Archivos de registro",
  "Log level": "Nivel de registro",
  Logging: "Registro",
  Logs: "Registros",
  "Logs folder": "Carpeta de registros",
  "Main navigation": "Navegación principal",
  "Master switch for publishing any activity to Discord.":
    "Interruptor principal para publicar cualquier actividad en Discord.",
  "Medal custom game API": "API de juegos personalizados de Medal",
  "Medal installed": "Medal instalado",
  "Medal running": "Medal en ejecución",
  Minimize: "Minimizar",
  "Minimize to tray": "Minimizar a la bandeja",
  Monitor: "Monitor",
  "Native backend, window management, tray integration and IPC. Licensed under MIT/Apache-2.0.":
    "Backend nativo, gestión de ventanas, bandeja del sistema e IPC. Con licencia MIT/Apache-2.0.",
  Never: "Nunca",
  "Never modified": "Nunca modificado",
  "No bot, token or OAuth required": "No requiere bot, token ni OAuth",
  "No sessions recorded yet": "Aún no hay sesiones registradas",
  "No tokens": "Sin tokens",
  "Not exposed by Medal · manual detection only":
    "No expuesto por Medal · solo detección manual",
  "One identity, one process, one real session. ABJ tracks the configured executable and publishes the identity to Discord only while the session is active.":
    "Una identidad, un proceso, una sesión real. ABJ sigue el ejecutable configurado y publica la identidad en Discord solo mientras la sesión está activa.",
  Open: "Abrir",
  "Open data folder": "Abrir carpeta de datos",
  "Open logs": "Abrir registros",
  "Open logs folder": "Abrir carpeta de registros",
  "Open Medal capture": "Abrir captura de Medal",
  "Open-source foundations": "Bases de código abierto",
  "Persisted in AppData": "Guardado en AppData",
  "Pick any color. It is validated as #RRGGBB and saved to AppData.":
    "Elige cualquier color. Se valida como #RRGGBB y se guarda en AppData.",
  Platform: "Plataforma",
  "Example Game": "Juego de ejemplo",
  "Playing Example Game": "Jugando a un juego de ejemplo",
  "Prefer Medal": "Preferir Medal",
  Preferences: "Preferencias",
  "Previous session ended": "Sesión anterior finalizada",
  "Primary text": "Texto principal",
  "Process intelligence": "Inteligencia de procesos",
  "Process list · read-only": "Lista de procesos · solo lectura",
  "Process monitor": "Monitor de procesos",
  "Process monitor and polling interval": "Monitor de procesos e intervalo",
  "Process name match · case-insensitive · own PID excluded":
    "Coincidencia por nombre · sin distinguir mayúsculas · PID propio excluido",
  "Product information": "Información del producto",
  "Quick actions": "Acciones rápidas",
  Quit: "Salir",
  "Quit ABJ": "Salir de ABJ",
  "Reactive interface and build tooling. Svelte and Vite are MIT licensed; Tailwind CSS is MIT licensed.":
    "Interfaz reactiva y herramientas de compilación. Svelte y Vite tienen licencia MIT; Tailwind CSS también.",
  "Read-only detection": "Detección de solo lectura",
  "Read-only summary": "Resumen de solo lectura",
  "READY response required": "Se requiere respuesta READY",
  "Real start and end events from the monitor":
    "Eventos reales de inicio y fin del monitor",
  "Real state reported by the backend": "Estado real informado por el backend",
  "Reduced effects": "Efectos reducidos",
  Refresh: "Actualizar",
  Reset: "Restablecer",
  "Reset all configuration": "Restablecer toda la configuración",
  "Restore defaults": "Restaurar valores predeterminados",
  "Rich Presence publishing": "Publicación de Rich Presence",
  Runtime: "Ejecución",
  "Runtime activity": "Actividad en ejecución",
  Save: "Guardar",
  "Save & test": "Guardar y probar",
  "Save configuration": "Guardar configuración",
  "Save identity": "Guardar identidad",
  "Saved to your local ABJ data folder":
    "Guardado en tu carpeta de datos local de ABJ",
  "Secondary text": "Texto secundario",
  "Session logs": "Registros de sesión",
  "Session timeline": "Línea de tiempo de sesiones",
  "Session timer": "Temporizador de sesión",
  Sessions: "Sesiones",
  Settings: "Ajustes",
  "Show elapsed timer": "Mostrar temporizador transcurrido",
  "Show elapsed timestamp": "Mostrar marca de tiempo transcurrida",
  "Show elapsed timestamp in Discord": "Mostrar tiempo transcurrido en Discord",
  "Shows the activity in Discord for 15 seconds, then clears it":
    "Muestra la actividad en Discord 15 segundos y luego la borra",
  "Shows the configured activity in Discord for 15 seconds, then clears it":
    "Muestra la actividad configurada en Discord 15 segundos y luego la borra",
  "Small image key": "Clave de imagen pequeña",
  "Small image tooltip": "Texto de imagen pequeña",
  "Start a session from Game Identity to record the first one.":
    "Inicia una sesión desde Identidad de juego para registrar la primera.",
  "Start ABJ directly in the notification area, useful together with Windows autostart.":
    "Inicia ABJ directamente en el área de notificación, útil junto al inicio automático de Windows.",
  "Start detection automatically": "Iniciar detección automáticamente",
  "Start session": "Iniciar sesión",
  "Start session automatically": "Iniciar sesión automáticamente",
  "Start with Windows": "Iniciar con Windows",
  "Starting the presence engine.": "Iniciando el motor de presencia.",
  "Starts the identity session as soon as the associated process is detected.":
    "Inicia la sesión de identidad en cuanto se detecta el proceso asociado.",
  "Startup & tray": "Inicio y bandeja",
  "Startup, tray behavior, detection and logging. Preferences are stored locally in your AppData folder.":
    "Inicio, bandeja, detección y registros. Las preferencias se guardan localmente en tu carpeta AppData.",
  State: "Estado",
  Target: "Objetivo",
  "Technical details, credits and license information.":
    "Detalles técnicos, créditos y licencias.",
  "Technical information": "Información técnica",
  "Test Center": "Centro de pruebas",
  "The art boxes show the configured keys:":
    "Los recuadros de arte muestran las claves configuradas:",
  "The numeric Application ID from your Discord application. ABJ uses it for the IPC handshake; it does not need a bot or a user token.":
    "El Application ID numérico de tu aplicación de Discord. ABJ lo usa para el handshake IPC; no necesita bot ni token de usuario.",
  "Tracked by ABJ": "Seguido por ABJ",
  Transport: "Transporte",
  "Uses the real session start time.": "Usa la hora real de inicio de la sesión.",
  "Verified state from the Rust backend": "Estado verificado por el backend Rust",
  "What ABJ does and does not do": "Lo que ABJ hace y no hace",
  "When someone clicks your activity in Discord, this link opens as a button. It must start with https:// and point to your game server (Discord invite, server page or launcher).":
    "Cuando alguien pulsa tu actividad en Discord, este enlace se abre como botón. Debe empezar por https:// y apuntar al servidor de tu juego (invitación de Discord, página del servidor o launcher).",
  "Window capture": "Captura de ventana",
  "Windows integration": "Integración con Windows",
  Workspace: "Espacio de trabajo",
};

export function locale(): Language {
  return app.config?.language ?? 'es';
}

export function t(source: string): string {
  if (locale() === 'es') return es[source] ?? source;
  return source;
}
