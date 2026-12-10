// 8 语言 UI 文案表。

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Lang {
    Zh,
    En,
    Ja,
    Ko,
    Fr,
    De,
    Es,
    Ru,
}

impl Lang {
    pub const ALL: [Lang; 8] = [
        Lang::Zh,
        Lang::En,
        Lang::Ja,
        Lang::Ko,
        Lang::Fr,
        Lang::De,
        Lang::Es,
        Lang::Ru,
    ];

    pub fn code(self) -> &'static str {
        match self {
            Lang::Zh => "zh",
            Lang::En => "en",
            Lang::Ja => "ja",
            Lang::Ko => "ko",
            Lang::Fr => "fr",
            Lang::De => "de",
            Lang::Es => "es",
            Lang::Ru => "ru",
        }
    }

    pub fn label(self) -> &'static str {
        match self {
            Lang::Zh => "中文",
            Lang::En => "English",
            Lang::Ja => "日本語",
            Lang::Ko => "한국어",
            Lang::Fr => "Français",
            Lang::De => "Deutsch",
            Lang::Es => "Español",
            Lang::Ru => "Русский",
        }
    }

    pub fn from_code(code: &str) -> Lang {
        match code {
            "en" => Lang::En,
            "ja" => Lang::Ja,
            "ko" => Lang::Ko,
            "fr" => Lang::Fr,
            "de" => Lang::De,
            "es" => Lang::Es,
            "ru" => Lang::Ru,
            _ => Lang::Zh,
        }
    }
}

macro_rules! tr {
    ($k:expr, $zh:expr, $en:expr, $ja:expr, $ko:expr, $fr:expr, $de:expr, $es:expr, $ru:expr) => {
        ($k, [$zh, $en, $ja, $ko, $fr, $de, $es, $ru])
    };
}

static TABLE: &[(&str, [&str; 8])] = &[
    tr!("file", "文件", "File", "ファイル", "파일", "Fichier", "Datei", "Archivo", "Файл"),
    tr!("view", "视图", "View", "表示", "보기", "Affichage", "Ansicht", "Ver", "Вид"),
    tr!("run", "运行", "Run", "実行", "실행", "Exécuter", "Ausführen", "Ejecutar", "Запуск"),
    tr!("help", "帮助", "Help", "ヘルプ", "도움말", "Aide", "Hilfe", "Ayuda", "Помощь"),
    tr!("open_project", "打开项目", "Open project", "プロジェクトを開く", "프로젝트 열기", "Ouvrir un projet", "Projekt öffnen", "Abrir proyecto", "Открыть проект"),
    tr!("new_project", "新建项目", "New project", "新規プロジェクト", "새 프로젝트", "Nouveau projet", "Neues Projekt", "Nuevo proyecto", "Новый проект"),
    tr!("build", "构建", "Build", "ビルド", "빌드", "Compiler", "Bauen", "Compilar", "Сборка"),
    tr!("save", "保存", "Save", "保存", "저장", "Enregistrer", "Speichern", "Guardar", "Сохранить"),
    tr!("find", "查找", "Find", "検索", "찾기", "Rechercher", "Suchen", "Buscar", "Поиск"),
    tr!("project", "项目", "Project", "プロジェクト", "프로젝트", "Projet", "Projekt", "Proyecto", "Проект"),
    tr!("preview", "预览", "Preview", "プレビュー", "미리보기", "Aperçu", "Vorschau", "Vista previa", "Просмотр"),
    tr!("output", "输出", "Output", "出力", "출력", "Sortie", "Ausgabe", "Salida", "Вывод"),
    tr!("env", "构建环境", "Build env", "ビルド環境", "빌드 환경", "Environnement", "Bauumgebung", "Entorno", "Среда сборки"),
    tr!("android", "Android", "Android", "Android", "Android", "Android", "Android", "Android", "Android"),
    tr!("agent", "Agent", "Agent", "Agent", "Agent", "Agent", "Agent", "Agente", "Агент"),
    tr!("settings", "设置", "Settings", "設定", "설정", "Paramètres", "Einstellungen", "Ajustes", "Настройки"),
    tr!("appearance", "外观", "Appearance", "外観", "모양", "Apparence", "Aussehen", "Apariencia", "Внешний вид"),
    tr!("language", "语言", "Language", "言語", "언어", "Langue", "Sprache", "Idioma", "Язык"),
    tr!("theme", "主题", "Theme", "テーマ", "테마", "Thème", "Design", "Tema", "Тема"),
    tr!("background", "背景", "Background", "背景", "배경", "Arrière-plan", "Hintergrund", "Fondo", "Фон"),
    tr!("blur", "模糊", "Blur", "ぼかし", "흐림", "Flou", "Weichzeichnen", "Desenfoque", "Размытие"),
    tr!("effects", "组件效果", "Effects", "演出効果", "효과", "Effets", "Effekte", "Efectos", "Эффекты"),
    tr!("accent", "主题色", "Accent", "アクセント", "강조색", "Accent", "Akzent", "Acento", "Акцент"),
    tr!("ai", "AI", "AI", "AI", "AI", "IA", "KI", "IA", "ИИ"),
    tr!("providers", "提供商", "Providers", "プロバイダー", "공급자", "Fournisseurs", "Anbieter", "Proveedores", "Провайдеры"),
    tr!("model", "模型", "Model", "モデル", "모델", "Modèle", "Modell", "Modelo", "Модель"),
    tr!("thinking", "思考档位", "Thinking", "思考レベル", "사고 단계", "Réflexion", "Denkstufe", "Razonamiento", "Уровень"),
    tr!("permission", "权限模式", "Permission", "権限モード", "권한 모드", "Permissions", "Rechte", "Permisos", "Права"),
    tr!("strict", "严格（全部审核）", "Strict (approve all)", "厳格（全承認）", "엄격(전체 승인)", "Strict", "Streng", "Estricto", "Строгий"),
    tr!("normal", "普通（询问风险）", "Normal (ask on risk)", "標準（危険時確認）", "보통(위험 시 확인)", "Normal", "Normal", "Normal", "Обычный"),
    tr!("full", "完全权限", "Full access", "完全許可", "전체 권한", "Accès total", "Voller Zugriff", "Acceso total", "Полный доступ"),
    tr!("send", "发送", "Send", "送信", "보내기", "Envoyer", "Senden", "Enviar", "Отправить"),
    tr!("stop", "停止", "Stop", "停止", "정지", "Arrêter", "Stopp", "Detener", "Стоп"),
    tr!("clear", "清空", "Clear", "クリア", "지우기", "Effacer", "Leeren", "Limpiar", "Очистить"),
    tr!("close", "关闭", "Close", "閉じる", "닫기", "Fermer", "Schließen", "Cerrar", "Закрыть"),
    tr!("apply", "应用", "Apply", "適用", "적용", "Appliquer", "Anwenden", "Aplicar", "Применить"),
    tr!("cancel", "取消", "Cancel", "キャンセル", "취소", "Annuler", "Abbrechen", "Cancelar", "Отмена"),
    tr!("install_ext", "安装扩展", "Install extension", "拡張をインストール", "확장 설치", "Installer l'extension", "Erweiterung installieren", "Instalar extensión", "Установить расширение"),
    tr!("trust_install", "信任并安装", "Trust and install", "信頼してインストール", "신뢰하고 설치", "Faire confiance", "Vertrauen und installieren", "Confiar e instalar", "Доверять и установить"),
    tr!("author", "作者", "Author", "作者", "작성자", "Auteur", "Autor", "Autor", "Автор"),
    tr!("version", "版本", "Version", "バージョン", "버전", "Version", "Version", "Versión", "Версия"),
    tr!("description", "描述", "Description", "説明", "설명", "Description", "Beschreibung", "Descripción", "Описание"),
    tr!("about", "关于", "About", "情報", "정보", "À propos", "Über", "Acerca de", "О программе"),
    tr!("unsaved", "未保存", "Unsaved", "未保存", "저장 안 됨", "Non enregistré", "Ungespeichert", "Sin guardar", "Не сохранено"),
    tr!("saved", "已保存", "Saved", "保存済み", "저장됨", "Enregistré", "Gespeichert", "Guardado", "Сохранено"),
    tr!("lines", "行", "lines", "行", "줄", "lignes", "Zeilen", "líneas", "строк"),
    tr!("recent", "最近项目", "Recent", "最近の項目", "최근 항목", "Récents", "Zuletzt", "Recientes", "Недавние"),
    tr!("refresh", "刷新", "Refresh", "更新", "새로 고침", "Actualiser", "Aktualisieren", "Actualizar", "Обновить"),
    tr!("extensions", "扩展", "Extensions", "拡張", "확장", "Extensions", "Erweiterungen", "Extensiones", "Расширения"),
    tr!("agents", "Agents", "Agents", "エージェント", "에이전트", "Agents", "Agenten", "Agentes", "Агенты"),
    tr!("working_dir", "工作目录", "Working dir", "作業ディレクトリ", "작업 폴더", "Dossier de travail", "Arbeitsverzeichnis", "Directorio de trabajo", "Рабочий каталог"),
    tr!("new_agent", "新建 Agent", "New agent", "新規エージェント", "새 에이전트", "Nouvel agent", "Neuer Agent", "Nuevo agente", "Новый агент"),
];

pub fn t(lang: Lang, key: &str) -> &'static str {
    let idx = lang as usize;
    let mut found: Option<&'static str> = None;
    for (k, vals) in TABLE.iter() {
        if *k == key {
            found = Some(vals[idx]);
            break;
        }
    }
    found.unwrap_or("?")
}
