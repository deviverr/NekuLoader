import type { Language } from "./i18n";

/**
 * Texts keyed by their English wording, in the order of LANGUAGES. That covers
 * what the Rust side reports (job stages, errors, component states), which only
 * exists in English there, and labels that are not worth a key of their own.
 *
 * `{0}`, `{1}` … stand for the variable parts, so "Track 3 of 12" is recognised
 * as "Track {0} of {1}". Unknown texts are shown as they are.
 */
type Row = readonly [en: string, ru: string, uk: string, es: string, fr: string, de: string];

const rows: Row[] = [
  // --- interface ------------------------------------------------------------
  ["Downloads", "Загрузки", "Завантаження", "Descargas", "Téléchargements", "Downloads"],
  ["Some downloads are paused. Open Downloads to continue them.", "Есть приостановленные загрузки. Продолжить их можно в окне «Загрузки».", "Є призупинені завантаження. Продовжити їх можна у вікні «Завантаження».", "Hay descargas en pausa. Continúalas en Descargas.", "Des téléchargements sont en pause. Reprenez-les dans Téléchargements.", "Einige Downloads sind pausiert. Unter „Downloads“ geht es weiter."],
  ["Components are still being installed. Close anyway and start again later?", "Компоненты ещё устанавливаются. Закрыть и начать заново позже?", "Компоненти ще встановлюються. Закрити й почати заново пізніше?", "Los componentes aún se están instalando. ¿Cerrar y empezar de nuevo más tarde?", "Les composants sont encore en cours d’installation. Fermer et recommencer plus tard ?", "Komponenten werden noch installiert. Trotzdem schließen und später neu beginnen?"],
  ["Keep NekuLoader open until this ends.", "Не закрывайте NekuLoader, пока идёт установка.", "Не закривайте NekuLoader, доки триває встановлення.", "No cierres NekuLoader hasta que termine.", "Gardez NekuLoader ouvert jusqu’à la fin.", "Lass NekuLoader geöffnet, bis das fertig ist."],
  ["Tracks: {0}", "Треков: {0}", "Треків: {0}", "Pistas: {0}", "Pistes : {0}", "Titel: {0}"],
  ["Log (lines: {0})", "Журнал (строк: {0})", "Журнал (рядків: {0})", "Registro (líneas: {0})", "Journal (lignes : {0})", "Protokoll (Zeilen: {0})"],
  ["Ready: {0}", "Готово: {0}", "Готово: {0}", "Listo: {0}", "Terminé : {0}", "Fertig: {0}"],
  ["Pause the active downloads first ({0}).", "Сначала приостановите загрузки (активных: {0}).", "Спочатку призупиніть завантаження (активних: {0}).", "Primero pausa las descargas activas ({0}).", "Mettez d’abord en pause les téléchargements actifs ({0}).", "Pausiere zuerst die aktiven Downloads ({0})."],
  ["Progress", "Ход выполнения", "Перебіг виконання", "Progreso", "Progression", "Fortschritt"],
  ["{0} degrees", "Градусов: {0}", "Градусів: {0}", "{0} grados", "{0} degrés", "{0} Grad"],
  ["Choose download folder", "Выберите папку", "Виберіть теку", "Elige una carpeta", "Choisissez un dossier", "Ordner wählen"],
  ["Choose cookies.txt", "Выберите cookies.txt", "Виберіть cookies.txt", "Elige cookies.txt", "Choisissez cookies.txt", "cookies.txt wählen"],
  ["Choose a background image", "Выберите фоновое изображение", "Виберіть фонове зображення", "Elige una imagen de fondo", "Choisissez une image de fond", "Hintergrundbild wählen"],
  ["unauthorized", "разрешите отладку на экране телефона", "дозвольте налагодження на екрані телефона", "permite la depuración en el teléfono", "autorisez le débogage sur le téléphone", "Debugging am Handy erlauben"],
  ["offline", "не отвечает", "не відповідає", "no responde", "ne répond pas", "antwortet nicht"],
  ["device", "подключён", "підключено", "conectado", "connecté", "verbunden"],
  ["Click or press Enter to pet. Drag, or use left and right arrow keys, to move along the player.", "Нажмите мышью или Enter, чтобы погладить. Перетащите или нажимайте стрелки влево и вправо, чтобы передвинуть.", "Натисніть мишею або Enter, щоб погладити. Перетягніть або натискайте стрілки вліво та вправо, щоб пересунути.", "Haz clic o pulsa Intro para acariciar. Arrastra o usa las flechas izquierda y derecha para mover.", "Cliquez ou appuyez sur Entrée pour caresser. Faites glisser ou utilisez les flèches gauche et droite pour déplacer.", "Klicken oder Enter drücken zum Streicheln. Ziehen oder Pfeiltasten links und rechts zum Bewegen."],

  // --- labels ---------------------------------------------------------------
  ["Music link", "Ссылка на музыку", "Посилання на музику", "Enlace de música", "Lien musical", "Musiklink"],
  ["Clear link", "Очистить ссылку", "Очистити посилання", "Borrar enlace", "Effacer le lien", "Link löschen"],
  ["Audio format", "Формат аудио", "Формат аудіо", "Formato de audio", "Format audio", "Audioformat"],
  ["Search library", "Поиск по библиотеке", "Пошук у бібліотеці", "Buscar en la biblioteca", "Rechercher dans la bibliothèque", "Bibliothek durchsuchen"],
  ["Local collection", "Музыка на компьютере", "Музика на комп’ютері", "Colección local", "Collection locale", "Lokale Sammlung"],
  ["Local audio", "Файл на компьютере", "Файл на комп’ютері", "Audio local", "Fichier local", "Lokale Datei"],
  ["{0} of {1}", "{0} из {1}", "{0} з {1}", "{0} de {1}", "{0} sur {1}", "{0} von {1}"],
  ["No tracks match that search", "Ничего не найдено", "Нічого не знайдено", "Ninguna canción coincide", "Aucun titre ne correspond", "Keine passenden Titel"],
  ["Scanning your music folder", "Просматриваю папку с музыкой", "Переглядаю теку з музикою", "Buscando en tu carpeta de música", "Analyse du dossier de musique", "Musikordner wird durchsucht"],
  ["No audio files found", "Музыка не найдена", "Музику не знайдено", "No se encontraron archivos de audio", "Aucun fichier audio trouvé", "Keine Audiodateien gefunden"],
  ["Try a title, artist, album, or format.", "Попробуйте название, исполнителя, альбом или формат.", "Спробуйте назву, виконавця, альбом або формат.", "Prueba con título, artista, álbum o formato.", "Essayez un titre, un artiste, un album ou un format.", "Versuche Titel, Interpret, Album oder Format."],
  ["Download music, or point Settings at a different folder and rescan.", "Скачайте музыку или выберите другую папку в настройках.", "Завантажте музику або виберіть іншу теку в налаштуваннях.", "Descarga música o elige otra carpeta en Ajustes.", "Téléchargez de la musique ou choisissez un autre dossier dans les réglages.", "Lade Musik herunter oder wähle in den Einstellungen einen anderen Ordner."],
  ["Downloads square cover art again from each track's source and embeds it (WAV and FLAC included).", "Заново скачивает квадратные обложки из источника каждого трека и записывает их в файлы (включая WAV и FLAC).", "Заново завантажує квадратні обкладинки з джерела кожного треку й записує їх у файли (зокрема WAV і FLAC).", "Vuelve a descargar las portadas cuadradas desde el origen de cada pista y las incrusta (también en WAV y FLAC).", "Retélécharge les pochettes carrées depuis la source de chaque titre et les intègre (WAV et FLAC compris).", "Lädt quadratische Cover erneut von der Quelle jedes Titels und bettet sie ein (auch in WAV und FLAC)."],
  ["Show in folder", "Показать в папке", "Показати в теці", "Mostrar en la carpeta", "Afficher dans le dossier", "Im Ordner anzeigen"],
  ["Show {0} in folder", "Показать «{0}» в папке", "Показати «{0}» у теці", "Mostrar {0} en la carpeta", "Afficher {0} dans le dossier", "{0} im Ordner anzeigen"],
  ["Remove {0}", "Убрать {0}", "Прибрати {0}", "Quitar {0}", "Retirer {0}", "{0} entfernen"],
  ["Play", "Слушать", "Слухати", "Reproducir", "Lire", "Abspielen"],
  ["Play {0}", "Слушать {0}", "Слухати {0}", "Reproducir {0}", "Lire {0}", "{0} abspielen"],
  ["Pause {0}", "Пауза: {0}", "Пауза: {0}", "Pausar {0}", "Mettre en pause {0}", "{0} pausieren"],
  ["Seek", "Перемотка", "Перемотування", "Posición", "Position", "Position"],
  ["Shuffle", "Перемешать", "Перемішати", "Aleatorio", "Aléatoire", "Zufällig"],
  ["Previous track", "Предыдущий трек", "Попередній трек", "Pista anterior", "Titre précédent", "Vorheriger Titel"],
  ["Next track", "Следующий трек", "Наступний трек", "Pista siguiente", "Titre suivant", "Nächster Titel"],
  ["Volume", "Громкость", "Гучність", "Volumen", "Volume", "Lautstärke"],
  ["Repeat: off", "Повтор: выключен", "Повтор: вимкнено", "Repetir: no", "Répétition : non", "Wiederholen: aus"],
  ["Repeat: one", "Повтор: один трек", "Повтор: один трек", "Repetir: una", "Répétition : un titre", "Wiederholen: ein Titel"],
  ["Repeat: all", "Повтор: все", "Повтор: усі", "Repetir: todas", "Répétition : tout", "Wiederholen: alle"],
  ["Screens", "Экраны", "Екрани", "Pantallas", "Écrans", "Ansichten"],
  ["Pet Neku", "Погладить Неку", "Погладити Неку", "Acariciar a Neku", "Caresser Neku", "Neku streicheln"],
  ["Click to pet · drag to move · arrow keys to move", "Нажмите, чтобы погладить · перетащите или двигайте стрелками", "Натисніть, щоб погладити · перетягніть або рухайте стрілками", "Clic para acariciar · arrastra o usa las flechas para mover", "Cliquez pour caresser · glissez ou utilisez les flèches", "Klicken zum Streicheln · ziehen oder Pfeiltasten zum Bewegen"],
  ["Neku is purring.", "Неку мурчит.", "Неку муркоче.", "Neku ronronea.", "Neku ronronne.", "Neku schnurrt."],
  ["Starting…", "Запускаюсь…", "Запускаюся…", "Iniciando…", "Démarrage…", "Startet…"],
  ["Try again", "Попробовать снова", "Спробувати ще раз", "Reintentar", "Réessayer", "Erneut versuchen"],
  ["NekuLoader could not start", "NekuLoader не смог запуститься", "NekuLoader не зміг запуститися", "NekuLoader no pudo iniciarse", "NekuLoader n’a pas pu démarrer", "NekuLoader konnte nicht starten"],
  ["Something went wrong.", "Что-то пошло не так.", "Щось пішло не так.", "Algo salió mal.", "Une erreur est survenue.", "Etwas ist schiefgelaufen."],
  ["Changes are saved automatically.", "Изменения сохраняются сами.", "Зміни зберігаються автоматично.", "Los cambios se guardan automáticamente.", "Les modifications sont enregistrées automatiquement.", "Änderungen werden automatisch gespeichert."],

  // --- formats --------------------------------------------------------------
  ["Lossless", "Без потерь", "Без втрат", "Sin pérdida", "Sans perte", "Verlustfrei"],
  ["Uncompressed", "Без сжатия", "Без стиснення", "Sin comprimir", "Non compressé", "Unkomprimiert"],
  ["Apple lossless", "Apple без потерь", "Apple без втрат", "Apple sin pérdida", "Apple sans perte", "Apple verlustfrei"],
  ["FLAC avoids another lossy encode but does not upgrade the source.", "FLAC не ухудшает звук повторным сжатием, но и не делает источник лучше.", "FLAC не погіршує звук повторним стисненням, але й не робить джерело кращим.", "FLAC evita otra compresión con pérdida, pero no mejora el original.", "FLAC évite une nouvelle compression avec perte, mais n’améliore pas la source.", "FLAC vermeidet weiteres verlustbehaftetes Kodieren, verbessert aber die Quelle nicht."],
  ["ALAC is not supported by SpotDL. Choose FLAC or M4A for this Spotify link.", "Для ссылок Spotify формат ALAC недоступен. Выберите FLAC или M4A.", "Для посилань Spotify формат ALAC недоступний. Виберіть FLAC або M4A.", "SpotDL no admite ALAC. Elige FLAC o M4A para este enlace de Spotify.", "SpotDL ne prend pas en charge ALAC. Choisissez FLAC ou M4A pour ce lien Spotify.", "SpotDL unterstützt kein ALAC. Wähle für diesen Spotify-Link FLAC oder M4A."],
  ["Choose another format", "Выберите другой формат", "Виберіть інший формат", "Elige otro formato", "Choisir un autre format", "Anderes Format wählen"],
  ["Unavailable", "Недоступно", "Недоступно", "No disponible", "Indisponible", "Nicht verfügbar"],
  ["Downloads accessible audio through yt-dlp, then converts it with FFmpeg.", "Скачивает доступный звук через yt-dlp и преобразует его с помощью FFmpeg.", "Завантажує доступний звук через yt-dlp і перетворює його за допомогою FFmpeg.", "Descarga el audio accesible con yt-dlp y lo convierte con FFmpeg.", "Télécharge l’audio accessible avec yt-dlp, puis le convertit avec FFmpeg.", "Lädt verfügbares Audio mit yt-dlp und wandelt es mit FFmpeg um."],
  ["Matches Spotify metadata to accessible audio using SpotDL, with public-catalog fallback for tracks and albums. The matched source and quality can differ from Spotify's catalog stream.", "Spotify не отдаёт звук напрямую: SpotDL ищет те же треки в доступном источнике, а для треков и альбомов есть запасной поиск по каталогу. Версия и качество могут отличаться от Spotify.", "Spotify не віддає звук напряму: SpotDL шукає ті самі треки в доступному джерелі, а для треків і альбомів є запасний пошук за каталогом. Версія та якість можуть відрізнятися від Spotify.", "SpotDL busca en una fuente accesible las canciones de Spotify; para pistas y álbumes hay una búsqueda alternativa en el catálogo público. La versión y la calidad pueden diferir de Spotify.", "SpotDL recherche les titres Spotify sur une source accessible, avec une recherche de secours dans le catalogue public pour les titres et albums. La version et la qualité peuvent différer de Spotify.", "SpotDL sucht die Spotify-Titel in einer verfügbaren Quelle; für Titel und Alben gibt es eine Ersatzsuche im öffentlichen Katalog. Version und Qualität können von Spotify abweichen."],
  ["Reads the track list from the public catalog, then matches each track by artist, title, and length to an accessible audio source and writes the catalog tags.", "Берёт список треков из открытого каталога, находит каждый трек по исполнителю, названию и длине и записывает теги из каталога.", "Бере список треків із відкритого каталогу, знаходить кожен трек за виконавцем, назвою й тривалістю та записує теги з каталогу.", "Lee la lista del catálogo público, busca cada pista por artista, título y duración y escribe las etiquetas del catálogo.", "Lit la liste du catalogue public, trouve chaque titre par artiste, titre et durée, puis écrit les tags du catalogue.", "Liest die Titelliste aus dem öffentlichen Katalog, sucht jeden Titel nach Interpret, Name und Länge und schreibt die Katalog-Tags."],
  ["This source is not supported.", "Этот источник не поддерживается.", "Це джерело не підтримується.", "Esta fuente no es compatible.", "Cette source n’est pas prise en charge.", "Diese Quelle wird nicht unterstützt."],

  // --- queue ----------------------------------------------------------------
  ["Start all", "Запустить все", "Запустити всі", "Iniciar todo", "Tout démarrer", "Alle starten"],
  ["Clear finished", "Убрать завершённые", "Прибрати завершені", "Quitar terminadas", "Retirer les terminés", "Fertige entfernen"],
  ["Remove from list", "Убрать из списка", "Прибрати зі списку", "Quitar de la lista", "Retirer de la liste", "Aus der Liste entfernen"],
  ["{0} left", "осталось {0}", "лишилося {0}", "quedan {0}", "{0} restantes", "noch {0}"],
  ["{0} failed.", "Не удалось скачать: {0}", "Не вдалося завантажити: {0}", "No se pudo descargar: {0}", "Échec du téléchargement : {0}", "Download fehlgeschlagen: {0}"],
  ["Clear history", "Очистить историю", "Очистити історію", "Borrar historial", "Effacer l’historique", "Verlauf löschen"],
  ["Click again to clear", "Нажмите ещё раз, чтобы очистить", "Натисніть ще раз, щоб очистити", "Pulsa otra vez para borrar", "Cliquez encore pour effacer", "Zum Löschen erneut klicken"],
  ["Ready to start", "Готово к запуску", "Готово до запуску", "Listo para iniciar", "Prêt à démarrer", "Startbereit"],
  ["Waiting", "Ожидание", "Очікування", "En espera", "En attente", "Wartet"],
  ["Waiting for a free slot", "Ждёт своей очереди", "Чекає своєї черги", "Esperando turno", "En attente d’une place libre", "Wartet auf freien Platz"],
  ["Waiting for the component installation", "Ждёт установки компонентов", "Чекає встановлення компонентів", "Esperando la instalación de componentes", "En attente de l’installation des composants", "Wartet auf die Installation der Komponenten"],
  ["Starting", "Запуск", "Запуск", "Iniciando", "Démarrage", "Startet"],
  ["Preparing tools", "Подготовка", "Підготовка", "Preparando", "Préparation", "Vorbereitung"],
  ["Preparing Spotify match", "Подготовка поиска по Spotify", "Підготовка пошуку за Spotify", "Preparando la búsqueda de Spotify", "Préparation de la recherche Spotify", "Spotify-Suche wird vorbereitet"],
  ["Reading catalog", "Читаю каталог", "Читаю каталог", "Leyendo el catálogo", "Lecture du catalogue", "Katalog wird gelesen"],
  ["Matching and downloading", "Поиск и скачивание", "Пошук і завантаження", "Buscando y descargando", "Recherche et téléchargement", "Suchen und herunterladen"],
  ["Downloading", "Скачивание", "Завантаження", "Descargando", "Téléchargement", "Wird heruntergeladen"],
  ["Converting and tagging", "Преобразование и теги", "Перетворення й теги", "Convirtiendo y etiquetando", "Conversion et tags", "Umwandeln und Taggen"],
  ["SpotDL failed; trying public catalog matching", "SpotDL не справился, пробую поиск по каталогу", "SpotDL не впорався, пробую пошук за каталогом", "SpotDL falló; probando el catálogo público", "Échec de SpotDL ; essai avec le catalogue public", "SpotDL fehlgeschlagen; Suche über den öffentlichen Katalog"],
  ["Track {0} of {1}: {2}", "Трек {0} из {1}: {2}", "Трек {0} з {1}: {2}", "Pista {0} de {1}: {2}", "Titre {0} sur {1} : {2}", "Titel {0} von {1}: {2}"],
  ["Track {0} of {1}", "Трек {0} из {1}", "Трек {0} з {1}", "Pista {0} de {1}", "Titre {0} sur {1}", "Titel {0} von {1}"],
  ["Complete · {0} unavailable", "Готово · недоступно: {0}", "Готово · недоступно: {0}", "Listo · no disponibles: {0}", "Terminé · indisponibles : {0}", "Fertig · nicht verfügbar: {0}"],
  ["Complete · {0} not found", "Готово · не найдено: {0}", "Готово · не знайдено: {0}", "Listo · no encontradas: {0}", "Terminé · introuvables : {0}", "Fertig · nicht gefunden: {0}"],
  ["Complete", "Готово", "Готово", "Listo", "Terminé", "Fertig"],
  ["Paused", "Пауза", "Пауза", "En pausa", "En pause", "Pausiert"],
  ["Cancelled", "Отменено", "Скасовано", "Cancelado", "Annulé", "Abgebrochen"],
  ["Failed", "Ошибка", "Помилка", "Error", "Échec", "Fehlgeschlagen"],
  ["Interrupted — ready to resume", "Прервано — можно продолжить", "Перервано — можна продовжити", "Interrumpido: se puede reanudar", "Interrompu — prêt à reprendre", "Unterbrochen – kann fortgesetzt werden"],
  ["Cancel this download before removing it", "Сначала отмените эту загрузку", "Спочатку скасуйте це завантаження", "Cancela la descarga antes de quitarla", "Annulez ce téléchargement avant de le retirer", "Brich diesen Download zuerst ab"],
  ["This job is already complete", "Эта загрузка уже завершена", "Це завантаження вже завершено", "Esta descarga ya terminó", "Ce téléchargement est déjà terminé", "Dieser Download ist bereits fertig"],

  // --- components -----------------------------------------------------------
  ["Downloader components are missing.", "Нужно один раз установить компоненты для скачивания.", "Потрібно один раз установити компоненти для завантаження.", "Faltan los componentes de descarga.", "Les composants de téléchargement sont manquants.", "Die Download-Komponenten fehlen."],
  ["Downloads need a few helper programs (about 320 MB). Install them once and you are ready.", "Для скачивания нужны вспомогательные программы (около 320 МБ). Установите их один раз — и всё готово.", "Для завантаження потрібні допоміжні програми (близько 320 МБ). Установіть їх один раз — і все готово.", "Para descargar se necesitan unos programas auxiliares (unos 320 MB). Se instalan una sola vez.", "Le téléchargement nécessite quelques programmes auxiliaires (environ 320 Mo), à installer une seule fois.", "Zum Herunterladen sind Hilfsprogramme nötig (etwa 320 MB). Einmal installieren genügt."],
  ["Installing components: {0}", "Установка компонентов: {0}", "Установлення компонентів: {0}", "Instalando componentes: {0}", "Installation des composants : {0}", "Komponenten werden installiert: {0}"],
  ["{0} · {1} of {2}", "{0} · {1} из {2}", "{0} · {1} з {2}", "{0} · {1} de {2}", "{0} · {1} sur {2}", "{0} · {1} von {2}"],
  ["checking", "проверка", "перевірка", "comprobando", "vérification", "wird geprüft"],
  ["Ready", "Готово", "Готово", "Listo", "Prêt", "Bereit"],
  ["Required component is missing", "Не установлен, нужен для работы", "Не встановлено, потрібен для роботи", "Falta un componente necesario", "Composant requis manquant", "Erforderliche Komponente fehlt"],
  ["Optional component is not installed", "Не установлен, необязательный", "Не встановлено, необов’язковий", "Componente opcional no instalado", "Composant facultatif non installé", "Optionale Komponente nicht installiert"],
  ["Component was found but failed its health check", "Найден, но не прошёл проверку", "Знайдено, але не пройшов перевірку", "Se encontró, pero no superó la comprobación", "Trouvé, mais la vérification a échoué", "Gefunden, aber die Prüfung ist fehlgeschlagen"],
  ["Deno or Node is recommended for reliable YouTube extraction", "Нужен Deno или Node, чтобы YouTube работал надёжно", "Потрібен Deno або Node, щоб YouTube працював надійно", "Se recomienda Deno o Node para YouTube", "Deno ou Node est recommandé pour YouTube", "Deno oder Node wird für YouTube empfohlen"],
  ["Optional SpotDL update was skipped: {0}", "SpotDL не обновлён: {0}", "SpotDL не оновлено: {0}", "Se omitió la actualización de SpotDL: {0}", "Mise à jour de SpotDL ignorée : {0}", "SpotDL-Aktualisierung übersprungen: {0}"],
  ["Recommended runtime update was skipped: {0}", "Deno не обновлён: {0}", "Deno не оновлено: {0}", "Se omitió la actualización de Deno: {0}", "Mise à jour de Deno ignorée : {0}", "Deno-Aktualisierung übersprungen: {0}"],
  ["JavaScript runtime", "Среда JavaScript", "Середовище JavaScript", "Entorno JavaScript", "Environnement JavaScript", "JavaScript-Laufzeit"],
  ["Installed components failed verification: {0}", "Установленные компоненты не прошли проверку: {0}", "Установлені компоненти не пройшли перевірку: {0}", "Los componentes instalados no superaron la verificación: {0}", "La vérification des composants a échoué : {0}", "Installierte Komponenten haben die Prüfung nicht bestanden: {0}"],
  ["Pause active downloads before updating components", "Сначала приостановите загрузки", "Спочатку призупиніть завантаження", "Pausa las descargas antes de actualizar los componentes", "Mettez les téléchargements en pause avant la mise à jour", "Pausiere zuerst die laufenden Downloads"],
  ["Components are already being installed", "Компоненты уже устанавливаются", "Компоненти вже встановлюються", "Los componentes ya se están instalando", "Les composants sont déjà en cours d’installation", "Komponenten werden bereits installiert"],
  ["Could not download {0}: {1}", "Не удалось скачать {0}: {1}", "Не вдалося завантажити {0}: {1}", "No se pudo descargar {0}: {1}", "Impossible de télécharger {0} : {1}", "{0} konnte nicht geladen werden: {1}"],
  ["Download of {0} was interrupted: {1}", "Скачивание {0} прервалось: {1}", "Завантаження {0} перервалося: {1}", "La descarga de {0} se interrumpió: {1}", "Le téléchargement de {0} a été interrompu : {1}", "Download von {0} wurde unterbrochen: {1}"],
  ["Could not query the {0} release: {1}", "Не удалось связаться с GitHub ({0}): {1}", "Не вдалося зв’язатися з GitHub ({0}): {1}", "No se pudo consultar GitHub ({0}): {1}", "Impossible d’interroger GitHub ({0}) : {1}", "GitHub nicht erreichbar ({0}): {1}"],
  ["GitHub returned HTTP {0} while querying the {1} release", "GitHub ответил ошибкой HTTP {0} ({1}). Попробуйте позже.", "GitHub відповів помилкою HTTP {0} ({1}). Спробуйте пізніше.", "GitHub respondió HTTP {0} ({1}). Inténtalo más tarde.", "GitHub a répondu HTTP {0} ({1}). Réessayez plus tard.", "GitHub antwortete mit HTTP {0} ({1}). Versuche es später."],

  // --- links ----------------------------------------------------------------
  ["Enter a complete http or https link", "Вставьте полную ссылку, начиная с https://", "Вставте повне посилання, починаючи з https://", "Introduce un enlace completo con http o https", "Saisissez un lien http ou https complet", "Gib einen vollständigen http- oder https-Link ein"],
  ["Only http and https links are supported", "Поддерживаются только ссылки http и https", "Підтримуються лише посилання http і https", "Solo se admiten enlaces http y https", "Seuls les liens http et https sont pris en charge", "Nur http- und https-Links werden unterstützt"],
  ["Links with embedded usernames or passwords are not allowed", "Ссылки с логином или паролем внутри не принимаются", "Посилання з логіном або паролем усередині не приймаються", "No se permiten enlaces con usuario o contraseña", "Les liens contenant un identifiant ou un mot de passe sont refusés", "Links mit Benutzername oder Passwort sind nicht erlaubt"],
  ["This link does not contain a valid host", "В ссылке нет адреса сайта", "У посиланні немає адреси сайту", "El enlace no contiene un sitio válido", "Ce lien ne contient pas d’adresse valide", "Dieser Link enthält keine gültige Adresse"],
  ["Local and private-network links are not allowed", "Ссылки на домашнюю сеть не принимаются", "Посилання на домашню мережу не приймаються", "No se permiten enlaces de red local", "Les liens du réseau local sont refusés", "Links ins lokale Netz sind nicht erlaubt"],
  ["This source is not supported yet", "Этот источник пока не поддерживается", "Це джерело поки не підтримується", "Esta fuente aún no es compatible", "Cette source n’est pas encore prise en charge", "Diese Quelle wird noch nicht unterstützt"],
  ["Could not expand the short link: {0}", "Не удалось раскрыть короткую ссылку: {0}", "Не вдалося розкрити коротке посилання: {0}", "No se pudo expandir el enlace corto: {0}", "Impossible de développer le lien court : {0}", "Kurzlink konnte nicht aufgelöst werden: {0}"],
  ["This share link could not be expanded. Open it in a browser and copy the full link instead.", "Короткая ссылка не открылась. Откройте её в браузере и скопируйте полную ссылку.", "Коротке посилання не відкрилося. Відкрийте його в браузері й скопіюйте повне посилання.", "No se pudo expandir el enlace. Ábrelo en el navegador y copia el enlace completo.", "Ce lien n’a pas pu être développé. Ouvrez-le dans un navigateur et copiez le lien complet.", "Dieser Link konnte nicht aufgelöst werden. Öffne ihn im Browser und kopiere den vollständigen Link."],
  ["yt-dlp and FFmpeg are required. Open Settings → Components to finish setup.", "Нужны yt-dlp и FFmpeg. Установите их: Настройки → Компоненты.", "Потрібні yt-dlp і FFmpeg. Установіть їх: Налаштування → Компоненти.", "Se necesitan yt-dlp y FFmpeg. Abre Ajustes → Componentes.", "yt-dlp et FFmpeg sont nécessaires. Ouvrez Réglages → Composants.", "yt-dlp und FFmpeg werden benötigt. Öffne Einstellungen → Komponenten."],
  ["yt-dlp is not installed yet. Open Settings → Components to finish setup.", "yt-dlp ещё не установлен: Настройки → Компоненты.", "yt-dlp ще не встановлено: Налаштування → Компоненти.", "yt-dlp aún no está instalado. Abre Ajustes → Componentes.", "yt-dlp n’est pas encore installé. Ouvrez Réglages → Composants.", "yt-dlp ist noch nicht installiert. Öffne Einstellungen → Komponenten."],
  ["yt-dlp is missing. Open Settings → Components.", "Нет yt-dlp: Настройки → Компоненты.", "Немає yt-dlp: Налаштування → Компоненти.", "Falta yt-dlp. Abre Ajustes → Componentes.", "yt-dlp est manquant. Ouvrez Réglages → Composants.", "yt-dlp fehlt. Öffne Einstellungen → Komponenten."],
  ["FFmpeg is missing. Open Settings → Components.", "Нет FFmpeg: Настройки → Компоненты.", "Немає FFmpeg: Налаштування → Компоненти.", "Falta FFmpeg. Abre Ajustes → Componentes.", "FFmpeg est manquant. Ouvrez Réglages → Composants.", "FFmpeg fehlt. Öffne Einstellungen → Komponenten."],
  ["FFmpeg is required for Spotify downloads. Open Settings → Components to finish setup.", "Для Spotify нужен FFmpeg: Настройки → Компоненты.", "Для Spotify потрібен FFmpeg: Налаштування → Компоненти.", "Spotify necesita FFmpeg. Abre Ajustes → Componentes.", "Spotify nécessite FFmpeg. Ouvrez Réglages → Composants.", "Für Spotify wird FFmpeg benötigt. Öffne Einstellungen → Komponenten."],
  ["SpotDL will match the Spotify metadata to an audio source when the job starts.", "SpotDL найдёт источник звука, когда начнётся загрузка.", "SpotDL знайде джерело звуку, коли почнеться завантаження.", "SpotDL buscará una fuente de audio al iniciar la descarga.", "SpotDL cherchera une source audio au démarrage du téléchargement.", "SpotDL sucht beim Start des Downloads eine Audioquelle."],
  ["Ready to resolve when queued", "Подробности появятся при загрузке", "Подробиці з’являться під час завантаження", "Los detalles aparecerán al descargar", "Les détails apparaîtront au téléchargement", "Details erscheinen beim Download"],
  ["{0} does not serve downloadable audio. Each track is matched by artist, title, and length to an accessible source; quality depends on that source.", "{0} не отдаёт звук напрямую. Каждый трек ищется по исполнителю, названию и длине в доступном источнике; качество зависит от него.", "{0} не віддає звук напряму. Кожен трек шукається за виконавцем, назвою й тривалістю в доступному джерелі; якість залежить від нього.", "{0} no ofrece audio descargable. Cada pista se busca por artista, título y duración en una fuente accesible; la calidad depende de ella.", "{0} ne fournit pas d’audio téléchargeable. Chaque titre est recherché par artiste, titre et durée sur une source accessible ; la qualité en dépend.", "{0} bietet kein herunterladbares Audio. Jeder Titel wird nach Interpret, Name und Länge in einer verfügbaren Quelle gesucht; die Qualität hängt davon ab."],
  ["Metadata inspection timed out after 45 seconds", "Источник не ответил за 45 секунд", "Джерело не відповіло за 45 секунд", "La fuente no respondió en 45 segundos", "La source n’a pas répondu en 45 secondes", "Die Quelle hat 45 Sekunden nicht geantwortet"],
  ["The catalog could not be reached: {0}", "Каталог недоступен: {0}", "Каталог недоступний: {0}", "No se pudo acceder al catálogo: {0}", "Catalogue inaccessible : {0}", "Katalog nicht erreichbar: {0}"],
  ["The catalog returned no tracks for this link", "По этой ссылке в каталоге нет треков", "За цим посиланням у каталозі немає треків", "El catálogo no devolvió pistas para este enlace", "Le catalogue ne contient aucun titre pour ce lien", "Der Katalog enthält keine Titel zu diesem Link"],
  ["Apple Music playlists are not available through Apple's public catalog. Use album or song links.", "Плейлисты Apple Music в открытом каталоге недоступны. Используйте ссылку на альбом или трек.", "Плейлисти Apple Music у відкритому каталозі недоступні. Скористайтеся посиланням на альбом або трек.", "Las listas de Apple Music no están en el catálogo público. Usa enlaces de álbum o canción.", "Les playlists Apple Music ne sont pas dans le catalogue public. Utilisez un lien d’album ou de titre.", "Apple-Music-Playlists sind im öffentlichen Katalog nicht verfügbar. Verwende Album- oder Titellinks."],
  ["Spotify playlist fallback cannot verify the complete track list. Use SpotDL or a direct-source playlist link.", "Для плейлистов Spotify нужен SpotDL: Настройки → Компоненты.", "Для плейлистів Spotify потрібен SpotDL: Налаштування → Компоненти.", "Las listas de Spotify necesitan SpotDL: Ajustes → Componentes.", "Les playlists Spotify nécessitent SpotDL : Réglages → Composants.", "Spotify-Playlists benötigen SpotDL: Einstellungen → Komponenten."],

  // --- download errors ------------------------------------------------------
  ["YouTube asked for a sign-in check. In Settings → General, choose a browser to read cookies from (Firefox is the most reliable) or a cookies.txt file, then retry.", "YouTube просит подтвердить вход. В разделе Настройки → Основные выберите браузер для cookies (надёжнее всего Firefox) или файл cookies.txt и повторите.", "YouTube просить підтвердити вхід. У розділі Налаштування → Основні виберіть браузер для cookies (найнадійніше Firefox) або файл cookies.txt і повторіть.", "YouTube pidió iniciar sesión. En Ajustes → General elige un navegador para las cookies (Firefox es el más fiable) o un archivo cookies.txt y reintenta.", "YouTube demande une connexion. Dans Réglages → Général, choisissez un navigateur pour les cookies (Firefox est le plus fiable) ou un fichier cookies.txt, puis réessayez.", "YouTube verlangt eine Anmeldung. Wähle unter Einstellungen → Allgemein einen Browser für Cookies (am zuverlässigsten Firefox) oder eine cookies.txt und versuche es erneut."],
  ["The source is rate-limiting this connection (HTTP 429). Wait a few minutes or lower parallel downloads, then retry.", "Источник ограничил частоту запросов (HTTP 429). Подождите несколько минут или уменьшите число одновременных загрузок.", "Джерело обмежило частоту запитів (HTTP 429). Зачекайте кілька хвилин або зменште кількість одночасних завантажень.", "La fuente limita la conexión (HTTP 429). Espera unos minutos o reduce las descargas simultáneas.", "La source limite les requêtes (HTTP 429). Patientez quelques minutes ou réduisez les téléchargements simultanés.", "Die Quelle begrenzt die Anfragen (HTTP 429). Warte einige Minuten oder verringere parallele Downloads."],
  ["The source refused the download (HTTP 403). Update components in Settings → Components, then retry.", "Источник отказал в загрузке (HTTP 403). Обновите компоненты (Настройки → Компоненты) и повторите.", "Джерело відмовило в завантаженні (HTTP 403). Оновіть компоненти (Налаштування → Компоненти) і повторіть.", "La fuente rechazó la descarga (HTTP 403). Actualiza los componentes en Ajustes → Componentes y reintenta.", "La source a refusé le téléchargement (HTTP 403). Mettez à jour les composants dans Réglages → Composants, puis réessayez.", "Die Quelle hat den Download verweigert (HTTP 403). Aktualisiere die Komponenten unter Einstellungen → Komponenten."],
  ["This item is private.", "Это закрытая запись.", "Це закритий запис.", "Este contenido es privado.", "Cet élément est privé.", "Dieser Inhalt ist privat."],
  ["This item is not available in your region.", "Запись недоступна в вашем регионе.", "Запис недоступний у вашому регіоні.", "Este contenido no está disponible en tu región.", "Cet élément n’est pas disponible dans votre région.", "Dieser Inhalt ist in deiner Region nicht verfügbar."],
  ["This item is unavailable or was removed by the uploader.", "Запись недоступна или удалена автором.", "Запис недоступний або видалений автором.", "Este contenido no está disponible o fue eliminado.", "Cet élément est indisponible ou a été supprimé.", "Dieser Inhalt ist nicht verfügbar oder wurde gelöscht."],
  ["The browser's cookie database is locked or encrypted. Close the browser, or use Firefox or a cookies.txt file instead.", "Файл cookies браузера занят или зашифрован. Закройте браузер, выберите Firefox или файл cookies.txt.", "Файл cookies браузера зайнятий або зашифрований. Закрийте браузер, виберіть Firefox або файл cookies.txt.", "Las cookies del navegador están bloqueadas o cifradas. Cierra el navegador o usa Firefox o cookies.txt.", "Les cookies du navigateur sont verrouillés ou chiffrés. Fermez le navigateur, ou utilisez Firefox ou un fichier cookies.txt.", "Die Browser-Cookies sind gesperrt oder verschlüsselt. Schließe den Browser oder nutze Firefox bzw. eine cookies.txt."],
  ["No matching audio was found for any track in this link", "Для треков по этой ссылке не нашлось подходящего звука", "Для треків за цим посиланням не знайшлося відповідного звуку", "No se encontró audio para ninguna pista de este enlace", "Aucun audio correspondant n’a été trouvé pour ce lien", "Zu diesem Link wurde kein passendes Audio gefunden"],
  ["The downloader exited unexpectedly", "Загрузчик неожиданно завершился", "Завантажувач несподівано завершився", "El descargador se cerró inesperadamente", "Le téléchargeur s’est arrêté de façon inattendue", "Der Downloader wurde unerwartet beendet"],
  ["Cannot create output folder: {0}", "Не удалось создать папку для музыки: {0}", "Не вдалося створити теку для музики: {0}", "No se pudo crear la carpeta de destino: {0}", "Impossible de créer le dossier de sortie : {0}", "Zielordner konnte nicht erstellt werden: {0}"],
  ["Cannot create a working folder in the output folder: {0}", "Нет доступа к папке для музыки: {0}", "Немає доступу до теки для музики: {0}", "No se puede escribir en la carpeta de destino: {0}", "Impossible d’écrire dans le dossier de sortie : {0}", "Kein Schreibzugriff auf den Zielordner: {0}"],
  ["Could not start {0}: {1}", "Не удалось запустить {0}: {1}", "Не вдалося запустити {0}: {1}", "No se pudo iniciar {0}: {1}", "Impossible de démarrer {0} : {1}", "{0} konnte nicht gestartet werden: {1}"],

  ["Found", "Найдено", "Знайдено", "Encontrado", "Trouvé", "Gefunden"],
  ["Retrying", "Повторяю попытку", "Повторюю спробу", "Reintentando", "Nouvelle tentative", "Neuer Versuch"],
  ["Unknown artist", "Неизвестный исполнитель", "Невідомий виконавець", "Artista desconocido", "Artiste inconnu", "Unbekannter Künstler"],
  ["Untitled media", "Без названия", "Без назви", "Sin título", "Sans titre", "Ohne Titel"],
  ["SHA-256 verification failed for {0}", "Файл {0} повреждён при скачивании. Попробуйте снова.", "Файл {0} пошкоджено під час завантаження. Спробуйте ще раз.", "El archivo {0} se dañó al descargarse. Inténtalo de nuevo.", "Le fichier {0} a été endommagé pendant le téléchargement. Réessayez.", "Die Datei {0} wurde beim Herunterladen beschädigt. Versuche es erneut."],
  ["{0} timed out during its health check", "{0} не запустился вовремя. Возможно, мешает антивирус.", "{0} не запустився вчасно. Можливо, заважає антивірус.", "{0} no arrancó a tiempo. Quizá lo bloquea el antivirus.", "{0} n’a pas démarré à temps. L’antivirus le bloque peut-être.", "{0} ist nicht rechtzeitig gestartet. Vielleicht blockiert es der Virenschutz."],
  ["{0} failed its health check with status {1}", "{0} не запускается ({1})", "{0} не запускається ({1})", "{0} no arranca ({1})", "{0} ne démarre pas ({1})", "{0} startet nicht ({1})"],
  ["Upstream returned HTTP {0} while downloading {1}", "Сервер ответил HTTP {0} при скачивании {1}", "Сервер відповів HTTP {0} під час завантаження {1}", "El servidor respondió HTTP {0} al descargar {1}", "Le serveur a répondu HTTP {0} en téléchargeant {1}", "Der Server antwortete mit HTTP {0} beim Herunterladen von {1}"],
  ["Could not stage {0}: {1}", "Не удалось сохранить {0}: {1}", "Не вдалося зберегти {0}: {1}", "No se pudo guardar {0}: {1}", "Impossible d’enregistrer {0} : {1}", "{0} konnte nicht gespeichert werden: {1}"],
  ["Could not save {0}: {1}", "Не удалось сохранить {0}: {1}", "Не вдалося зберегти {0}: {1}", "No se pudo guardar {0}: {1}", "Impossible d’enregistrer {0} : {1}", "{0} konnte nicht gespeichert werden: {1}"],
  ["{0} of {1} files could not be copied", "Не скопировано файлов: {0} из {1}", "Не скопійовано файлів: {0} з {1}", "Archivos sin copiar: {0} de {1}", "Fichiers non copiés : {0} sur {1}", "Nicht kopierte Dateien: {0} von {1}"],
  ["No internet connection, or the site is not responding.", "Нет интернета или сайт не отвечает.", "Немає інтернету або сайт не відповідає.", "No hay conexión a internet o el sitio no responde.", "Pas de connexion internet, ou le site ne répond pas.", "Keine Internetverbindung, oder die Seite antwortet nicht."],
  ["The cookies.txt file chosen in Settings could not be read: {0}", "Не удалось прочитать файл cookies.txt из настроек: {0}", "Не вдалося прочитати файл cookies.txt з налаштувань: {0}", "No se pudo leer el archivo cookies.txt de los ajustes: {0}", "Impossible de lire le fichier cookies.txt des réglages : {0}", "Die in den Einstellungen gewählte cookies.txt konnte nicht gelesen werden: {0}"],
  ["Spotify metadata could not be reached: {0}", "Spotify не отвечает: {0}", "Spotify не відповідає: {0}", "Spotify no responde: {0}", "Spotify ne répond pas : {0}", "Spotify antwortet nicht: {0}"],
  ["Spotify metadata is unavailable: {0}", "Spotify не отдал данные: {0}", "Spotify не віддав дані: {0}", "Spotify no entregó los datos: {0}", "Spotify n’a pas fourni les données : {0}", "Spotify hat keine Daten geliefert: {0}"],
  ["The catalog answered HTTP {0}", "Каталог ответил ошибкой HTTP {0}", "Каталог відповів помилкою HTTP {0}", "El catálogo respondió HTTP {0}", "Le catalogue a répondu HTTP {0}", "Der Katalog antwortete mit HTTP {0}"],
  ["The catalog refused the request: {0}", "Каталог отклонил запрос: {0}", "Каталог відхилив запит: {0}", "El catálogo rechazó la solicitud: {0}", "Le catalogue a refusé la requête : {0}", "Der Katalog hat die Anfrage abgelehnt: {0}"],
  ["The downloader did not say where it saved the track", "Загрузчик не сообщил, куда сохранил трек", "Завантажувач не повідомив, куди зберіг трек", "El descargador no indicó dónde guardó la canción", "Le téléchargeur n’a pas indiqué où il a enregistré le titre", "Der Downloader hat nicht gemeldet, wo der Titel liegt"],
  ["Use a Deezer track, album, or playlist link", "Нужна ссылка Deezer на трек, альбом или плейлист", "Потрібне посилання Deezer на трек, альбом або плейлист", "Usa un enlace de Deezer a una canción, un álbum o una lista", "Utilisez un lien Deezer vers un titre, un album ou une playlist", "Verwende einen Deezer-Link zu einem Titel, Album oder einer Playlist"],
  ["Use an Apple Music song or album link", "Нужна ссылка Apple Music на трек или альбом", "Потрібне посилання Apple Music на трек або альбом", "Usa un enlace de Apple Music a una canción o un álbum", "Utilisez un lien Apple Music vers un titre ou un album", "Verwende einen Apple-Music-Link zu einem Titel oder Album"],
  ["Could not activate {0}: {1}", "Не удалось установить {0}: {1}", "Не вдалося встановити {0}: {1}", "No se pudo instalar {0}: {1}", "Impossible d’installer {0} : {1}", "{0} konnte nicht installiert werden: {1}"],
  ["The phone's storage is not available yet. Unlock the phone and keep the screen on, then retry. ({0})", "Память телефона пока недоступна. Разблокируйте телефон, не гасите экран и повторите. ({0})", "Пам’ять телефону поки недоступна. Розблокуйте телефон, не гасіть екран і повторіть. ({0})", "El almacenamiento del teléfono aún no está disponible. Desbloquéalo, deja la pantalla encendida y reintenta. ({0})", "La mémoire du téléphone n’est pas encore accessible. Déverrouillez-le, gardez l’écran allumé et réessayez. ({0})", "Der Speicher des Handys ist noch nicht verfügbar. Entsperre es, lass den Bildschirm an und versuche es erneut. ({0})"],

  // --- player, library and devices --------------------------------------------
  ["That track could not be played.", "Не удалось воспроизвести этот трек.", "Не вдалося відтворити цей трек.", "No se pudo reproducir esta pista.", "Ce titre n’a pas pu être lu.", "Dieser Titel konnte nicht abgespielt werden."],
  ["That track is no longer on disk", "Этого файла больше нет на диске", "Цього файлу більше немає на диску", "Esa pista ya no está en el disco", "Ce titre n’est plus sur le disque", "Dieser Titel ist nicht mehr vorhanden"],
  ["That file is outside your music folders", "Файл находится вне папок с музыкой", "Файл розташований поза теками з музикою", "El archivo está fuera de tus carpetas de música", "Ce fichier est en dehors de vos dossiers de musique", "Die Datei liegt außerhalb deiner Musikordner"],
  ["The music folder {0} is not available. Connect the drive, or choose another folder in Settings.", "Папка {0} недоступна. Подключите диск или выберите другую папку в настройках.", "Тека {0} недоступна. Під’єднайте диск або виберіть іншу теку в налаштуваннях.", "La carpeta {0} no está disponible. Conecta la unidad o elige otra en Ajustes.", "Le dossier {0} n’est pas disponible. Connectez le disque ou choisissez-en un autre dans les réglages.", "Der Ordner {0} ist nicht verfügbar. Schließe das Laufwerk an oder wähle in den Einstellungen einen anderen."],
  ["No local network connection was found. Connect this computer to Wi-Fi or Ethernet.", "Компьютер не подключён к сети. Подключите Wi-Fi или кабель.", "Комп’ютер не під’єднано до мережі. Під’єднайте Wi-Fi або кабель.", "No hay red local. Conecta el equipo a Wi-Fi o Ethernet.", "Aucun réseau local. Connectez l’ordinateur au Wi-Fi ou à Ethernet.", "Kein lokales Netzwerk gefunden. Verbinde den Computer mit WLAN oder Ethernet."],
  ["ADB was not found. Install Android Platform Tools (or Android Studio) and reconnect the phone.", "Не найден ADB. Установите Android Platform Tools и подключите телефон снова. Без кабеля удобнее вкладка Wi‑Fi.", "Не знайдено ADB. Установіть Android Platform Tools і під’єднайте телефон знову. Без кабелю зручніша вкладка Wi‑Fi.", "No se encontró ADB. Instala Android Platform Tools y vuelve a conectar el teléfono.", "ADB est introuvable. Installez Android Platform Tools et reconnectez le téléphone.", "ADB wurde nicht gefunden. Installiere die Android Platform Tools und verbinde das Handy erneut."],

  // --- app ------------------------------------------------------------------
  ["Settings and history imported from NekuLoader 3.1.", "Настройки и история перенесены из NekuLoader 3.1.", "Налаштування та історію перенесено з NekuLoader 3.1.", "Ajustes e historial importados de NekuLoader 3.1.", "Réglages et historique importés de NekuLoader 3.1.", "Einstellungen und Verlauf aus NekuLoader 3.1 übernommen."],
  ["NekuLoader {0} is available: Settings → About.", "Вышла версия NekuLoader {0}: Настройки → О программе.", "Вийшла версія NekuLoader {0}: Налаштування → Про програму.", "NekuLoader {0} está disponible: Ajustes → Acerca de.", "NekuLoader {0} est disponible : Réglages → À propos.", "NekuLoader {0} ist verfügbar: Einstellungen → Über."],
  ["Download NekuLoader {0}", "Скачать NekuLoader {0}", "Завантажити NekuLoader {0}", "Descargar NekuLoader {0}", "Télécharger NekuLoader {0}", "NekuLoader {0} herunterladen"],
  ["Check for updates", "Проверить обновления", "Перевірити оновлення", "Buscar actualizaciones", "Rechercher des mises à jour", "Nach Updates suchen"],
  ["You have the latest version.", "У вас последняя версия.", "У вас остання версія.", "Tienes la última versión.", "Vous avez la dernière version.", "Du hast die neueste Version."],
  ["Could not check for updates.", "Не удалось проверить обновления.", "Не вдалося перевірити оновлення.", "No se pudieron buscar actualizaciones.", "Impossible de rechercher des mises à jour.", "Updates konnten nicht geprüft werden."],
];

const named: Record<string, Row> = {
  "status.queued": ["queued", "в очереди", "у черзі", "en cola", "en file", "in Warteschlange"],
  "status.preparing": ["preparing", "подготовка", "підготовка", "preparando", "préparation", "Vorbereitung"],
  "status.downloading": ["downloading", "скачивается", "завантажується", "descargando", "téléchargement", "lädt"],
  "status.converting": ["converting", "преобразуется", "перетворюється", "convirtiendo", "conversion", "wandelt um"],
  "status.completed": ["completed", "готово", "готово", "completado", "terminé", "fertig"],
  "status.paused": ["paused", "пауза", "пауза", "en pausa", "en pause", "pausiert"],
  "status.cancelled": ["cancelled", "отменено", "скасовано", "cancelado", "annulé", "abgebrochen"],
  "status.failed": ["failed", "ошибка", "помилка", "error", "échec", "fehlgeschlagen"],
  "status.interrupted": ["interrupted", "прервано", "перервано", "interrumpido", "interrompu", "unterbrochen"],
};

const ORDER: Language[] = ["English", "Русский", "Українська", "Español", "Français", "Deutsch"];

export const messages = Object.fromEntries(
  ORDER.map((language, column) => [
    language,
    Object.fromEntries([
      ...rows.map((row) => [row[0], row[column]]),
      ...Object.entries(named).map(([key, row]) => [key, row[column]]),
    ]),
  ]),
) as Record<Language, Record<string, string>>;

const escape = (text: string) => text.replace(/[.*+?^${}()|[\]\\]/g, "\\$&");

/**
 * Patterns the interface fills in itself. It always has the values at hand, so
 * recognising them in finished text would only catch names such as "Play Hard".
 */
const INTERFACE_ONLY = new Set<string>(
  [
    "Tracks: {0}",
    "Log (lines: {0})",
    "Ready: {0}",
    "Pause the active downloads first ({0}).",
    "{0} degrees",
    "{0} of {1}",
    "Show {0} in folder",
    "Remove {0}",
    "Play {0}",
    "Pause {0}",
    "{0} left",
    "{0} failed.",
    "Installing components: {0}",
    "{0} · {1} of {2}",
    "Download NekuLoader {0}"
  ],
);

/** Longer patterns first, so "Track {0} of {1}: {2}" wins over its prefix. */
const templates = rows
  .map(([en]) => en)
  .filter((en) => !INTERFACE_ONLY.has(en))
  // A text that is only placeholders would match almost anything.
  .filter((en) => /\{\d\}/.test(en) && /[A-Za-z]{4}/.test(en.replace(/\{\d\}/g, "")))
  .sort((left, right) => right.length - left.length)
  .map((key) => ({
    key,
    pattern: new RegExp(`^${escape(key).replace(/\\\{\d\\\}/g, "([\\s\\S]+?)")}$`),
  }));

/** Finds the template a finished English text was made from. */
export function matchTemplate(text: string): { key: string; values: string[] } | undefined {
  for (const { key, pattern } of templates) {
    const match = pattern.exec(text);
    if (match) return { key, values: match.slice(1) };
  }
  return undefined;
}

export function fill(template: string, values: Array<string | number>): string {
  return template.replace(/\{(\d)\}/g, (placeholder, index) => String(values[Number(index)] ?? placeholder));
}
