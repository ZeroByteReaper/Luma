// zh-CN, zh-TW, en, ja, de, es, pt-BR, ru, fr, ko
translations! {
    CLOCK => [
        "时钟", "時鐘",
        "Clock", "クロック",
        "Uhr", "Reloj",
        "Relógio", "Часы",
        "Horloge", "시계",
    ],
    SETTINGS => [
        "设置", "設定",
        "Settings", "設定",
        "Einstellungen", "Configuración",
        "Configurações", "Параметры",
        "Paramètres", "설정",
    ],
    CALCULATOR => [
        "计算器", "小算盤",
        "Calculator", "電卓",
        "Rechner", "Calculadora",
        "Calculadora", "Калькулятор",
        "Calculatrice", "계산기",
    ],
    TASK_MANAGER => [
        "任务管理器", "工作管理員",
        "Task Manager", "タスク マネージャー",
        "Task-Manager", "Administrador de tareas",
        "Gerenciador de Tarefas", "Диспетчер задач",
        "Gestionnaire des tâches", "작업 관리자",
    ],
    CONTROL_PANEL => [
        "控制面板", "控制台",
        "Control Panel", "コントロール パネル",
        "Systemsteuerung", "Panel de control",
        "Painel de Controle", "Панель управления",
        "Panneau de configuration", "제어판",
    ],
    RUN => [
        "运行", "執行",
        "Run", "ファイル名を指定して実行",
        "Ausführen", "Ejecutar",
        "Executar", "Выполнить",
        "Exécuter", "실행",
    ],
    TERMINAL => [
        "终端", "終端機",
        "Terminal", "ターミナル",
        "Terminal", "Terminal",
        "Terminal", "Терминал",
        "Terminal", "터미널",
    ],
    EXPLORER => [
        "文件资源管理器", "檔案總管",
        "File Explorer", "エクスプローラー",
        "Explorer", "Explorador de archivos",
        "Explorador de Arquivos", "Проводник",
        "Explorateur de fichiers", "파일 탐색기",
    ],
    SNIP => [
        "截图工具", "剪取工具",
        "Snipping Tool", "Snipping Tool",
        "Snipping Tool", "Recortes",
        "Ferramenta de Captura", "Ножницы",
        "Outil Capture d’écran", "캡처 도구",
    ],
    NOTEPAD => [
        "记事本", "記事本",
        "Notepad", "メモ帳",
        "Editor", "Bloc de notas",
        "Bloco de Notas", "Блокнот",
        "Bloc-notes", "메모장",
    ],
    NOTES => [
        "便笺", "自黏便箋",
        "Sticky Notes", "付箋",
        "Kurznotizen", "Notas rápidas",
        "Notas Autoadesivas", "Записки",
        "Pense-bêtes", "스티커 메모",
    ],
    PHONE => [
        "手机连接", "手機連結",
        "Phone Link", "スマートフォン連携",
        "Smartphone-Link", "Enlace Móvil",
        "Vincular ao Celular", "Связь с телефоном",
        "Mobile connecté", "휴대폰과 연결",
    ],
    PHOTOS => [
        "照片", "相片",
        "Photos", "フォト",
        "Fotos", "Fotos",
        "Fotos", "Фотографии",
        "Photos", "사진",
    ],
    PAINT => [
        "画图", "小畫家",
        "Paint", "ペイント",
        "Paint", "Paint",
        "Paint", "Paint",
        "Paint", "그림판",
    ],
    MEDIA => [
        "媒体播放器", "媒體播放器",
        "Media Player", "メディア プレーヤー",
        "Medienwiedergabe", "Reproductor multimedia",
        "Player Multimídia", "Медиаплеер",
        "Lecteur multimédia", "미디어 플레이어",
    ],
    CAMERA => [
        "相机", "相機",
        "Camera", "カメラ",
        "Kamera", "Cámara",
        "Câmera", "Камера",
        "Caméra", "카메라",
    ],
    RECORDER => [
        "录音机", "錄音機",
        "Sound Recorder", "サウンド レコーダー",
        "Audiorekorder", "Grabadora de sonidos",
        "Gravador de Som", "Звукозапись",
        "Enregistreur de son", "녹음기",
    ],
}

// Keep the actual shell display names intact. Match the built-in tiles by
// stable Windows application IDs first and fall back to known display names
// for classic shortcuts, which may have machine-specific generated IDs.
pub fn identify(id: &str, name: &str) -> Option<super::Text> {
    let package = id.split_once('!').map_or(id, |(package, _)| package);
    let catalog = [
        ("Microsoft.WindowsAlarms_8wekyb3d8bbwe", CLOCK),
        ("windows.immersivecontrolpanel_cw5n1h2txyewy", SETTINGS),
        ("Microsoft.WindowsCalculator_8wekyb3d8bbwe", CALCULATOR),
        ("Microsoft.Windows.ControlPanel", CONTROL_PANEL),
        ("Microsoft.Windows.Shell.RunDialog", RUN),
        ("Microsoft.WindowsTerminal_8wekyb3d8bbwe", TERMINAL),
        ("Microsoft.Windows.Explorer", EXPLORER),
        ("Microsoft.ScreenSketch_8wekyb3d8bbwe", SNIP),
        ("Microsoft.WindowsNotepad_8wekyb3d8bbwe", NOTEPAD),
        ("Microsoft.MicrosoftStickyNotes_8wekyb3d8bbwe", NOTES),
        ("Microsoft.YourPhone_8wekyb3d8bbwe", PHONE),
        ("Microsoft.Windows.Photos_8wekyb3d8bbwe", PHOTOS),
        ("Microsoft.Paint_8wekyb3d8bbwe", PAINT),
        ("Microsoft.ZuneMusic_8wekyb3d8bbwe", MEDIA),
        ("Microsoft.WindowsCamera_8wekyb3d8bbwe", CAMERA),
        ("Microsoft.WindowsSoundRecorder_8wekyb3d8bbwe", RECORDER),
        ("Microsoft.Windows.TaskManager", TASK_MANAGER),
    ];
    catalog
        .iter()
        .find(|(key, _)| key.eq_ignore_ascii_case(package))
        .or_else(|| catalog.iter().find(|(_, caption)| caption.matches(name)))
        .map(|(_, caption)| *caption)
}
