//! Popups and actions, in Language::ALL order.
translations! {
    // Visual effects and settings
    TRANSPARENCY => [
        "透明度", "透明度", "Transparency", "透明度", "Transparenz", "Transparencia", "Transparência",
        "Прозрачность", "Transparence", "투명도",
    ],
    BG_TRANSPARENCY => [
        "背景透明度", "背景透明度", "Background transparency", "背景の透明度", "Hintergrundtransparenz",
        "Transparencia del fondo", "Transparência do fundo", "Прозрачность фона",
        "Transparence du fond", "배경 투명도",
    ],
    BLUR => [
        "模糊度", "模糊程度", "Blur", "ぼかし", "Unschärfe", "Desenfoque", "Desfoque", "Размытие", "Flou",
        "흐림",
    ],
    BG_BLUR => [
        "背景模糊度", "背景模糊程度", "Background blur", "背景のぼかし", "Hintergrundunschärfe",
        "Desenfoque del fondo", "Desfoque do fundo", "Размытие фона", "Flou du fond", "배경 흐림",
    ],
    ALL_OFF => [
        "全部关闭", "全部關閉", "Turn all off", "すべてオフ", "Alle ausschalten", "Desactivar todo",
        "Desativar tudo", "Отключить всё", "Tout désactiver", "모두 끄기",
    ],
    ALL_ON => [
        "全部开启", "全部開啟", "Turn all on", "すべてオン", "Alle einschalten", "Activar todo",
        "Ativar tudo", "Включить всё", "Tout activer", "모두 켜기",
    ],
    EFFECTS => [
        "视觉效果", "視覺效果", "Visual effects", "視覚効果", "Visuelle Effekte", "Efectos visuales",
        "Efeitos visuais", "Визуальные эффекты", "Effets visuels", "시각 효과",
    ],
    SOLID => [
        "系统透明效果不可用，暂用纯色", "系統透明效果無法使用，暫用純色", "Transparency unavailable. Using a solid color.",
        "透明効果が使えないため、単色で表示します", "Einfarbig, da Transparenz nicht verfügbar ist",
        "Sin transparencia. Se usa un color sólido.",
        "Transparência indisponível. Usando cor sólida.",
        "Прозрачность недоступна. Фон однотонный.", "Transparence indisponible. Fond uni actif.",
        "투명 효과를 쓸 수 없어 단색으로 표시합니다",
    ],
    RAISE_TRANSPARENCY => [
        "调高透明度即可看到背景", "調高透明度即可看到背景", "Increase transparency to see the background",
        "透明度を上げると背景が見えます", "Für mehr Durchblick Transparenz erhöhen",
        "Aumenta la transparencia para ver el fondo", "Aumente a transparência para ver o fundo",
        "Увеличьте прозрачность, чтобы увидеть фон",
        "Augmentez la transparence pour voir le fond", "투명도를 높이면 배경이 보입니다",
    ],
    CLEAR => [
        "透出背景，保留画面细节", "透出背景，保留畫面細節", "Show the background without blurring it", "背景をぼかさずに表示します",
        "Hintergrund bleibt scharf", "Muestra el fondo sin desenfocarlo",
        "Exibe o fundo sem desfoque", "Фон виден без размытия", "Le fond reste net",
        "배경을 선명하게 표시합니다",
    ],
    LIVE => [
        "实时透出并模糊背后的画面", "即時透出並模糊背景", "Blur the background in real time", "背景をリアルタイムでぼかします",
        "Hintergrund in Echtzeit weichzeichnen", "Desenfoca el fondo en tiempo real",
        "Desfoca o fundo em tempo real", "Фон размывается в реальном времени",
        "Le fond est flouté en temps réel", "실시간으로 배경을 흐리게 표시합니다",
    ],
    STATIC => [
        "兼容模式，打开时更新背景色", "相容模式，開啟時更新背景色", "Compatibility mode updates color on open",
        "互換モードで開くたびに背景色を更新", "Kompatibilitätsmodus. Neue Farbe beim Öffnen",
        "Modo compatible. El color se ajusta al abrir.",
        "Modo compatível. A cor é atualizada ao abrir.",
        "Совместимость. Смена цвета при открытии.",
        "Mode compatible. Couleur ajustée à l’ouverture.", "호환 모드에서 열 때마다 배경색을 갱신합니다",
    ],
    ADAPT => [
        "让菜单随背后的画面变化", "讓功能表隨背景變化", "Adapt the menu to the background", "背景に合わせてメニューの色が変わります",
        "Menü an den Hintergrund anpassen", "Adapta el menú al fondo", "Adapta o menu ao fundo",
        "Меню меняется вместе с фоном", "Adapte le menu à l’arrière-plan", "배경에 따라 메뉴 색이 바뀝니다",
    ],
    GLASS => [
        "液态玻璃", "液態玻璃", "Liquid Glass", "リキッドガラス", "Glaseffekt", "Cristal líquido",
        "Vidro líquido", "Жидкое стекло", "Verre liquide", "리퀴드 글라스",
    ],
    GLOW => [
        "贴近光晕", "游標光暈", "Pointer glow", "ポインターの光彩", "Lichtschein am Mauszeiger",
        "Brillo del puntero", "Brilho do ponteiro", "Подсветка у курсора", "Halo du pointeur",
        "포인터 후광",
    ],
    GLOW_HINT => [
        "鼠标靠近时，列表、磁贴和按钮亮起", "游標靠近時，清單、動態磚和按鈕會亮起", "Light up nearby rows, tiles and buttons",
        "近くの項目、タイル、ボタンが光ります", "Einträge, Kacheln und Schaltflächen leuchten",
        "Ilumina filas, mosaicos y botones cercanos", "Realça linhas, blocos e botões próximos",
        "Подсвечивать строки, плитки и кнопки рядом",
        "Éclaire les lignes, tuiles et boutons proches", "주변의 목록, 타일, 버튼이 빛납니다",
    ],
    ELASTIC => [
        "弹性拖拽", "彈性拖曳", "Elastic dragging", "タイルの自動移動", "Elastisches Verschieben",
        "Arrastre elástico", "Arrasto elástico", "Упругое перемещение", "Glissement élastique",
        "탄력적인 끌기",
    ],
    ELASTIC_HINT => [
        "拖动时让周围的磁贴平滑让位", "拖曳時讓周圍的動態磚平滑移開", "Slide nearby tiles aside as you drag",
        "周囲のタイルが滑らかに移動します", "Kacheln weichen beim Ziehen sanft aus",
        "Los mosaicos se apartan al arrastrar", "Os blocos abrem espaço ao arrastar",
        "Соседние плитки плавно раздвигаются", "Les tuiles s’écartent pendant le déplacement",
        "끌 때 주변 타일이 부드럽게 자리를 비킵니다",
    ],
    GENIE => [
        "神灯动画", "神燈動畫", "Genie animation", "ジニーアニメーション", "Genie-Effekt",
        "Efecto genio", "Efeito gênio", "Эффект джинна", "Effet Génie", "지니 효과",
    ],
    GENIE_HINT => [
        "菜单从开始按钮展开，收回原处", "功能表從開始按鈕展開並收回", "Expand from and shrink to Start",
        "スタートボタンを起点に開閉します", "Menü an der Starttaste ein- und ausblenden",
        "El menú se abre y se recoge en Inicio", "O menu se expande e volta para Iniciar",
        "Меню раскрывается от кнопки «Пуск»", "Le menu se déploie depuis Démarrer",
        "시작 버튼에서 메뉴가 펼쳐지고 접힙니다",
    ],
    GUIDE => [
        "语言、启动设置与使用指南", "語言、啟動設定與使用指南", "Language, startup and guide", "言語・起動設定・使い方",
        "Sprache, Start und Anleitung", "Idioma, inicio y guía", "Idioma, inicialização e guia",
        "Язык, запуск и руководство", "Langue, démarrage et guide", "언어, 시작 설정 및 사용 가이드",
    ],
    WINDOWS => [
        "Windows 设置", "Windows 設定", "Windows Settings", "Windows の設定", "Windows-Einstellungen",
        "Configuración de Windows", "Configurações do Windows", "Параметры Windows",
        "Paramètres Windows", "Windows 설정",
    ],
    REFRESH => [
        "刷新应用列表", "重新整理應用程式清單", "Refresh app list", "アプリ一覧を更新", "App-Liste aktualisieren",
        "Actualizar lista de aplicaciones", "Atualizar lista de aplicativos",
        "Обновить список приложений", "Actualiser la liste des applications", "앱 목록 새로 고침",
    ],
    QUIT => [
        "退出 Luma", "結束 Luma", "Quit Luma", "Luma を終了", "Luma beenden", "Salir de Luma",
        "Sair do Luma", "Выйти из Luma", "Quitter Luma", "Luma 종료",
    ],
    NO_SHORTCUT => [
        "快捷键未启用", "快速鍵未啟用", "Shortcut disabled", "ショートカットは無効です", "Tastenkürzel deaktiviert",
        "Atajo desactivado", "Atalho desativado", "Горячие клавиши отключены",
        "Raccourci désactivé", "바로 가기 키 사용 안 함",
    ],
    START => [
        "Win 键或开始按钮唤起", "按 Win 鍵或開始按鈕開啟", "Open with Win or the Start button",
        "Win キーかスタートボタンで開く", "Mit Win oder der Starttaste öffnen",
        "Abrir con Win o el botón Inicio", "Abrir com Win ou o botão Iniciar",
        "Клавиша Win или кнопка «Пуск»", "Ouvrir avec Win ou le bouton Démarrer",
        "Win 키 또는 시작 버튼으로 열기",
    ],
    CTRL_WIN => [
        "Ctrl + Win 唤起", "按 Ctrl + Win 開啟", "Open with Ctrl + Win", "Ctrl + Win で開く",
        "Mit Ctrl + Win öffnen", "Abrir con Ctrl + Win", "Abrir com Ctrl + Win",
        "Открыть сочетанием Ctrl + Win", "Ouvrir avec Ctrl + Win", "Ctrl + Win으로 열기",
    ],

    // Power menu and confirmations
    LOCK => [
        "锁定", "鎖定", "Lock", "ロック", "Sperren", "Bloquear", "Bloquear", "Заблокировать",
        "Verrouiller", "잠금",
    ],
    HIBERNATE => [
        "休眠", "休眠", "Hibernate", "休止状態", "Ruhezustand", "Hibernar", "Hibernar", "Гибернация",
        "Veille prolongée", "최대 절전 모드",
    ],
    OFF => [
        "关机", "關機", "Shut down", "シャットダウン", "Herunterfahren", "Apagar", "Desligar",
        "Завершение работы", "Arrêter", "시스템 종료",
    ],
    RESTART => [
        "重启", "重新啟動", "Restart", "再起動", "Neu starten", "Reiniciar", "Reiniciar", "Перезагрузка",
        "Redémarrer", "다시 시작",
    ],
    UNAVAILABLE => [
        "不可用", "無法使用", "Unavailable", "利用不可", "Nicht verfügbar", "No disponible", "Indisponível",
        "Недоступно", "Indisponible", "사용 불가",
    ],
    ASK_OFF => [
        "现在关机吗？", "要立即關機嗎？", "Shut down now?", "今すぐシャットダウンしますか？", "Jetzt herunterfahren?",
        "¿Apagar ahora?", "Desligar agora?", "Завершить работу сейчас?",
        "Arrêter le PC maintenant ?", "지금 시스템을 종료할까요?",
    ],
    ASK_RESTART => [
        "现在重启吗？", "要立即重新啟動嗎？", "Restart now?", "今すぐ再起動しますか？", "Jetzt neu starten?",
        "¿Reiniciar ahora?", "Reiniciar agora?", "Перезагрузить компьютер сейчас?",
        "Redémarrer le PC maintenant ?", "지금 다시 시작할까요?",
    ],
    ASK_HIBERNATE => [
        "现在休眠吗？", "要立即進入休眠狀態嗎？", "Hibernate now?", "今すぐ休止状態にしますか？",
        "Jetzt in den Ruhezustand wechseln?", "¿Hibernar ahora?", "Hibernar agora?",
        "Перейти в режим гибернации?", "Passer en veille prolongée ?", "지금 최대 절전 모드로 전환할까요?",
    ],
    RESUME => [
        "唤醒后可继续当前工作。", "喚醒後可以繼續目前的工作。", "You can resume your work when the PC wakes.",
        "復帰後、作業を続けられます。", "Nach dem Aufwecken kannst du weiterarbeiten.",
        "Podrás seguir trabajando al reactivar el equipo.",
        "Você pode continuar o trabalho ao reativar o PC.",
        "После пробуждения можно продолжить работу.",
        "Vous pourrez reprendre votre travail au réveil du PC.", "절전 모드를 해제하면 작업을 이어갈 수 있습니다.",
    ],
    SAVE_FILES => [
        "请先保存打开的文件。", "請先儲存開啟的檔案。", "Save any open files first.", "開いているファイルを先に保存してください。",
        "Speichere zuerst alle geöffneten Dateien.", "Guarda primero los archivos abiertos.",
        "Salve os arquivos abertos antes de continuar.", "Сначала сохраните открытые файлы.",
        "Enregistrez d’abord les fichiers ouverts.", "먼저 열려 있는 파일을 저장하세요.",
    ],
    CANCEL => [
        "取消", "取消", "Cancel", "キャンセル", "Abbrechen", "Cancelar", "Cancelar", "Отмена", "Annuler",
        "취소",
    ],
    CONFIRM_OFF => [
        "确认关机", "確認關機", "Shut down", "シャットダウンする", "Herunterfahren", "Apagar", "Desligar",
        "Завершить работу", "Arrêter", "시스템 종료",
    ],
    CONFIRM_RESTART => [
        "确认重启", "確認重新啟動", "Restart", "再起動する", "Neu starten", "Reiniciar", "Reiniciar",
        "Перезагрузить", "Redémarrer", "다시 시작",
    ],
    CONFIRM_HIBERNATE => [
        "确认休眠", "確認休眠", "Hibernate", "休止状態にする", "In den Ruhezustand wechseln", "Hibernar",
        "Hibernar", "Перейти в режим гибернации", "Mettre en veille prolongée", "최대 절전 모드로 전환",
    ],

    // Tiles and groups
    OPEN => [
        "打开", "開啟", "Open", "開く", "Öffnen", "Abrir", "Abrir", "Открыть", "Ouvrir", "열기",
    ],
    UNPIN => [
        "取消固定", "取消釘選", "Unpin from Start", "スタートからピン留めを外す", "Von Start lösen",
        "Desanclar de Inicio", "Desafixar de Iniciar", "Открепить от меню «Пуск»",
        "Détacher du menu Démarrer", "시작 화면에서 제거",
    ],
    PIN => [
        "固定到开始菜单", "釘選到開始功能表", "Pin to Start", "スタートにピン留めする", "An Start anheften",
        "Anclar a Inicio", "Fixar em Iniciar", "Закрепить в меню «Пуск»",
        "Épingler au menu Démarrer", "시작 화면에 고정",
    ],
    RESIZE => [
        "调整大小", "調整大小", "Resize", "サイズ変更", "Größe ändern", "Cambiar tamaño", "Redimensionar",
        "Изменить размер", "Redimensionner", "크기 조정",
    ],
    SMALL => [
        "小", "小", "Small", "小", "Klein", "Pequeño", "Pequeno", "Мелкая", "Petite", "작게",
    ],
    MEDIUM => [
        "中", "中", "Medium", "中", "Mittel", "Mediano", "Médio", "Средняя", "Moyenne", "보통",
    ],
    WIDE => [
        "宽", "寬", "Wide", "横長", "Breit", "Ancho", "Largo", "Широкая", "Large", "넓게",
    ],
    LARGE => [
        "大", "大", "Large", "大", "Groß", "Grande", "Grande", "Крупная", "Grande", "크게",
    ],
    MOVE_TO_GROUP => [
        "移至分组", "移至群組", "Move to group", "グループに移動", "In Gruppe verschieben", "Mover a un grupo",
        "Mover para o grupo", "Переместить в группу", "Déplacer vers un groupe", "그룹으로 이동",
    ],
    PIN_TO_GROUP => [
        "固定到分组", "釘選到群組", "Pin to group", "グループにピン留め", "An Gruppe anheften", "Anclar a un grupo",
        "Fixar no grupo", "Закрепить в группе", "Épingler à un groupe", "그룹에 고정",
    ],
    RENAME_GROUP => [
        "重命名分组", "重新命名群組", "Rename group", "グループ名を変更", "Gruppe umbenennen",
        "Cambiar nombre del grupo", "Renomear grupo", "Переименовать группу",
        "Renommer le groupe", "그룹 이름 바꾸기",
    ],
    NEW_GROUP => [
        "新建磁贴分组", "建立動態磚群組", "New tile group", "タイルグループを作成", "Neue Kachelgruppe",
        "Nuevo grupo de mosaicos", "Novo grupo de blocos", "Новая группа плиток",
        "Nouveau groupe de tuiles", "새 타일 그룹",
    ],
    SAVE => [
        "保存", "儲存", "Save", "保存", "Speichern", "Guardar", "Salvar", "Сохранить", "Enregistrer",
        "저장",
    ],
    DELETE_GROUP => [
        "删除空分组", "刪除空白群組", "Delete empty group", "空のグループを削除", "Leere Gruppe löschen",
        "Eliminar grupo vacío", "Excluir grupo vazio", "Удалить пустую группу",
        "Supprimer le groupe vide", "빈 그룹 삭제",
    ],
}
