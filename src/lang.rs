//! Testi dell'interfaccia. Per aggiungere una lingua: una riga in `LANGS` e una colonna in `TEXT`, nello stesso ordine di `K`.
use std::cell::Cell;

/// Codice (anche per i caratteri giusti in cinese e giapponese) e nome mostrato.
pub const LANGS: [(&str, &str); 12] = [
    ("en", "English"), ("it", "Italiano"), ("fr", "Français"), ("de", "Deutsch"), ("es", "Español"), ("pt", "Português"),
    ("nl", "Nederlands"), ("pl", "Polski"), ("tr", "Türkçe"), ("ru", "Русский"), ("ja", "日本語"), ("zh-CN", "简体中文"),
];

#[derive(Clone, Copy)]
pub enum K {
    Show, GpuT, GpuU, Vram, CpuT, CpuU, MinMax, Position, Drag, Size, Clear, Average, Theme, Blocks, Capsule, Row, Colors, Background,
    Presets, _P1, _P2, _P3, _P4, _P5, _P6, _P7, _P8, _P9, _P10, _P11, _P12, _P13, _P14,
    Expand, Hide, Panel, Press, InUse, Shift, Live, Last, NoGames, PlayHint, AvgFps, AvgPower, Low, Start, Frame, Of,
    OnlyGame, Startup, Admin, Driver, MenuTheme, MenuExpand, MenuHide, Quit, StartupError, Clock,
    TabLook, TabAlerts, TabMore, TabHistory, Rhythm, GameColors, AlertsOn, Ram, Stutter, Loss, GpuHot, CpuHot, VramFull, RamFull, Lost,
    Sound, SoundMin, SoundSec, SoundEnd, Volume, Timer, Alarm, Go, Pause, Resume, Reset, Arm, Disarm, TimeUp,
    Card, Copy, Copied, Close, Before, Duration, Brake, Cap, HeldGpu, HeldCpu, HeldCap, Date, Game, Profile, Forget, Keys,
}
const N: usize = K::Keys as usize + 1;

static TEXT: [[&str; N]; 12] = [
    ["Show in game", "GPU temperature", "GPU usage", "Video memory", "CPU temperature", "CPU usage", "Min and max", "Position", "Or drag the HUD", "Size", "Transparency", "Average over", "Theme", "Blocks", "Capsule", "Blocks in a row", "Colors", "Background",
     "Original", "Sunset", "Ice", "Night", "Grays", "Aqua", "Amber", "Pink", "Mixed", "White", "Station", "Airport", "Platform", "Ivory", "Orange",
     "Expand", "Hide", "Panel", "Press the keys…", "in use", "Shift", "Current session", "Last session", "No games yet", "Play for at least a minute to see your chart here.", "avg fps", "CPU+GPU, avg", "1% low", "Start", "Frame time", "of",
     "Only while gaming", "Start with Windows", "Enable FPS and CPU temperature", "Install the CPU temperature driver", "Change theme", "Expand or shrink", "Show or hide", "Quit", "Could not change the start with Windows setting.", "Clock",
     "Look", "Alerts", "More", "History", "Frame rhythm", "Game's colors", "Alerts on", "RAM", "Stutters", "Packet loss", "GPU hot", "CPU hot", "VRAM full", "RAM full", "Loss",
     "Flap sound", "Every minute, with the HUD", "Every second, with the panel", "When timer or alarm ends", "Volume", "Timer", "Alarm", "Start", "Pause", "Resume", "Reset", "Turn on", "Turn off", "Time's up",
     "Card when a game ends", "Copy image", "Copied", "Close", "Time before", "Duration", "Held by", "FPS limit", "Estimate: the GPU held you back, as it should", "Estimate: the CPU, or the game, held you back", "Estimate: the FPS limit held you back", "Date", "Game", "Look saved for", "Use the general look", "Shortcuts"],
    ["Cosa mostrare in gioco", "Temperatura GPU", "Uso GPU", "Memoria video", "Temperatura CPU", "Uso CPU", "Min e max", "Posizione", "Oppure trascina la HUD", "Dimensione", "Trasparenza", "Media su", "Tema", "Blocchi", "Capsula", "Blocchi in riga", "Colori", "Sfondo",
     "Originale", "Tramonto", "Ghiaccio", "Notte", "Grigi", "Acqua", "Ambra", "Rosa", "Misto", "Bianco", "Stazione", "Aeroporto", "Binario", "Avorio", "Arancio",
     "Espandi", "Nascondi", "Pannello", "Premi i tasti…", "già in uso", "Maiusc", "Sessione in corso", "Ultima sessione", "Ancora nessuna partita", "Gioca per almeno un minuto: qui trovi l'andamento.", "fps medi", "CPU+GPU, media", "1% bassi", "Inizio", "Fotogramma", "di",
     "Solo mentre gioco", "Avvia con Windows", "Attiva FPS e temperatura CPU", "Installa il driver per la temperatura CPU", "Cambia tema", "Espandi o riduci", "Mostra o nascondi", "Esci", "Non sono riuscito a cambiare l'avvio con Windows.", "Orologio",
     "Aspetto", "Avvisi", "Altro", "Storico", "Ritmo fotogrammi", "Colori del gioco", "Avvisi attivi", "RAM", "Scatti", "Pacchetti persi", "GPU calda", "CPU calda", "VRAM piena", "RAM piena", "Persi",
     "Suono delle palette", "Ogni minuto, con la HUD", "Ogni secondo, con il pannello", "Alla fine di timer e sveglia", "Volume", "Timer", "Sveglia", "Avvia", "Pausa", "Riprendi", "Azzera", "Attiva", "Togli", "Tempo scaduto",
     "Cartolina a fine partita", "Copia immagine", "Copiata", "Chiudi", "La volta prima", "Durata", "Freno", "Limite FPS", "Stima: ti ha frenato la GPU, com'è giusto", "Stima: ti ha frenato la CPU, o il gioco stesso", "Stima: ti ha frenato il limite di FPS", "Data", "Gioco", "Aspetto salvato per", "Usa l'aspetto generale", "Scorciatoie"],
    ["Afficher en jeu", "Température GPU", "Usage GPU", "Mémoire vidéo", "Température CPU", "Usage CPU", "Min et max", "Position", "Ou déplacez le HUD", "Taille", "Transparence", "Moyenne sur", "Thème", "Blocs", "Capsule", "Blocs en ligne", "Couleurs", "Fond",
     "Original", "Coucher", "Glace", "Nuit", "Gris", "Aqua", "Ambre", "Rose", "Mixte", "Blanc", "Gare", "Aéroport", "Quai", "Ivoire", "Orange",
     "Agrandir", "Masquer", "Panneau", "Appuyez…", "déjà pris", "Maj", "Session en cours", "Dernière session", "Aucune partie", "Jouez au moins une minute pour voir la courbe ici.", "fps moyens", "CPU+GPU, moy.", "1 % bas", "Début", "Temps d'image", "sur",
     "Seulement en jeu", "Lancer avec Windows", "Activer FPS et température CPU", "Installer le pilote de température CPU", "Changer de thème", "Agrandir ou réduire", "Afficher ou masquer", "Quitter", "Impossible de modifier le lancement avec Windows.", "Horloge",
     "Aspect", "Alertes", "Plus", "Historique", "Rythme des images", "Couleurs du jeu", "Alertes actives", "RAM", "Saccades", "Paquets perdus", "GPU chaud", "CPU chaud", "VRAM pleine", "RAM pleine", "Pertes",
     "Son des palettes", "Chaque minute, avec le HUD", "Chaque seconde, avec le panneau", "Fin du minuteur ou de l'alarme", "Volume", "Minuteur", "Alarme", "Lancer", "Pause", "Reprendre", "Effacer", "Activer", "Désactiver", "Temps écoulé",
     "Carte en fin de partie", "Copier l'image", "Copiée", "Fermer", "La fois d'avant", "Durée", "Frein", "Limite FPS", "Estimation : freiné par le GPU, c'est normal", "Estimation : freiné par le CPU, ou par le jeu", "Estimation : freiné par la limite de FPS", "Date", "Jeu", "Aspect enregistré pour", "Utiliser l'aspect général", "Raccourcis"],
    ["Im Spiel anzeigen", "GPU-Temperatur", "GPU-Last", "Videospeicher", "CPU-Temperatur", "CPU-Last", "Min und Max", "Position", "Oder das HUD ziehen", "Größe", "Transparenz", "Mittelwert", "Design", "Blöcke", "Kapsel", "Blöcke in Reihe", "Farben", "Hintergrund",
     "Original", "Abendrot", "Eis", "Nacht", "Grau", "Aqua", "Bernstein", "Rosa", "Gemischt", "Weiß", "Bahnhof", "Flughafen", "Gleis", "Elfenbein", "Orange",
     "Erweitern", "Ausblenden", "Panel", "Tasten drücken…", "belegt", "Umschalt", "Aktuelle Sitzung", "Letzte Sitzung", "Noch keine Spiele", "Spiele mindestens eine Minute, dann siehst du hier den Verlauf.", "FPS im Schnitt", "CPU+GPU, Mittel", "1 % Low", "Start", "Bildzeit", "von",
     "Nur beim Spielen", "Mit Windows starten", "FPS und CPU-Temperatur aktivieren", "Treiber für CPU-Temperatur installieren", "Design wechseln", "Erweitern oder verkleinern", "Ein- oder ausblenden", "Beenden", "Der Start mit Windows konnte nicht geändert werden.", "Uhr",
     "Aussehen", "Hinweise", "Mehr", "Verlauf", "Bildrhythmus", "Farben des Spiels", "Hinweise an", "RAM", "Ruckler", "Paketverlust", "GPU heiß", "CPU heiß", "VRAM voll", "RAM voll", "Verlust",
     "Klappengeräusch", "Jede Minute, mit dem HUD", "Jede Sekunde, mit dem Panel", "Wenn Timer oder Wecker endet", "Lautstärke", "Timer", "Wecker", "Start", "Pause", "Weiter", "Löschen", "Einschalten", "Ausschalten", "Zeit abgelaufen",
     "Karte nach dem Spiel", "Bild kopieren", "Kopiert", "Schließen", "Beim letzten Mal", "Dauer", "Bremse", "FPS-Limit", "Schätzung: Die GPU hat gebremst, wie es sein soll", "Schätzung: Die CPU oder das Spiel hat gebremst", "Schätzung: Das FPS-Limit hat gebremst", "Datum", "Spiel", "Aussehen gespeichert für", "Allgemeines Aussehen nutzen", "Tastenkürzel"],
    ["Mostrar en el juego", "Temperatura GPU", "Uso GPU", "Memoria de vídeo", "Temperatura CPU", "Uso CPU", "Mín. y máx.", "Posición", "O arrastra el HUD", "Tamaño", "Transparencia", "Media de", "Tema", "Bloques", "Cápsula", "Bloques en fila", "Colores", "Fondo",
     "Original", "Atardecer", "Hielo", "Noche", "Grises", "Agua", "Ámbar", "Rosa", "Mixto", "Blanco", "Estación", "Aeropuerto", "Andén", "Marfil", "Naranja",
     "Ampliar", "Ocultar", "Panel", "Pulsa las teclas…", "en uso", "Mayús", "Sesión actual", "Última sesión", "Aún no hay partidas", "Juega al menos un minuto para ver aquí la gráfica.", "fps de media", "CPU+GPU, media", "1 % bajo", "Inicio", "Fotograma", "de",
     "Solo al jugar", "Iniciar con Windows", "Activar FPS y temperatura CPU", "Instalar el controlador de temperatura CPU", "Cambiar tema", "Ampliar o reducir", "Mostrar u ocultar", "Salir", "No se pudo cambiar el inicio con Windows.", "Reloj",
     "Aspecto", "Avisos", "Más", "Historial", "Ritmo de fotogramas", "Colores del juego", "Avisos activos", "RAM", "Tirones", "Paquetes perdidos", "GPU caliente", "CPU caliente", "VRAM llena", "RAM llena", "Perdidos",
     "Sonido de las paletas", "Cada minuto, con el HUD", "Cada segundo, con el panel", "Al acabar temporizador o alarma", "Volumen", "Temporizador", "Alarma", "Iniciar", "Pausa", "Seguir", "Borrar", "Activar", "Quitar", "Tiempo agotado",
     "Tarjeta al acabar la partida", "Copiar imagen", "Copiada", "Cerrar", "La vez anterior", "Duración", "Freno", "Límite FPS", "Estimación: te frenó la GPU, como debe ser", "Estimación: te frenó la CPU, o el propio juego", "Estimación: te frenó el límite de FPS", "Fecha", "Juego", "Aspecto guardado para", "Usar el aspecto general", "Atajos"],
    ["Mostrar no jogo", "Temperatura GPU", "Uso GPU", "Memória de vídeo", "Temperatura CPU", "Uso CPU", "Mín. e máx.", "Posição", "Ou arraste o HUD", "Tamanho", "Transparência", "Média de", "Tema", "Blocos", "Cápsula", "Blocos em linha", "Cores", "Fundo",
     "Original", "Pôr do sol", "Gelo", "Noite", "Cinzas", "Água", "Âmbar", "Rosa", "Misto", "Branco", "Estação", "Aeroporto", "Linha", "Marfim", "Laranja",
     "Expandir", "Ocultar", "Painel", "Prima as teclas…", "em uso", "Shift", "Sessão atual", "Última sessão", "Ainda sem partidas", "Jogue pelo menos um minuto para ver aqui o gráfico.", "fps em média", "CPU+GPU, média", "1% baixo", "Início", "Tempo/quadro", "de",
     "Só durante o jogo", "Iniciar com o Windows", "Ativar FPS e temperatura CPU", "Instalar o driver de temperatura CPU", "Mudar tema", "Expandir ou reduzir", "Mostrar ou ocultar", "Sair", "Não foi possível alterar o arranque com o Windows.", "Relógio",
     "Aspeto", "Alertas", "Mais", "Histórico", "Ritmo dos quadros", "Cores do jogo", "Alertas ativos", "RAM", "Soluços", "Pacotes perdidos", "GPU quente", "CPU quente", "VRAM cheia", "RAM cheia", "Perdidos",
     "Som das palhetas", "A cada minuto, com o HUD", "A cada segundo, com o painel", "No fim do timer ou do alarme", "Volume", "Timer", "Alarme", "Iniciar", "Pausa", "Retomar", "Limpar", "Ativar", "Desligar", "Tempo esgotado",
     "Cartão no fim do jogo", "Copiar imagem", "Copiada", "Fechar", "A vez anterior", "Duração", "Travão", "Limite FPS", "Estimativa: travou a GPU, como deve ser", "Estimativa: travou a CPU, ou o próprio jogo", "Estimativa: travou o limite de FPS", "Data", "Jogo", "Aspeto guardado para", "Usar o aspeto geral", "Atalhos"],
    ["Tonen in het spel", "GPU-temperatuur", "GPU-gebruik", "Videogeheugen", "CPU-temperatuur", "CPU-gebruik", "Min en max", "Positie", "Of versleep de HUD", "Grootte", "Transparantie", "Gemiddelde", "Thema", "Blokken", "Capsule", "Blokken op rij", "Kleuren", "Achtergrond",
     "Origineel", "Avondrood", "IJs", "Nacht", "Grijs", "Aqua", "Amber", "Roze", "Gemengd", "Wit", "Station", "Vliegveld", "Perron", "Ivoor", "Oranje",
     "Uitvouwen", "Verbergen", "Paneel", "Druk op toetsen…", "in gebruik", "Shift", "Huidige sessie", "Laatste sessie", "Nog geen spellen", "Speel minstens een minuut om hier het verloop te zien.", "fps gemiddeld", "CPU+GPU, gem.", "1% laag", "Begin", "Frametijd", "van",
     "Alleen tijdens spelen", "Starten met Windows", "FPS en CPU-temperatuur inschakelen", "Stuurprogramma CPU-temperatuur installeren", "Thema wijzigen", "Uit- of invouwen", "Tonen of verbergen", "Afsluiten", "Starten met Windows kon niet worden gewijzigd.", "Klok",
     "Uiterlijk", "Meldingen", "Meer", "Historie", "Beeldritme", "Kleuren van het spel", "Meldingen aan", "RAM", "Haperingen", "Pakketverlies", "GPU heet", "CPU heet", "VRAM vol", "RAM vol", "Verlies",
     "Klapgeluid", "Elke minuut, met de HUD", "Elke seconde, met het paneel", "Als timer of wekker afloopt", "Volume", "Timer", "Wekker", "Start", "Pauze", "Verder", "Wissen", "Aanzetten", "Uitzetten", "Tijd is om",
     "Kaart na het spelen", "Afbeelding kopiëren", "Gekopieerd", "Sluiten", "De vorige keer", "Duur", "Rem", "FPS-limiet", "Schatting: de GPU remde af, zoals het hoort", "Schatting: de CPU, of het spel zelf, remde af", "Schatting: de FPS-limiet remde af", "Datum", "Spel", "Uiterlijk bewaard voor", "Algemeen uiterlijk gebruiken", "Sneltoetsen"],
    ["Pokazuj w grze", "Temperatura GPU", "Użycie GPU", "Pamięć wideo", "Temperatura CPU", "Użycie CPU", "Min. i maks.", "Pozycja", "Lub przeciągnij HUD", "Rozmiar", "Przezroczystość", "Średnia z", "Motyw", "Bloki", "Kapsuła", "Bloki w rzędzie", "Kolory", "Tło",
     "Oryginał", "Zachód", "Lód", "Noc", "Szarości", "Woda", "Bursztyn", "Róż", "Mieszany", "Biały", "Dworzec", "Lotnisko", "Peron", "Kość", "Pomarańcz",
     "Rozwiń", "Ukryj", "Panel", "Naciśnij klawisze…", "zajęte", "Shift", "Bieżąca sesja", "Ostatnia sesja", "Brak rozgrywek", "Zagraj co najmniej minutę, aby zobaczyć tu wykres.", "średnio fps", "CPU+GPU, śr.", "1% low", "Początek", "Czas klatki", "z",
     "Tylko podczas gry", "Uruchamiaj z Windows", "Włącz FPS i temperaturę CPU", "Zainstaluj sterownik temperatury CPU", "Zmień motyw", "Rozwiń lub zwiń", "Pokaż lub ukryj", "Zakończ", "Nie udało się zmienić uruchamiania z Windows.", "Zegar",
     "Wygląd", "Alerty", "Więcej", "Historia", "Rytm klatek", "Kolory z gry", "Alerty włączone", "RAM", "Przycięcia", "Utrata pakietów", "Gorące GPU", "Gorące CPU", "Pełna VRAM", "Pełna RAM", "Utrata",
     "Dźwięk klapek", "Co minutę, z HUD", "Co sekundę, z panelem", "Koniec minutnika lub budzika", "Głośność", "Minutnik", "Budzik", "Start", "Pauza", "Wznów", "Wyczyść", "Włącz", "Wyłącz", "Koniec czasu",
     "Kartka po zakończeniu gry", "Kopiuj obraz", "Skopiowano", "Zamknij", "Poprzednim razem", "Czas", "Hamulec", "Limit FPS", "Szacunek: hamowało GPU, tak jak powinno", "Szacunek: hamowało CPU albo sama gra", "Szacunek: hamował limit FPS", "Data", "Gra", "Wygląd zapisany dla", "Użyj ogólnego wyglądu", "Skróty"],
    ["Oyunda göster", "GPU sıcaklığı", "GPU kullanımı", "Video belleği", "CPU sıcaklığı", "CPU kullanımı", "Min ve maks", "Konum", "Ya da HUD'u sürükle", "Boyut", "Saydamlık", "Ortalama", "Tema", "Bloklar", "Kapsül", "Yan yana bloklar", "Renkler", "Arka plan",
     "Orijinal", "Gün batımı", "Buz", "Gece", "Griler", "Su", "Kehribar", "Pembe", "Karışık", "Beyaz", "İstasyon", "Havaalanı", "Peron", "Fildişi", "Turuncu",
     "Genişlet", "Gizle", "Panel", "Tuşlara bas…", "kullanımda", "Shift", "Geçerli oturum", "Son oturum", "Henüz oyun yok", "Grafiği burada görmek için en az bir dakika oyna.", "ort. fps", "CPU+GPU, ort.", "%1 düşük", "Başlangıç", "Kare süresi", "/",
     "Yalnızca oyunda", "Windows ile başlat", "FPS ve CPU sıcaklığını etkinleştir", "CPU sıcaklığı sürücüsünü yükle", "Temayı değiştir", "Genişlet veya küçült", "Göster veya gizle", "Çıkış", "Windows ile başlatma ayarı değiştirilemedi.", "Saat",
     "Görünüm", "Uyarılar", "Diğer", "Geçmiş", "Kare ritmi", "Oyunun renkleri", "Uyarılar açık", "RAM", "Takılmalar", "Paket kaybı", "GPU sıcak", "CPU sıcak", "VRAM dolu", "RAM dolu", "Kayıp",
     "Yaprak sesi", "Her dakika, HUD ile", "Her saniye, panel ile", "Sayaç veya alarm bitince", "Ses", "Sayaç", "Alarm", "Başlat", "Duraklat", "Sürdür", "Sıfırla", "Aç", "Kapat", "Süre doldu",
     "Oyun bitince kart", "Resmi kopyala", "Kopyalandı", "Kapat", "Önceki sefer", "Süre", "Fren", "FPS sınırı", "Tahmin: GPU yavaşlattı, olması gerektiği gibi", "Tahmin: CPU ya da oyunun kendisi yavaşlattı", "Tahmin: FPS sınırı yavaşlattı", "Tarih", "Oyun", "Görünümün kayıtlı olduğu oyun", "Genel görünümü kullan", "Kısayollar"],
    ["Показывать в игре", "Температура GPU", "Загрузка GPU", "Видеопамять", "Температура CPU", "Загрузка CPU", "Мин. и макс.", "Положение", "Или перетащите HUD", "Размер", "Прозрачность", "Среднее за", "Тема", "Блоки", "Капсула", "Блоки в ряд", "Цвета", "Фон",
     "Исходная", "Закат", "Лёд", "Ночь", "Серые", "Аква", "Янтарь", "Розовый", "Микс", "Белый", "Вокзал", "Аэропорт", "Перрон", "Слоновая", "Оранж",
     "Развернуть", "Скрыть", "Панель", "Нажмите клавиши…", "занято", "Shift", "Текущая сессия", "Последняя сессия", "Игр пока нет", "Поиграйте хотя бы минуту, и здесь появится график.", "средний fps", "CPU+GPU, средн.", "1% low", "Начало", "Время кадра", "из",
     "Только в игре", "Запуск с Windows", "Включить FPS и температуру CPU", "Установить драйвер температуры CPU", "Сменить тему", "Развернуть или свернуть", "Показать или скрыть", "Выход", "Не удалось изменить запуск вместе с Windows.", "Часы",
     "Вид", "Сигналы", "Ещё", "История", "Ритм кадров", "Цвета игры", "Сигналы включены", "RAM", "Рывки", "Потеря пакетов", "GPU горячий", "CPU горячий", "VRAM полна", "RAM полна", "Потери",
     "Звук табло", "Каждую минуту, с HUD", "Каждую секунду, с панелью", "Конец таймера и будильника", "Громкость", "Таймер", "Будильник", "Старт", "Пауза", "Дальше", "Сброс", "Включить", "Выключить", "Время вышло",
     "Карточка после игры", "Копировать картинку", "Скопировано", "Закрыть", "В прошлый раз", "Время", "Тормоз", "Лимит FPS", "Оценка: сдерживала GPU, как и должно быть", "Оценка: сдерживал CPU или сама игра", "Оценка: сдерживал лимит FPS", "Дата", "Игра", "Вид сохранён для", "Использовать общий вид", "Горячие клавиши"],
    ["ゲーム中の表示項目", "GPU温度", "GPU使用率", "ビデオメモリ", "CPU温度", "CPU使用率", "最小と最大", "位置", "HUDのドラッグも可能", "サイズ", "透明度", "平均時間", "テーマ", "ブロック", "カプセル", "横並び", "カラー", "背景",
     "オリジナル", "夕焼け", "氷", "夜", "グレー", "アクア", "琥珀", "ピンク", "ミックス", "白", "駅", "空港", "ホーム", "象牙", "オレンジ",
     "拡大", "非表示", "パネル", "キーを押す…", "使用中", "Shift", "現在のセッション", "前回のセッション", "記録はまだありません", "1分以上プレイすると、ここにグラフが表示されます。", "平均fps", "CPU+GPU 平均", "1% low", "開始", "フレーム時間", "/",
     "ゲーム中のみ", "Windowsと同時に起動", "FPSとCPU温度を有効にする", "CPU温度ドライバーをインストール", "テーマを変更", "拡大・縮小", "表示・非表示", "終了", "Windows起動時の設定を変更できませんでした。", "時計",
     "外観", "通知", "その他", "履歴", "フレームのリズム", "ゲームの色", "通知を有効にする", "RAM", "カクつき", "パケットロス", "GPU高温", "CPU高温", "VRAM満杯", "RAM満杯", "ロス",
     "パタパタの音", "毎分（HUD表示中）", "毎秒（パネル表示中）", "タイマーとアラームの終了時", "音量", "タイマー", "アラーム", "開始", "一時停止", "再開", "リセット", "オン", "オフ", "時間です",
     "ゲーム終了時のカード", "画像をコピー", "コピーしました", "閉じる", "前回", "時間", "制限", "FPS上限", "推定：GPUが上限（理想的な状態）", "推定：CPUまたはゲーム自体が上限", "推定：FPS上限の設定が上限", "日付", "ゲーム", "外観の保存先", "共通の外観を使う", "ショートカット"],
    ["游戏中显示", "GPU 温度", "GPU 占用", "显存", "CPU 温度", "CPU 占用", "最小和最大", "位置", "也可拖动 HUD", "大小", "透明度", "平均时长", "主题", "方块", "胶囊", "方块横排", "颜色", "背景",
     "原始", "日落", "冰", "夜晚", "灰色", "水绿", "琥珀", "粉色", "混合", "白色", "车站", "机场", "站台", "象牙", "橙色",
     "展开", "隐藏", "面板", "请按键…", "已占用", "Shift", "当前会话", "上次会话", "暂无游戏记录", "至少玩一分钟，这里就会显示走势图。", "平均 fps", "CPU+GPU 平均", "1% low", "开始", "帧时间", "/",
     "仅游戏时显示", "随 Windows 启动", "启用 FPS 和 CPU 温度", "安装 CPU 温度驱动", "切换主题", "展开或收起", "显示或隐藏", "退出", "无法更改随 Windows 启动的设置。", "时钟",
     "外观", "提醒", "更多", "历史", "帧节奏", "游戏配色", "开启提醒", "RAM", "卡顿", "丢包", "GPU 过热", "CPU 过热", "显存已满", "内存已满", "丢包",
     "翻牌声音", "每分钟（显示 HUD 时）", "每秒（打开面板时）", "计时器或闹钟结束时", "音量", "计时器", "闹钟", "开始", "暂停", "继续", "清零", "开启", "关闭", "时间到",
     "游戏结束时显示卡片", "复制图片", "已复制", "关闭", "上一次", "时长", "瓶颈", "FPS 上限", "估计：瓶颈是 GPU，这很正常", "估计：瓶颈是 CPU 或游戏本身", "估计：瓶颈是 FPS 上限", "日期", "游戏", "外观已保存给", "使用通用外观", "快捷键"],
];

thread_local!(static LANG: Cell<usize> = const { Cell::new(0) });
pub fn set(i: usize) { LANG.set(i.min(LANGS.len() - 1)) }
pub fn code() -> &'static str { LANGS[LANG.get()].0 }
pub fn tr(k: K) -> &'static str { nth(k, 0) }
/// Per le serie di testi consecutivi, come i nomi delle combinazioni.
pub fn nth(k: K, i: usize) -> &'static str { TEXT[LANG.get()][k as usize + i] }
pub fn find(code: &str) -> Option<usize> { LANGS.iter().position(|l| l.0.eq_ignore_ascii_case(code)) }
/// Virgola o punto per i decimali.
pub fn decimal(s: String) -> String { if matches!(code(), "en" | "ja" | "zh-CN") { s } else { s.replace('.', ",") } }

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn nessun_testo_vuoto() { for l in &TEXT { for t in l { assert!(!t.trim().is_empty()) } } }
    /// Sulle palette le scritte hanno un posto contato.
    #[test]
    fn scritte_da_tabellone() { for (i, l) in TEXT.iter().enumerate() { for (k, max) in [(K::Low, 9), (K::Duration, 8), (K::Brake, 9), (K::Lost, 10), (K::GpuHot, 18), (K::Timer, 13)] { let n = l[k as usize].chars().count(); assert!(n <= max, "{} {:?}: {n}", LANGS[i].0, l[k as usize]) } } }
}
