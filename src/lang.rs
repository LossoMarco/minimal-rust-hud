//! Testi dell'interfaccia. Per aggiungere una lingua: una riga in `LANGS` e una colonna in `TEXT`, nello stesso ordine di `K`.
use std::cell::Cell;

/// Codice (anche per i caratteri giusti in cinese e giapponese) e nome mostrato.
pub const LANGS: [(&str, &str); 12] = [
    ("en", "English"), ("it", "Italiano"), ("fr", "Français"), ("de", "Deutsch"), ("es", "Español"), ("pt", "Português"),
    ("nl", "Nederlands"), ("pl", "Polski"), ("tr", "Türkçe"), ("ru", "Русский"), ("ja", "日本語"), ("zh-CN", "简体中文"),
];

#[derive(Clone, Copy)]
pub enum K {
    Show, GpuT, GpuU, Vram, CpuT, CpuU, Power, MinMax, Position, Drag, Size, Clear, Average, Theme, Blocks, Capsule, Row, Colors, Background,
    Presets, _P1, _P2, _P3, _P4, _P5, _P6, _P7, _P8, _P9,
    Expand, Hide, Panel, Press, InUse, Shift, Live, Last, NoGames, PlayHint, AvgFps, AvgPower, Low, Start, Frame, Of,
    OnlyGame, Startup, Admin, Driver, MenuTheme, MenuExpand, MenuHide, Quit, StartupError, Clock,
}
const N: usize = K::Clock as usize + 1;

static TEXT: [[&str; N]; 12] = [
    ["Show in game", "GPU temperature", "GPU usage", "Video memory", "CPU temperature", "CPU usage", "Power", "Min and max", "Position", "Or drag the HUD", "Size", "Transparency", "Average over", "Theme", "Blocks", "Capsule", "Blocks in a row", "Colors", "Background",
     "Original", "Sunset", "Ice", "Night", "Grays", "Aqua", "Amber", "Pink", "Mixed", "White",
     "Expand", "Hide", "Panel", "Press the keys…", "in use", "Shift", "Current session", "Last session", "No games yet", "Play for at least a minute to see your chart here.", "avg fps", "CPU+GPU, avg", "1% low", "Start", "Frame time", "of",
     "Only while gaming", "Start with Windows", "Enable FPS and CPU temperature", "Install the CPU temperature driver", "Change theme", "Expand or shrink", "Show or hide", "Quit", "Could not change the start with Windows setting.", "Clock"],
    ["Cosa mostrare in gioco", "Temperatura GPU", "Uso GPU", "Memoria video", "Temperatura CPU", "Uso CPU", "Consumo", "Min e max", "Posizione", "Oppure trascina la HUD", "Dimensione", "Trasparenza", "Media su", "Tema", "Blocchi", "Capsula", "Blocchi in riga", "Colori", "Sfondo",
     "Originale", "Tramonto", "Ghiaccio", "Notte", "Grigi", "Acqua", "Ambra", "Rosa", "Misto", "Bianco",
     "Espandi", "Nascondi", "Pannello", "Premi i tasti…", "già in uso", "Maiusc", "Sessione in corso", "Ultima sessione", "Ancora nessuna partita", "Gioca per almeno un minuto: qui trovi l'andamento.", "fps medi", "CPU+GPU, media", "1% bassi", "Inizio", "Fotogramma", "di",
     "Solo mentre gioco", "Avvia con Windows", "Attiva FPS e temperatura CPU", "Installa il driver per la temperatura CPU", "Cambia tema", "Espandi o riduci", "Mostra o nascondi", "Esci", "Non sono riuscito a cambiare l'avvio con Windows.", "Orologio"],
    ["Afficher en jeu", "Température GPU", "Usage GPU", "Mémoire vidéo", "Température CPU", "Usage CPU", "Consommation", "Min et max", "Position", "Ou déplacez le HUD", "Taille", "Transparence", "Moyenne sur", "Thème", "Blocs", "Capsule", "Blocs en ligne", "Couleurs", "Fond",
     "Original", "Coucher", "Glace", "Nuit", "Gris", "Aqua", "Ambre", "Rose", "Mixte", "Blanc",
     "Agrandir", "Masquer", "Panneau", "Appuyez…", "déjà pris", "Maj", "Session en cours", "Dernière session", "Aucune partie", "Jouez au moins une minute pour voir la courbe ici.", "fps moyens", "CPU+GPU, moy.", "1 % bas", "Début", "Temps d'image", "sur",
     "Seulement en jeu", "Lancer avec Windows", "Activer FPS et température CPU", "Installer le pilote de température CPU", "Changer de thème", "Agrandir ou réduire", "Afficher ou masquer", "Quitter", "Impossible de modifier le lancement avec Windows.", "Horloge"],
    ["Im Spiel anzeigen", "GPU-Temperatur", "GPU-Last", "Videospeicher", "CPU-Temperatur", "CPU-Last", "Verbrauch", "Min und Max", "Position", "Oder das HUD ziehen", "Größe", "Transparenz", "Mittelwert", "Design", "Blöcke", "Kapsel", "Blöcke in Reihe", "Farben", "Hintergrund",
     "Original", "Abendrot", "Eis", "Nacht", "Grau", "Aqua", "Bernstein", "Rosa", "Gemischt", "Weiß",
     "Erweitern", "Ausblenden", "Panel", "Tasten drücken…", "belegt", "Umschalt", "Aktuelle Sitzung", "Letzte Sitzung", "Noch keine Spiele", "Spiele mindestens eine Minute, dann siehst du hier den Verlauf.", "FPS im Schnitt", "CPU+GPU, Mittel", "1 % Low", "Start", "Bildzeit", "von",
     "Nur beim Spielen", "Mit Windows starten", "FPS und CPU-Temperatur aktivieren", "Treiber für CPU-Temperatur installieren", "Design wechseln", "Erweitern oder verkleinern", "Ein- oder ausblenden", "Beenden", "Der Start mit Windows konnte nicht geändert werden.", "Uhr"],
    ["Mostrar en el juego", "Temperatura GPU", "Uso GPU", "Memoria de vídeo", "Temperatura CPU", "Uso CPU", "Consumo", "Mín. y máx.", "Posición", "O arrastra el HUD", "Tamaño", "Transparencia", "Media de", "Tema", "Bloques", "Cápsula", "Bloques en fila", "Colores", "Fondo",
     "Original", "Atardecer", "Hielo", "Noche", "Grises", "Agua", "Ámbar", "Rosa", "Mixto", "Blanco",
     "Ampliar", "Ocultar", "Panel", "Pulsa las teclas…", "en uso", "Mayús", "Sesión actual", "Última sesión", "Aún no hay partidas", "Juega al menos un minuto para ver aquí la gráfica.", "fps de media", "CPU+GPU, media", "1 % bajo", "Inicio", "Fotograma", "de",
     "Solo al jugar", "Iniciar con Windows", "Activar FPS y temperatura CPU", "Instalar el controlador de temperatura CPU", "Cambiar tema", "Ampliar o reducir", "Mostrar u ocultar", "Salir", "No se pudo cambiar el inicio con Windows.", "Reloj"],
    ["Mostrar no jogo", "Temperatura GPU", "Uso GPU", "Memória de vídeo", "Temperatura CPU", "Uso CPU", "Consumo", "Mín. e máx.", "Posição", "Ou arraste o HUD", "Tamanho", "Transparência", "Média de", "Tema", "Blocos", "Cápsula", "Blocos em linha", "Cores", "Fundo",
     "Original", "Pôr do sol", "Gelo", "Noite", "Cinzas", "Água", "Âmbar", "Rosa", "Misto", "Branco",
     "Expandir", "Ocultar", "Painel", "Prima as teclas…", "em uso", "Shift", "Sessão atual", "Última sessão", "Ainda sem partidas", "Jogue pelo menos um minuto para ver aqui o gráfico.", "fps em média", "CPU+GPU, média", "1% baixo", "Início", "Tempo/quadro", "de",
     "Só durante o jogo", "Iniciar com o Windows", "Ativar FPS e temperatura CPU", "Instalar o driver de temperatura CPU", "Mudar tema", "Expandir ou reduzir", "Mostrar ou ocultar", "Sair", "Não foi possível alterar o arranque com o Windows.", "Relógio"],
    ["Tonen in het spel", "GPU-temperatuur", "GPU-gebruik", "Videogeheugen", "CPU-temperatuur", "CPU-gebruik", "Verbruik", "Min en max", "Positie", "Of versleep de HUD", "Grootte", "Transparantie", "Gemiddelde", "Thema", "Blokken", "Capsule", "Blokken op rij", "Kleuren", "Achtergrond",
     "Origineel", "Avondrood", "IJs", "Nacht", "Grijs", "Aqua", "Amber", "Roze", "Gemengd", "Wit",
     "Uitvouwen", "Verbergen", "Paneel", "Druk op toetsen…", "in gebruik", "Shift", "Huidige sessie", "Laatste sessie", "Nog geen spellen", "Speel minstens een minuut om hier het verloop te zien.", "fps gemiddeld", "CPU+GPU, gem.", "1% laag", "Begin", "Frametijd", "van",
     "Alleen tijdens spelen", "Starten met Windows", "FPS en CPU-temperatuur inschakelen", "Stuurprogramma CPU-temperatuur installeren", "Thema wijzigen", "Uit- of invouwen", "Tonen of verbergen", "Afsluiten", "Starten met Windows kon niet worden gewijzigd.", "Klok"],
    ["Pokazuj w grze", "Temperatura GPU", "Użycie GPU", "Pamięć wideo", "Temperatura CPU", "Użycie CPU", "Pobór mocy", "Min. i maks.", "Pozycja", "Lub przeciągnij HUD", "Rozmiar", "Przezroczystość", "Średnia z", "Motyw", "Bloki", "Kapsuła", "Bloki w rzędzie", "Kolory", "Tło",
     "Oryginał", "Zachód", "Lód", "Noc", "Szarości", "Woda", "Bursztyn", "Róż", "Mieszany", "Biały",
     "Rozwiń", "Ukryj", "Panel", "Naciśnij klawisze…", "zajęte", "Shift", "Bieżąca sesja", "Ostatnia sesja", "Brak rozgrywek", "Zagraj co najmniej minutę, aby zobaczyć tu wykres.", "średnio fps", "CPU+GPU, śr.", "1% low", "Początek", "Czas klatki", "z",
     "Tylko podczas gry", "Uruchamiaj z Windows", "Włącz FPS i temperaturę CPU", "Zainstaluj sterownik temperatury CPU", "Zmień motyw", "Rozwiń lub zwiń", "Pokaż lub ukryj", "Zakończ", "Nie udało się zmienić uruchamiania z Windows.", "Zegar"],
    ["Oyunda göster", "GPU sıcaklığı", "GPU kullanımı", "Video belleği", "CPU sıcaklığı", "CPU kullanımı", "Güç", "Min ve maks", "Konum", "Ya da HUD'u sürükle", "Boyut", "Saydamlık", "Ortalama", "Tema", "Bloklar", "Kapsül", "Yan yana bloklar", "Renkler", "Arka plan",
     "Orijinal", "Gün batımı", "Buz", "Gece", "Griler", "Su", "Kehribar", "Pembe", "Karışık", "Beyaz",
     "Genişlet", "Gizle", "Panel", "Tuşlara bas…", "kullanımda", "Shift", "Geçerli oturum", "Son oturum", "Henüz oyun yok", "Grafiği burada görmek için en az bir dakika oyna.", "ort. fps", "CPU+GPU, ort.", "%1 düşük", "Başlangıç", "Kare süresi", "/",
     "Yalnızca oyunda", "Windows ile başlat", "FPS ve CPU sıcaklığını etkinleştir", "CPU sıcaklığı sürücüsünü yükle", "Temayı değiştir", "Genişlet veya küçült", "Göster veya gizle", "Çıkış", "Windows ile başlatma ayarı değiştirilemedi.", "Saat"],
    ["Показывать в игре", "Температура GPU", "Загрузка GPU", "Видеопамять", "Температура CPU", "Загрузка CPU", "Мощность", "Мин. и макс.", "Положение", "Или перетащите HUD", "Размер", "Прозрачность", "Среднее за", "Тема", "Блоки", "Капсула", "Блоки в ряд", "Цвета", "Фон",
     "Исходная", "Закат", "Лёд", "Ночь", "Серые", "Аква", "Янтарь", "Розовый", "Микс", "Белый",
     "Развернуть", "Скрыть", "Панель", "Нажмите клавиши…", "занято", "Shift", "Текущая сессия", "Последняя сессия", "Игр пока нет", "Поиграйте хотя бы минуту, и здесь появится график.", "средний fps", "CPU+GPU, средн.", "1% low", "Начало", "Время кадра", "из",
     "Только в игре", "Запуск с Windows", "Включить FPS и температуру CPU", "Установить драйвер температуры CPU", "Сменить тему", "Развернуть или свернуть", "Показать или скрыть", "Выход", "Не удалось изменить запуск вместе с Windows.", "Часы"],
    ["ゲーム中の表示項目", "GPU温度", "GPU使用率", "ビデオメモリ", "CPU温度", "CPU使用率", "消費電力", "最小と最大", "位置", "HUDのドラッグも可能", "サイズ", "透明度", "平均時間", "テーマ", "ブロック", "カプセル", "横並び", "カラー", "背景",
     "オリジナル", "夕焼け", "氷", "夜", "グレー", "アクア", "琥珀", "ピンク", "ミックス", "白",
     "拡大", "非表示", "パネル", "キーを押す…", "使用中", "Shift", "現在のセッション", "前回のセッション", "記録はまだありません", "1分以上プレイすると、ここにグラフが表示されます。", "平均fps", "CPU+GPU 平均", "1% low", "開始", "フレーム時間", "/",
     "ゲーム中のみ", "Windowsと同時に起動", "FPSとCPU温度を有効にする", "CPU温度ドライバーをインストール", "テーマを変更", "拡大・縮小", "表示・非表示", "終了", "Windows起動時の設定を変更できませんでした。", "時計"],
    ["游戏中显示", "GPU 温度", "GPU 占用", "显存", "CPU 温度", "CPU 占用", "功耗", "最小和最大", "位置", "也可拖动 HUD", "大小", "透明度", "平均时长", "主题", "方块", "胶囊", "方块横排", "颜色", "背景",
     "原始", "日落", "冰", "夜晚", "灰色", "水绿", "琥珀", "粉色", "混合", "白色",
     "展开", "隐藏", "面板", "请按键…", "已占用", "Shift", "当前会话", "上次会话", "暂无游戏记录", "至少玩一分钟，这里就会显示走势图。", "平均 fps", "CPU+GPU 平均", "1% low", "开始", "帧时间", "/",
     "仅游戏时显示", "随 Windows 启动", "启用 FPS 和 CPU 温度", "安装 CPU 温度驱动", "切换主题", "展开或收起", "显示或隐藏", "退出", "无法更改随 Windows 启动的设置。", "时钟"],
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
}
