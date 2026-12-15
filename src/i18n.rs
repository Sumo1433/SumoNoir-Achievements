// SumoNoir Achievements. Copyright (c) 2026 SumoNoir (github.com/Sumo1433). MIT License, see LICENSE.
//! The mod's own words in each language, and which language to use.
//!
//! The language is `language` in the mod's `config.ini`, or with `auto` the system's display
//! languages, which the game itself follows under larp, or English.

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Lang {
    En,
    Ru,
    Uk,
    De,
    Fr,
    Es,
    It,
    Pl,
    PtBr,
    Tr,
    ZhCn,
    ZhTw,
}

pub const ALL: [Lang; 12] =
    [Lang::En, Lang::Ru, Lang::Uk, Lang::De, Lang::Fr, Lang::Es, Lang::It, Lang::Pl, Lang::PtBr, Lang::Tr, Lang::ZhCn, Lang::ZhTw];

impl Lang {
    /// The tag the content pack's files are named by (`names.<tag>.tsv`).
    pub fn tag(self) -> &'static str {
        match self {
            Lang::En => "en",
            Lang::Ru => "ru",
            Lang::Uk => "uk",
            Lang::De => "de",
            Lang::Fr => "fr",
            Lang::Es => "es",
            Lang::It => "it",
            Lang::Pl => "pl",
            Lang::PtBr => "pt-BR",
            Lang::Tr => "tr",
            Lang::ZhCn => "zh-CN",
            Lang::ZhTw => "zh-TW",
        }
    }

    /// A tag as Windows or larp writes it (`ru-RU`, `pt_BR`, `zh-Hant-TW`, `uk`), if it is one
    /// of ours.
    pub fn from_tag(tag: &str) -> Option<Lang> {
        let t = tag.trim().replace('_', "-").to_ascii_lowercase();
        if t.is_empty() {
            return None;
        }
        let primary = t.split('-').next().unwrap_or("");
        Some(match primary {
            "en" => Lang::En,
            "ru" => Lang::Ru,
            "uk" | "ua" => Lang::Uk,
            "de" => Lang::De,
            "fr" => Lang::Fr,
            "es" => Lang::Es,
            "it" => Lang::It,
            "pl" => Lang::Pl,
            "pt" => Lang::PtBr,
            "tr" => Lang::Tr,
            "zh" => {
                if t.contains("hant") || t.contains("-tw") || t.contains("-hk") || t.contains("-mo") {
                    Lang::ZhTw
                } else {
                    Lang::ZhCn
                }
            }
            _ => return None,
        })
    }
}

/// An explicit choice: a tag we know, not `auto`/`system`/empty.
fn explicit(v: Option<&str>) -> Option<Lang> {
    let v = v?.trim();
    if v.is_empty() || v.eq_ignore_ascii_case("auto") || v.eq_ignore_ascii_case("system") {
        return None;
    }
    Lang::from_tag(v)
}

/// Picks the language: the mod's setting, then Windows' languages in preference order (the
/// game follows Windows too), then English.
pub fn choose(mod_setting: Option<&str>, system: &[String]) -> Lang {
    explicit(mod_setting)
        .or_else(|| system.iter().find_map(|t| Lang::from_tag(t)))
        .unwrap_or(Lang::En)
}

pub struct TimeWords {
    pub header: &'static str,
    pub labels: [&'static str; 4],
    hour: &'static str,
    minute: &'static str,
}

impl TimeWords {
    pub fn duration(&self, ms: u64) -> String {
        let minutes = ms / 60_000;
        format!("{} {} {:02} {}", minutes / 60, self.hour, minutes % 60, self.minute)
    }

    pub fn summary(&self, ms: u64) -> String {
        format!("{} {}", self.header, self.duration(ms))
    }
}

pub fn time_words(lang: Lang) -> TimeWords {
    use Lang::*;
    let (header, total, jason, lucia, together, hour, minute) = match lang {
        En => ("Time played:", "Total", "Jason", "Lucia", "Together", "h", "min"),
        Ru => ("В игре:", "Всего", "За Джейсона", "За Люсию", "Вместе", "ч", "мин"),
        Uk => ("У грі:", "Усього", "За Джейсона", "За Люсію", "Разом", "год", "хв"),
        De => ("Spielzeit:", "Gesamt", "Als Jason", "Als Lucia", "Zusammen", "Std.", "Min."),
        Fr => ("Temps de jeu :", "Total", "Avec Jason", "Avec Lucia", "Ensemble", "h", "min"),
        Es => ("Tiempo de juego:", "Total", "Con Jason", "Con Lucia", "Juntos", "h", "min"),
        It => ("Tempo di gioco:", "Totale", "Con Jason", "Con Lucia", "Insieme", "h", "min"),
        Pl => ("Czas gry:", "Łącznie", "Jako Jason", "Jako Lucia", "Razem", "godz.", "min"),
        PtBr => ("Tempo de jogo:", "Total", "Com Jason", "Com Lucia", "Juntos", "h", "min"),
        Tr => ("Oyun süresi:", "Toplam", "Jason ile", "Lucia ile", "Birlikte", "sa", "dk"),
        ZhCn => ("游戏时间：", "总计", "杰森", "露西娅", "共同游玩", "小时", "分钟"),
        ZhTw => ("遊戲時間：", "總計", "傑森", "露西亞", "共同遊玩", "小時", "分鐘"),
    };
    TimeWords { header, labels: [total, jason, lucia, together], hour, minute }
}

#[test]
fn time_in_game() {
    assert_eq!(time_words(Lang::Ru).summary(310306611), "В игре: 86 ч 11 мин");
    for lang in ALL {
        assert!(time_words(lang).duration(3600000).contains("00"));
    }
}

/// Every piece of text the mod shows.
pub struct Words {
    pub title: &'static str,
    pub trophies: &'static str,
    pub trophy_toast: &'static str,
    pub unlocked_toast: &'static str,
    /// "{n} of {m}"
    pub n_of_m: &'static str,
    pub all: &'static str,
    pub recent: &'static str,
    pub unlocked: &'static str,
    pub locked: &'static str,
    pub hidden_name: &'static str,
    pub hidden_desc: &'static str,
    /// "Achievement {n}" when the content pack has no name for it
    pub numbered: &'static str,
    pub empty: &'static str,
    pub hint_close: &'static str,
    pub hint_pages: &'static str,
    pub hint_filter: &'static str,
    /// "Page {n} / {m}"
    pub page: &'static str,
    pub no_pack: &'static str,
}

pub fn words(l: Lang) -> &'static Words {
    match l {
        Lang::En => &EN,
        Lang::Ru => &RU,
        Lang::Uk => &UK,
        Lang::De => &DE,
        Lang::Fr => &FR,
        Lang::Es => &ES,
        Lang::It => &IT,
        Lang::Pl => &PL,
        Lang::PtBr => &PT,
        Lang::Tr => &TR,
        Lang::ZhCn => &ZH_CN,
        Lang::ZhTw => &ZH_TW,
    }
}

/// `pattern` with `{n}` and `{m}` filled in.
pub fn fill(pattern: &str, n: impl ToString, m: impl ToString) -> String {
    pattern.replace("{n}", &n.to_string()).replace("{m}", &m.to_string())
}

/// A unix time as a calendar date, in the order the language writes dates.
pub fn date(l: Lang, unix: u64) -> String {
    let (y, m, d) = civil(unix / 86400);
    match l {
        Lang::En | Lang::ZhCn | Lang::ZhTw => format!("{y}-{m:02}-{d:02}"),
        Lang::Fr | Lang::Es | Lang::It | Lang::PtBr => format!("{d:02}/{m:02}/{y}"),
        _ => format!("{d:02}.{m:02}.{y}"),
    }
}

/// Days since 1970-01-01 as (year, month, day), proleptic Gregorian.
fn civil(days: u64) -> (i64, u32, u32) {
    let z = days as i64 + 719_468;
    let era = z.div_euclid(146_097);
    let doe = z - era * 146_097;
    let yoe = (doe - doe / 1460 + doe / 36524 - doe / 146_096) / 365;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let d = (doy - (153 * mp + 2) / 5 + 1) as u32;
    let m = if mp < 10 { mp + 3 } else { mp - 9 } as u32;
    let y = yoe + era * 400 + if m <= 2 { 1 } else { 0 };
    (y, m, d)
}

static EN: Words = Words {
    title: "Achievements",
    trophies: "Trophies",
    trophy_toast: "You earned a trophy!",
    unlocked_toast: "Achievement unlocked",
    n_of_m: "{n} of {m}",
    all: "All",
    recent: "Recently unlocked",
    unlocked: "Unlocked",
    locked: "Locked",
    hidden_name: "Hidden achievement",
    hidden_desc: "Keep playing to reveal it",
    numbered: "Achievement {n}",
    empty: "Nothing here yet",
    hint_close: "close",
    hint_pages: "pages",
    hint_filter: "filter",
    page: "Page {n} / {m}",
    no_pack: "no names: put the pack in mods\\achievements",
};
static RU: Words = Words {
    title: "Достижения",
    trophies: "Призы",
    trophy_toast: "Вы получили приз!",
    unlocked_toast: "Достижение получено",
    n_of_m: "{n} из {m}",
    all: "Все",
    recent: "Последние полученные",
    unlocked: "Получено",
    locked: "Не получено",
    hidden_name: "Скрытое достижение",
    hidden_desc: "Продолжайте играть, чтобы открыть",
    numbered: "Достижение {n}",
    empty: "Здесь пока пусто",
    hint_close: "закрыть",
    hint_pages: "листать",
    hint_filter: "фильтр",
    page: "Стр. {n} / {m}",
    no_pack: "нет названий: положите пакет в mods\\achievements",
};
static UK: Words = Words {
    title: "Досягнення",
    trophies: "Трофеї",
    trophy_toast: "Ви отримали трофей!",
    unlocked_toast: "Досягнення отримано",
    n_of_m: "{n} з {m}",
    all: "Усі",
    recent: "Нещодавно отримані",
    unlocked: "Отримано",
    locked: "Не отримано",
    hidden_name: "Приховане досягнення",
    hidden_desc: "Грайте далі, щоб відкрити",
    numbered: "Досягнення {n}",
    empty: "Тут поки порожньо",
    hint_close: "закрити",
    hint_pages: "гортати",
    hint_filter: "фільтр",
    page: "Стор. {n} / {m}",
    no_pack: "немає назв: покладіть пакет у mods\\achievements",
};
static DE: Words = Words {
    title: "Erfolge",
    trophies: "Trophäen",
    trophy_toast: "Du hast eine Trophäe erhalten!",
    unlocked_toast: "Erfolg freigeschaltet",
    n_of_m: "{n} von {m}",
    all: "Alle",
    recent: "Zuletzt freigeschaltet",
    unlocked: "Freigeschaltet",
    locked: "Gesperrt",
    hidden_name: "Geheimer Erfolg",
    hidden_desc: "Spiel weiter, um ihn aufzudecken",
    numbered: "Erfolg {n}",
    empty: "Hier ist noch nichts",
    hint_close: "schließen",
    hint_pages: "blättern",
    hint_filter: "Filter",
    page: "Seite {n} / {m}",
    no_pack: "keine Namen: Paket nach mods\\achievements legen",
};
static FR: Words = Words {
    title: "Succès",
    trophies: "Trophées",
    trophy_toast: "Vous avez obtenu un trophée !",
    unlocked_toast: "Succès débloqué",
    n_of_m: "{n} sur {m}",
    all: "Tous",
    recent: "Débloqués récemment",
    unlocked: "Débloqués",
    locked: "Verrouillés",
    hidden_name: "Succès secret",
    hidden_desc: "Continuez à jouer pour le révéler",
    numbered: "Succès {n}",
    empty: "Rien pour l'instant",
    hint_close: "fermer",
    hint_pages: "pages",
    hint_filter: "filtre",
    page: "Page {n} / {m}",
    no_pack: "pas de noms : mettez le pack dans mods\\achievements",
};
static ES: Words = Words {
    title: "Logros",
    trophies: "Trofeos",
    trophy_toast: "¡Has ganado un trofeo!",
    unlocked_toast: "Logro desbloqueado",
    n_of_m: "{n} de {m}",
    all: "Todos",
    recent: "Desbloqueados recientemente",
    unlocked: "Desbloqueados",
    locked: "Bloqueados",
    hidden_name: "Logro secreto",
    hidden_desc: "Sigue jugando para descubrirlo",
    numbered: "Logro {n}",
    empty: "Aún no hay nada",
    hint_close: "cerrar",
    hint_pages: "páginas",
    hint_filter: "filtro",
    page: "Pág. {n} / {m}",
    no_pack: "sin nombres: pon el paquete en mods\\achievements",
};
static IT: Words = Words {
    title: "Obiettivi",
    trophies: "Trofei",
    trophy_toast: "Hai ottenuto un trofeo!",
    unlocked_toast: "Obiettivo sbloccato",
    n_of_m: "{n} su {m}",
    all: "Tutti",
    recent: "Sbloccati di recente",
    unlocked: "Sbloccati",
    locked: "Bloccati",
    hidden_name: "Obiettivo segreto",
    hidden_desc: "Continua a giocare per scoprirlo",
    numbered: "Obiettivo {n}",
    empty: "Ancora niente",
    hint_close: "chiudi",
    hint_pages: "pagine",
    hint_filter: "filtro",
    page: "Pag. {n} / {m}",
    no_pack: "nessun nome: metti il pacchetto in mods\\achievements",
};
static PL: Words = Words {
    title: "Osiągnięcia",
    trophies: "Trofea",
    trophy_toast: "Zdobyto trofeum!",
    unlocked_toast: "Odblokowano osiągnięcie",
    n_of_m: "{n} z {m}",
    all: "Wszystkie",
    recent: "Ostatnio odblokowane",
    unlocked: "Odblokowane",
    locked: "Zablokowane",
    hidden_name: "Ukryte osiągnięcie",
    hidden_desc: "Graj dalej, aby je odkryć",
    numbered: "Osiągnięcie {n}",
    empty: "Na razie pusto",
    hint_close: "zamknij",
    hint_pages: "strony",
    hint_filter: "filtr",
    page: "Str. {n} / {m}",
    no_pack: "brak nazw: umieść pakiet w mods\\achievements",
};
static PT: Words = Words {
    title: "Conquistas",
    trophies: "Troféus",
    trophy_toast: "Você ganhou um troféu!",
    unlocked_toast: "Conquista desbloqueada",
    n_of_m: "{n} de {m}",
    all: "Todas",
    recent: "Desbloqueadas recentemente",
    unlocked: "Desbloqueadas",
    locked: "Bloqueadas",
    hidden_name: "Conquista secreta",
    hidden_desc: "Continue jogando para revelá-la",
    numbered: "Conquista {n}",
    empty: "Nada por aqui ainda",
    hint_close: "fechar",
    hint_pages: "páginas",
    hint_filter: "filtro",
    page: "Pág. {n} / {m}",
    no_pack: "sem nomes: coloque o pacote em mods\\achievements",
};
static TR: Words = Words {
    title: "Başarımlar",
    trophies: "Kupalar",
    trophy_toast: "Bir kupa kazandın!",
    unlocked_toast: "Başarım açıldı",
    n_of_m: "{n} / {m}",
    all: "Tümü",
    recent: "Son açılanlar",
    unlocked: "Açılanlar",
    locked: "Kilitli",
    hidden_name: "Gizli başarım",
    hidden_desc: "Açmak için oynamaya devam et",
    numbered: "Başarım {n}",
    empty: "Henüz bir şey yok",
    hint_close: "kapat",
    hint_pages: "sayfa",
    hint_filter: "filtre",
    page: "Sayfa {n} / {m}",
    no_pack: "ad yok: paketi mods\\achievements içine koyun",
};
static ZH_CN: Words = Words {
    title: "成就",
    trophies: "奖杯",
    trophy_toast: "您获得了一个奖杯！",
    unlocked_toast: "成就已解锁",
    n_of_m: "{n} / {m}",
    all: "全部",
    recent: "最近解锁",
    unlocked: "已解锁",
    locked: "未解锁",
    hidden_name: "隐藏成就",
    hidden_desc: "继续游戏以揭晓",
    numbered: "成就 {n}",
    empty: "这里还没有内容",
    hint_close: "关闭",
    hint_pages: "翻页",
    hint_filter: "筛选",
    page: "第 {n} / {m} 页",
    no_pack: "无名称：请把名称包放到 mods\\achievements",
};
static ZH_TW: Words = Words {
    title: "成就",
    trophies: "獎盃",
    trophy_toast: "您獲得了一個獎盃！",
    unlocked_toast: "成就已解鎖",
    n_of_m: "{n} / {m}",
    all: "全部",
    recent: "最近解鎖",
    unlocked: "已解鎖",
    locked: "未解鎖",
    hidden_name: "隱藏成就",
    hidden_desc: "繼續遊戲以揭曉",
    numbered: "成就 {n}",
    empty: "這裡還沒有內容",
    hint_close: "關閉",
    hint_pages: "翻頁",
    hint_filter: "篩選",
    page: "第 {n} / {m} 頁",
    no_pack: "無名稱：請把名稱包放到 mods\\achievements",
};

impl Lang {
    /// The language's own name, for the settings.
    pub fn native(self) -> &'static str {
        match self {
            Lang::En => "English",
            Lang::Ru => "Русский",
            Lang::Uk => "Українська",
            Lang::De => "Deutsch",
            Lang::Fr => "Français",
            Lang::Es => "Español",
            Lang::It => "Italiano",
            Lang::Pl => "Polski",
            Lang::PtBr => "Português (Brasil)",
            Lang::Tr => "Türkçe",
            Lang::ZhCn => "简体中文",
            Lang::ZhTw => "繁體中文",
        }
    }
}

/// The settings page's words.
pub struct SetWords {
    pub settings: &'static str,
    pub hint_choose: &'static str,
    pub hint_change: &'static str,
    pub hint_do: &'static str,
    pub theme: &'static str,
    pub theme_own: &'static str,
    pub language: &'static str,
    pub lang_auto: &'static str,
    pub place: &'static str,
    /// auto, top left, top, top right, bottom left, bottom, bottom right
    pub places: [&'static str; 7],
    pub time: &'static str,
    /// "{n} s"
    pub seconds: &'static str,
    pub size: &'static str,
    pub sound: &'static str,
    pub on: &'static str,
    pub off: &'static str,
    pub volume: &'static str,
    pub hidden: &'static str,
    pub key: &'static str,
    /// while the list key is being recorded
    pub key_press: &'static str,
    pub key_taken: &'static str,
    pub pad: &'static str,
    /// while the pad buttons are being recorded
    pub pad_press: &'static str,
    pub pad_taken: &'static str,
    pub test_notification: &'static str,
    pub show_sample: &'static str,
    pub reset: &'static str,
    pub reset_do: &'static str,
    pub reset_ask: &'static str,
    pub reset_done: &'static str,
    pub restore: &'static str,
    pub restore_do: &'static str,
    pub restore_none: &'static str,
    pub restore_done: &'static str,
}

pub fn settings_words(l: Lang) -> &'static SetWords {
    match l {
        Lang::En => &SET_EN,
        Lang::Ru => &SET_RU,
        Lang::Uk => &SET_UK,
        Lang::De => &SET_DE,
        Lang::Fr => &SET_FR,
        Lang::Es => &SET_ES,
        Lang::It => &SET_IT,
        Lang::Pl => &SET_PL,
        Lang::PtBr => &SET_PT,
        Lang::Tr => &SET_TR,
        Lang::ZhCn => &SET_ZH_CN,
        Lang::ZhTw => &SET_ZH_TW,
    }
}

static SET_EN: SetWords = SetWords {
    settings: "Settings",
    hint_choose: "choose",
    hint_change: "change",
    hint_do: "do",
    theme: "Theme",
    theme_own: "Vice City Neon",
    language: "Language",
    lang_auto: "As Windows",
    place: "Toast position",
    places: ["Theme's own", "Top left", "Top", "Top right", "Bottom left", "Bottom", "Bottom right"],
    time: "Toast time",
    seconds: "{n} s",
    size: "Size",
    sound: "Sound",
    on: "On",
    off: "Off",
    volume: "Volume",
    hidden: "Show hidden achievements",
    key: "List key",
    pad: "Pad buttons",
    pad_press: "Hold 2 or 3 pad buttons together, then let go. Esc: cancel",
    pad_taken: "Needs 2 or 3 buttons the game and larp do not use together (L3+R3, LB+RB+View)",
    key_press: "Press a key or up to three keys together. Esc: cancel",
    key_taken: "That key is taken by the list or by larp: add Ctrl, Shift or Alt",
    test_notification: "Test notification",
    show_sample: "Show",
    reset: "Reset progress",
    reset_do: "Reset",
    reset_ask: "Press again to clear progress. A copy is kept; loading an old save brings it back quietly.",
    reset_done: "Progress cleared. A copy is in progress.backup files.",
    restore: "Bring back progress",
    restore_do: "Bring back",
    restore_none: "No copy to bring back.",
    restore_done: "Progress is back from the last copy.",
};

static SET_RU: SetWords = SetWords {
    settings: "Настройки",
    hint_choose: "выбрать",
    hint_change: "изменить",
    hint_do: "выполнить",
    theme: "Тема",
    theme_own: "Неон Вайс-Сити",
    language: "Язык",
    lang_auto: "Как в Windows",
    place: "Место плашки",
    places: ["Как в теме", "Слева сверху", "Сверху", "Справа сверху", "Слева снизу", "Снизу", "Справа снизу"],
    time: "Время плашки",
    seconds: "{n} с",
    size: "Размер",
    sound: "Звук",
    on: "Вкл",
    off: "Выкл",
    volume: "Громкость",
    hidden: "Показывать скрытые достижения",
    key: "Клавиша списка",
    pad: "Кнопки геймпада",
    pad_press: "Зажмите 2 или 3 кнопки геймпада вместе и отпустите. Esc: отмена",
    pad_taken: "Нужно 2 или 3 кнопки, которые вместе не заняты игрой и larp (L3+R3, LB+RB+View)",
    key_press: "Нажмите клавишу или до трёх клавиш вместе. Esc: отмена",
    key_taken: "Эта клавиша занята списком или larp: добавьте Ctrl, Shift или Alt",
    test_notification: "Проверить уведомление",
    show_sample: "Показать",
    reset: "Сбросить прогресс",
    reset_do: "Сбросить",
    reset_ask: "Нажмите ещё раз, чтобы стереть прогресс. Копия останется; старый сейв вернёт его без плашек.",
    reset_done: "Прогресс сброшен. Копия лежит в файле progress.backup.",
    restore: "Вернуть прогресс",
    restore_do: "Вернуть",
    restore_none: "Копии для возврата нет.",
    restore_done: "Прогресс возвращён из последней копии.",
};

static SET_UK: SetWords = SetWords {
    settings: "Налаштування",
    hint_choose: "вибрати",
    hint_change: "змінити",
    hint_do: "виконати",
    theme: "Тема",
    theme_own: "Неон Вайс-Сіті",
    language: "Мова",
    lang_auto: "Як у Windows",
    place: "Місце плашки",
    places: ["Як у темі", "Ліворуч угорі", "Угорі", "Праворуч угорі", "Ліворуч унизу", "Унизу", "Праворуч унизу"],
    time: "Час плашки",
    seconds: "{n} с",
    size: "Розмір",
    sound: "Звук",
    on: "Увімк",
    off: "Вимк",
    volume: "Гучність",
    hidden: "Показувати приховані досягнення",
    key: "Клавіша списку",
    pad: "Кнопки геймпада",
    pad_press: "Затисніть 2 або 3 кнопки геймпада разом і відпустіть. Esc: скасувати",
    pad_taken: "Потрібно 2 або 3 кнопки, які разом не зайняті грою і larp (L3+R3, LB+RB+View)",
    key_press: "Натисніть клавішу або до трьох клавіш разом. Esc: скасувати",
    key_taken: "Цю клавішу зайняв список або larp: додайте Ctrl, Shift або Alt",
    test_notification: "Перевірити сповіщення",
    show_sample: "Показати",
    reset: "Скинути прогрес",
    reset_do: "Скинути",
    reset_ask: "Натисніть ще раз, щоб стерти прогрес. Копія залишиться; старе збереження поверне його без плашок.",
    reset_done: "Прогрес скинуто. Копія лежить у файлі progress.backup.",
    restore: "Повернути прогрес",
    restore_do: "Повернути",
    restore_none: "Копії для повернення немає.",
    restore_done: "Прогрес повернуто з останньої копії.",
};

static SET_DE: SetWords = SetWords {
    settings: "Einstellungen",
    hint_choose: "wählen",
    hint_change: "ändern",
    hint_do: "ausführen",
    theme: "Design",
    theme_own: "Vice City Neon",
    language: "Sprache",
    lang_auto: "Wie Windows",
    place: "Position der Meldung",
    places: ["Wie im Design", "Oben links", "Oben", "Oben rechts", "Unten links", "Unten", "Unten rechts"],
    time: "Anzeigedauer",
    seconds: "{n} s",
    size: "Größe",
    sound: "Ton",
    on: "An",
    off: "Aus",
    volume: "Lautstärke",
    hidden: "Geheime Erfolge zeigen",
    key: "Taste der Liste",
    pad: "Controller-Tasten",
    pad_press: "2 oder 3 Controller-Tasten zusammen halten, dann loslassen. Esc: abbrechen",
    pad_taken: "Nötig sind 2 oder 3 Tasten, die Spiel und larp nicht zusammen nutzen (L3+R3, LB+RB+View)",
    key_press: "Eine Taste oder bis zu drei zusammen drücken. Esc: abbrechen",
    key_taken: "Diese Taste nutzt die Liste oder larp: Strg, Shift oder Alt dazunehmen",
    test_notification: "Benachrichtigung testen",
    show_sample: "Anzeigen",
    reset: "Fortschritt zurücksetzen",
    reset_do: "Zurücksetzen",
    reset_ask: "Erneut drücken, um den Fortschritt zu löschen. Eine Kopie bleibt; ein alter Spielstand bringt ihn still zurück.",
    reset_done: "Fortschritt gelöscht. Eine Kopie liegt in progress.backup.",
    restore: "Fortschritt zurückholen",
    restore_do: "Zurückholen",
    restore_none: "Keine Kopie vorhanden.",
    restore_done: "Fortschritt aus der letzten Kopie zurückgeholt.",
};

static SET_FR: SetWords = SetWords {
    settings: "Réglages",
    hint_choose: "choisir",
    hint_change: "modifier",
    hint_do: "valider",
    theme: "Thème",
    theme_own: "Néon Vice City",
    language: "Langue",
    lang_auto: "Comme Windows",
    place: "Position de l'alerte",
    places: ["Celle du thème", "En haut à gauche", "En haut", "En haut à droite", "En bas à gauche", "En bas", "En bas à droite"],
    time: "Durée de l'alerte",
    seconds: "{n} s",
    size: "Taille",
    sound: "Son",
    on: "Activé",
    off: "Désactivé",
    volume: "Volume",
    hidden: "Afficher les succès secrets",
    key: "Touche de la liste",
    pad: "Boutons de manette",
    pad_press: "Maintenez 2 ou 3 boutons ensemble, puis relâchez. Échap : annuler",
    pad_taken: "Il faut 2 ou 3 boutons que le jeu et larp n'utilisent pas ensemble (L3+R3, LB+RB+View)",
    key_press: "Appuyez sur une touche ou jusqu'à trois ensemble. Échap : annuler",
    key_taken: "Touche prise par la liste ou larp : ajoutez Ctrl, Maj ou Alt",
    test_notification: "Tester la notification",
    show_sample: "Afficher",
    reset: "Réinitialiser",
    reset_do: "Réinitialiser",
    reset_ask: "Appuyez encore pour effacer la progression. Une copie est gardée ; une ancienne sauvegarde la ramène sans alertes.",
    reset_done: "Progression effacée. Une copie est dans progress.backup.",
    restore: "Récupérer la progression",
    restore_do: "Récupérer",
    restore_none: "Aucune copie à récupérer.",
    restore_done: "Progression récupérée depuis la dernière copie.",
};

static SET_ES: SetWords = SetWords {
    settings: "Ajustes",
    hint_choose: "elegir",
    hint_change: "cambiar",
    hint_do: "hacer",
    theme: "Tema",
    theme_own: "Neón de Vice City",
    language: "Idioma",
    lang_auto: "Como Windows",
    place: "Posición del aviso",
    places: ["La del tema", "Arriba a la izquierda", "Arriba", "Arriba a la derecha", "Abajo a la izquierda", "Abajo", "Abajo a la derecha"],
    time: "Duración del aviso",
    seconds: "{n} s",
    size: "Tamaño",
    sound: "Sonido",
    on: "Sí",
    off: "No",
    volume: "Volumen",
    hidden: "Mostrar logros ocultos",
    key: "Tecla de la lista",
    pad: "Botones del mando",
    pad_press: "Mantén 2 o 3 botones del mando a la vez y suelta. Esc: cancelar",
    pad_taken: "Hacen falta 2 o 3 botones que el juego y larp no usen juntos (L3+R3, LB+RB+View)",
    key_press: "Pulsa una tecla o hasta tres a la vez. Esc: cancelar",
    key_taken: "La lista o larp usan esa tecla: añade Ctrl, Shift o Alt",
    test_notification: "Probar notificación",
    show_sample: "Mostrar",
    reset: "Borrar progreso",
    reset_do: "Borrar",
    reset_ask: "Pulsa otra vez para borrar el progreso. Queda una copia; una partida antigua lo recupera sin avisos.",
    reset_done: "Progreso borrado. Hay una copia en progress.backup.",
    restore: "Recuperar progreso",
    restore_do: "Recuperar",
    restore_none: "No hay copia que recuperar.",
    restore_done: "Progreso recuperado de la última copia.",
};

static SET_IT: SetWords = SetWords {
    settings: "Impostazioni",
    hint_choose: "scegli",
    hint_change: "cambia",
    hint_do: "esegui",
    theme: "Tema",
    theme_own: "Neon Vice City",
    language: "Lingua",
    lang_auto: "Come Windows",
    place: "Posizione dell'avviso",
    places: ["Quella del tema", "In alto a sinistra", "In alto", "In alto a destra", "In basso a sinistra", "In basso", "In basso a destra"],
    time: "Durata dell'avviso",
    seconds: "{n} s",
    size: "Dimensione",
    sound: "Suono",
    on: "Sì",
    off: "No",
    volume: "Volume",
    hidden: "Mostra obiettivi segreti",
    key: "Tasto della lista",
    pad: "Tasti del controller",
    pad_press: "Tieni premuti 2 o 3 tasti insieme, poi rilascia. Esc: annulla",
    pad_taken: "Servono 2 o 3 tasti che il gioco e larp non usano insieme (L3+R3, LB+RB+View)",
    key_press: "Premi un tasto o fino a tre insieme. Esc: annulla",
    key_taken: "Tasto già usato dalla lista o da larp: aggiungi Ctrl, Shift o Alt",
    test_notification: "Prova notifica",
    show_sample: "Mostra",
    reset: "Azzera progressi",
    reset_do: "Azzera",
    reset_ask: "Premi di nuovo per cancellare i progressi. Resta una copia; un vecchio salvataggio li riporta senza avvisi.",
    reset_done: "Progressi azzerati. Una copia è in progress.backup.",
    restore: "Recupera progressi",
    restore_do: "Recupera",
    restore_none: "Nessuna copia da recuperare.",
    restore_done: "Progressi recuperati dall'ultima copia.",
};

static SET_PL: SetWords = SetWords {
    settings: "Ustawienia",
    hint_choose: "wybierz",
    hint_change: "zmień",
    hint_do: "wykonaj",
    theme: "Motyw",
    theme_own: "Neon Vice City",
    language: "Język",
    lang_auto: "Jak w Windows",
    place: "Miejsce powiadomienia",
    places: ["Jak w motywie", "Lewy górny róg", "U góry", "Prawy górny róg", "Lewy dolny róg", "Na dole", "Prawy dolny róg"],
    time: "Czas powiadomienia",
    seconds: "{n} s",
    size: "Rozmiar",
    sound: "Dźwięk",
    on: "Wł.",
    off: "Wył.",
    volume: "Głośność",
    hidden: "Pokazuj ukryte osiągnięcia",
    key: "Klawisz listy",
    pad: "Przyciski pada",
    pad_press: "Przytrzymaj razem 2 lub 3 przyciski pada i puść. Esc: anuluj",
    pad_taken: "Potrzeba 2 lub 3 przycisków, których gra i larp nie używają razem (L3+R3, LB+RB+View)",
    key_press: "Naciśnij klawisz lub do trzech naraz. Esc: anuluj",
    key_taken: "Ten klawisz zajmuje lista lub larp: dodaj Ctrl, Shift lub Alt",
    test_notification: "Przetestuj powiadomienie",
    show_sample: "Pokaż",
    reset: "Wyzeruj postęp",
    reset_do: "Wyzeruj",
    reset_ask: "Naciśnij ponownie, aby skasować postęp. Kopia zostaje; stary zapis przywróci go bez powiadomień.",
    reset_done: "Postęp wyzerowany. Kopia jest w pliku progress.backup.",
    restore: "Przywróć postęp",
    restore_do: "Przywróć",
    restore_none: "Brak kopii do przywrócenia.",
    restore_done: "Postęp przywrócony z ostatniej kopii.",
};

static SET_PT: SetWords = SetWords {
    settings: "Configurações",
    hint_choose: "escolher",
    hint_change: "mudar",
    hint_do: "fazer",
    theme: "Tema",
    theme_own: "Neon Vice City",
    language: "Idioma",
    lang_auto: "Como o Windows",
    place: "Posição do aviso",
    places: ["A do tema", "Em cima à esquerda", "Em cima", "Em cima à direita", "Embaixo à esquerda", "Embaixo", "Embaixo à direita"],
    time: "Duração do aviso",
    seconds: "{n} s",
    size: "Tamanho",
    sound: "Som",
    on: "Ligado",
    off: "Desligado",
    volume: "Volume",
    hidden: "Mostrar conquistas secretas",
    key: "Tecla da lista",
    pad: "Botões do controle",
    pad_press: "Segure 2 ou 3 botões juntos e solte. Esc: cancelar",
    pad_taken: "São precisos 2 ou 3 botões que o jogo e o larp não usam juntos (L3+R3, LB+RB+View)",
    key_press: "Aperte uma tecla ou até três juntas. Esc: cancelar",
    key_taken: "A lista ou o larp usam essa tecla: adicione Ctrl, Shift ou Alt",
    test_notification: "Testar notificação",
    show_sample: "Mostrar",
    reset: "Zerar progresso",
    reset_do: "Zerar",
    reset_ask: "Aperte de novo para apagar o progresso. Fica uma cópia; um save antigo o traz de volta sem avisos.",
    reset_done: "Progresso zerado. Há uma cópia em progress.backup.",
    restore: "Recuperar progresso",
    restore_do: "Recuperar",
    restore_none: "Não há cópia para recuperar.",
    restore_done: "Progresso recuperado da última cópia.",
};

static SET_TR: SetWords = SetWords {
    settings: "Ayarlar",
    hint_choose: "seç",
    hint_change: "değiştir",
    hint_do: "uygula",
    theme: "Tema",
    theme_own: "Vice City Neon",
    language: "Dil",
    lang_auto: "Windows'taki gibi",
    place: "Bildirim yeri",
    places: ["Temanınki", "Sol üst", "Üst", "Sağ üst", "Sol alt", "Alt", "Sağ alt"],
    time: "Bildirim süresi",
    seconds: "{n} sn",
    size: "Boyut",
    sound: "Ses",
    on: "Açık",
    off: "Kapalı",
    volume: "Ses düzeyi",
    hidden: "Gizli başarımları göster",
    key: "Liste tuşu",
    pad: "Kumanda tuşları",
    pad_press: "2 ya da 3 kumanda tuşunu birlikte basılı tutup bırakın. Esc: iptal",
    pad_taken: "Oyunun ve larp'ın birlikte kullanmadığı 2 ya da 3 tuş gerekir (L3+R3, LB+RB+View)",
    key_press: "Bir tuşa ya da birlikte en çok üç tuşa basın. Esc: iptal",
    key_taken: "Bu tuşu liste ya da larp kullanıyor: Ctrl, Shift ya da Alt ekleyin",
    test_notification: "Bildirimi dene",
    show_sample: "Göster",
    reset: "İlerlemeyi sıfırla",
    reset_do: "Sıfırla",
    reset_ask: "İlerlemeyi silmek için tekrar basın. Bir kopya kalır; eski bir kayıt onu sessizce geri getirir.",
    reset_done: "İlerleme sıfırlandı. Kopyası progress.backup dosyasında.",
    restore: "İlerlemeyi geri getir",
    restore_do: "Geri getir",
    restore_none: "Geri getirilecek kopya yok.",
    restore_done: "İlerleme son kopyadan geri getirildi.",
};

static SET_ZH_CN: SetWords = SetWords {
    settings: "设置",
    hint_choose: "选择",
    hint_change: "更改",
    hint_do: "执行",
    theme: "主题",
    theme_own: "罪城霓虹",
    language: "语言",
    lang_auto: "跟随 Windows",
    place: "通知位置",
    places: ["跟随主题", "左上", "上方", "右上", "左下", "下方", "右下"],
    time: "通知时长",
    seconds: "{n} 秒",
    size: "大小",
    sound: "声音",
    on: "开",
    off: "关",
    volume: "音量",
    hidden: "显示隐藏成就",
    key: "列表按键",
    pad: "手柄按键",
    pad_press: "同时按住 2 或 3 个手柄按键后松开。Esc：取消",
    pad_taken: "需要 2 或 3 个游戏和 larp 未组合使用的按键（L3+R3、LB+RB+View）",
    key_press: "按一个键，或同时按最多三个键。Esc：取消",
    key_taken: "该键已被列表或 larp 占用：请加上 Ctrl、Shift 或 Alt",
    test_notification: "测试通知",
    show_sample: "显示",
    reset: "重置进度",
    reset_do: "重置",
    reset_ask: "再按一次清除进度。会保留副本；读取旧存档会静默恢复进度。",
    reset_done: "进度已清除。副本在 progress.backup 文件中。",
    restore: "恢复进度",
    restore_do: "恢复",
    restore_none: "没有可恢复的副本。",
    restore_done: "已从最近的副本恢复进度。",
};

static SET_ZH_TW: SetWords = SetWords {
    settings: "設定",
    hint_choose: "選擇",
    hint_change: "變更",
    hint_do: "執行",
    theme: "主題",
    theme_own: "罪城霓虹",
    language: "語言",
    lang_auto: "跟隨 Windows",
    place: "通知位置",
    places: ["跟隨主題", "左上", "上方", "右上", "左下", "下方", "右下"],
    time: "通知時長",
    seconds: "{n} 秒",
    size: "大小",
    sound: "聲音",
    on: "開",
    off: "關",
    volume: "音量",
    hidden: "顯示隱藏成就",
    key: "清單按鍵",
    pad: "手把按鍵",
    pad_press: "同時按住 2 或 3 個手把按鍵後放開。Esc：取消",
    pad_taken: "需要 2 或 3 個遊戲和 larp 未組合使用的按鍵（L3+R3、LB+RB+View）",
    key_press: "按一個鍵，或同時按最多三個鍵。Esc：取消",
    key_taken: "該鍵已被清單或 larp 佔用：請加上 Ctrl、Shift 或 Alt",
    test_notification: "測試通知",
    show_sample: "顯示",
    reset: "重設進度",
    reset_do: "重設",
    reset_ask: "再按一次清除進度。會保留副本；讀取舊存檔會靜默恢復進度。",
    reset_done: "進度已清除。副本在 progress.backup 檔案中。",
    restore: "恢復進度",
    restore_do: "恢復",
    restore_none: "沒有可恢復的副本。",
    restore_done: "已從最近的副本恢復進度。",
};

/// The 100% tab's words.
pub struct HundredWords {
    pub completion: &'static str,
    /// "{n}" the save's title, "{m}" when it was written
    pub from_save: &'static str,
    pub no_save: &'static str,
    pub note: &'static str,
    /// In place of the save, when the share comes from the running game
    pub live: &'static str,
}

pub fn hundred_words(l: Lang) -> &'static HundredWords {
    match l {
        Lang::En => &HundredWords { completion: "Game completion", from_save: "Save: {n} · {m}", no_save: "No game save found yet: the share shows after the first save.", note: "? means the mod cannot read it yet, + means at least that many. Lines as in the game's checklist (data: GTABase).", live: "Now in the game" },
        Lang::Ru => &HundredWords { completion: "Прохождение игры", from_save: "Сохранение: {n} · {m}", no_save: "Сохранение игры пока не найдено: процент появится после первого сохранения.", note: "? значит, что мод пока не может это прочитать, + значит «не меньше». Пункты как в чек-листе игры (данные: GTABase).", live: "Сейчас в игре" },
        Lang::Uk => &HundredWords { completion: "Проходження гри", from_save: "Збереження: {n} · {m}", no_save: "Збереження гри ще не знайдено: відсоток з’явиться після першого збереження.", note: "? означає, що мод поки не може це прочитати, + означає «не менше». Пункти як у чек-листі гри (дані: GTABase).", live: "Зараз у грі" },
        Lang::De => &HundredWords { completion: "Spielfortschritt", from_save: "Spielstand: {n} · {m}", no_save: "Noch kein Spielstand gefunden: der Anteil erscheint nach dem ersten Speichern.", note: "? heißt, der Mod kann es noch nicht lesen, + heißt mindestens so viele. Punkte wie in der Checkliste des Spiels (Daten: GTABase).", live: "Gerade im Spiel" },
        Lang::Fr => &HundredWords { completion: "Progression du jeu", from_save: "Sauvegarde : {n} · {m}", no_save: "Aucune sauvegarde trouvée : le pourcentage apparaît après la première sauvegarde.", note: "? : le mod ne peut pas encore le lire, + : au moins autant. Lignes comme dans la liste du jeu (données : GTABase).", live: "En jeu maintenant" },
        Lang::Es => &HundredWords { completion: "Progreso del juego", from_save: "Partida: {n} · {m}", no_save: "Aún no hay partida guardada: el porcentaje aparece tras el primer guardado.", note: "? significa que el mod aún no puede leerlo, + significa al menos esa cantidad. Puntos como en la lista del juego (datos: GTABase).", live: "Ahora en la partida" },
        Lang::It => &HundredWords { completion: "Completamento del gioco", from_save: "Salvataggio: {n} · {m}", no_save: "Nessun salvataggio trovato: la percentuale appare dopo il primo salvataggio.", note: "? significa che la mod non può ancora leggerlo, + significa almeno tanti. Voci come nella lista del gioco (dati: GTABase).", live: "Ora in gioco" },
        Lang::Pl => &HundredWords { completion: "Ukończenie gry", from_save: "Zapis: {n} · {m}", no_save: "Nie znaleziono jeszcze zapisu gry: procent pojawi się po pierwszym zapisie.", note: "? oznacza, że mod nie umie jeszcze tego odczytać, + oznacza co najmniej tyle. Punkty jak na liście gry (dane: GTABase).", live: "Teraz w grze" },
        Lang::PtBr => &HundredWords { completion: "Progresso do jogo", from_save: "Save: {n} · {m}", no_save: "Nenhum save encontrado ainda: a porcentagem aparece depois do primeiro save.", note: "? significa que o mod ainda não consegue ler, + significa pelo menos isso. Itens como na lista do jogo (dados: GTABase).", live: "Agora no jogo" },
        Lang::Tr => &HundredWords { completion: "Oyun tamamlama", from_save: "Kayıt: {n} · {m}", no_save: "Henüz oyun kaydı yok: oran ilk kayıttan sonra görünür.", note: "? modun bunu henüz okuyamadığı, + en az bu kadar demek. Maddeler oyunun listesindeki gibi (veri: GTABase).", live: "Şu an oyunda" },
        Lang::ZhCn => &HundredWords { completion: "游戏完成度", from_save: "存档：{n} · {m}", no_save: "尚未找到游戏存档：首次存档后显示完成度。", note: "? 表示模组暂时无法读取，+ 表示至少这么多。条目与游戏的清单一致（数据：GTABase）。", live: "当前游戏" },
        Lang::ZhTw => &HundredWords { completion: "遊戲完成度", from_save: "存檔：{n} · {m}", no_save: "尚未找到遊戲存檔：首次存檔後顯示完成度。", note: "? 表示模組暫時無法讀取，+ 表示至少這麼多。項目與遊戲的清單一致（資料：GTABase）。", live: "目前遊戲" },
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn tags_from_windows_and_larp() {
        assert_eq!(Lang::from_tag("ru-RU"), Some(Lang::Ru));
        assert_eq!(Lang::from_tag("uk-UA"), Some(Lang::Uk));
        assert_eq!(Lang::from_tag("pt_BR"), Some(Lang::PtBr));
        assert_eq!(Lang::from_tag("zh-Hant-TW"), Some(Lang::ZhTw));
        assert_eq!(Lang::from_tag("zh-CN"), Some(Lang::ZhCn));
        assert_eq!(Lang::from_tag("ja-JP"), None);
        assert_eq!(Lang::from_tag(""), None);
        for l in ALL {
            assert_eq!(Lang::from_tag(l.tag()), Some(l));
        }
    }

    #[test]
    fn choice_order() {
        let sys = vec!["ja-JP".to_string(), "uk-UA".to_string(), "en-US".to_string()];
        assert_eq!(choose(None, &sys), Lang::Uk);
        assert_eq!(choose(Some("auto"), &sys), Lang::Uk);
        assert_eq!(choose(Some("en"), &sys), Lang::En);
        assert_eq!(choose(Some("xx"), &[]), Lang::En);
    }

    #[test]
    fn dates() {
        assert_eq!(date(Lang::Ru, 0), "01.01.1970");
        assert_eq!(date(Lang::En, 1_765_152_000), "2025-12-08");
        assert_eq!(date(Lang::Fr, 951_782_400), "29/02/2000");
    }

    #[test]
    fn every_language_fills_its_patterns() {
        for l in ALL {
            let w = words(l);
            assert!(!w.recent.is_empty());
            assert!(fill(w.n_of_m, 3, 54).contains("54"));
            assert!(fill(w.page, 1, 4).contains('4'));
            assert!(fill(w.numbered, 12, 0).contains("12"));
        }
    }
}

