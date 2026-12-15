// SumoNoir Achievements. Copyright (c) 2026 SumoNoir (github.com/Sumo1433). MIT License, see LICENSE.
//! The 100% tab's groups and lines in the languages other than English and Russian (those two
//! live in `saves::CHECKLIST`). Rows: the three groups, then the 35 lines in checklist order.

use crate::i18n::Lang;

/// Columns: uk, de, fr, es, it, pl, pt-BR, tr, zh-CN, zh-TW.
const ROWS: [[&str; 10]; 38] = [
    ["Сюжет і завдання", "Story & Aufgaben", "Histoire et tâches", "Historia y tareas", "Storia e incarichi", "Fabuła i zadania", "História e tarefas", "Hikâye ve görevler", "剧情与任务", "劇情與任務"],
    ["Дослідження і заняття", "Erkundung & Aktivitäten", "Exploration et activités", "Exploración y actividades", "Esplorazione e attività", "Eksploracja i aktywności", "Exploração e atividades", "Keşif ve etkinlikler", "探索与活动", "探索與活動"],
    ["Відкриття", "Entdeckungen", "Découvertes", "Descubrimientos", "Scoperte", "Odkrycia", "Descobertas", "Keşifler", "发现", "發現"],
    ["Розділи сюжету", "Story-Kapitel", "Chapitres de l'histoire", "Capítulos de la historia", "Capitoli della storia", "Rozdziały fabuły", "Capítulos da história", "Hikâye bölümleri", "剧情章节", "劇情章節"],
    ["Додаткові завдання", "Optionale Aufgaben", "Tâches facultatives", "Tareas opcionales", "Incarichi facoltativi", "Zadania opcjonalne", "Tarefas opcionais", "İsteğe bağlı görevler", "可选任务", "可選任務"],
    ["Точки банд зачищено", "Gang-Operationen ausgehoben", "Opérations de gangs nettoyées", "Operaciones de bandas desmanteladas", "Operazioni delle gang ripulite", "Rozbite operacje gangów", "Operações de gangues desmanteladas", "Temizlenen çete operasyonları", "已清除的帮派据点", "已清除的幫派據點"],
    ["Пограбування банків", "Banküberfälle", "Braquages de banques", "Atracos a bancos", "Rapine in banca", "Napady na banki", "Roubos a bancos", "Banka soygunları", "银行劫案", "銀行劫案"],
    ["Пограбування мікрокредитів", "Überfälle auf Kredithaie", "Braquages de prêteurs", "Atracos a prestamistas", "Rapine agli strozzini", "Napady na chwilówki", "Roubos a agiotas", "Tefeci soygunları", "小额贷款劫案", "小額貸款劫案"],
    ["Нальоти на вітрини", "Blitzeinbrüche", "Vols en vitrine", "Robos de escaparate", "Spaccate in vetrina", "Skoki na witryny", "Roubos de vitrine", "Vitrin soygunları", "砸窗抢劫", "砸窗搶劫"],
    ["Пограбування крамниць", "Raubüberfälle", "Braquages de magasins", "Atracos a tiendas", "Rapine ai negozi", "Napady na sklepy", "Assaltos a lojas", "Dükkân soygunları", "持械抢劫", "持械搶劫"],
    ["Збуто наркотиків", "Drogen verkauft", "Drogue écoulée", "Narcóticos vendidos", "Droga piazzata", "Upłynnione narkotyki", "Narcóticos vendidos", "Satılan uyuşturucu", "销赃毒品", "銷贓毒品"],
    ["Збуто прикрас", "Schmuck verkauft", "Bijoux écoulés", "Joyas vendidas", "Gioielli piazzati", "Upłynniona biżuteria", "Joias vendidas", "Satılan mücevher", "销赃珠宝", "銷贓珠寶"],
    ["Відмито мічених купюр", "Markierte Scheine gewaschen", "Billets marqués blanchis", "Billetes marcados blanqueados", "Banconote segnate riciclate", "Wyprane oznaczone banknoty", "Notas marcadas lavadas", "Aklanan işaretli para", "洗白标记钞票", "洗白標記鈔票"],
    ["Розкрито сховищ", "Tresore geknackt", "Coffres-forts dévalisés", "Cámaras asaltadas", "Caveau svaligiati", "Rozbite skarbce", "Cofres assaltados", "Soyulan kasalar", "洗劫金库", "洗劫金庫"],
    ["Збуто машин", "Fahrzeuge verkauft", "Véhicules écoulés", "Vehículos vendidos", "Veicoli piazzati", "Upłynnione pojazdy", "Veículos vendidos", "Satılan araçlar", "销赃载具", "銷贓載具"],
    ["Набори Кентона", "Kenton-Sets", "Ensembles de Kenton", "Juegos de Kenton", "Set di Kenton", "Zestawy Kentona", "Conjuntos do Kenton", "Kenton setleri", "肯顿套装", "肯頓套裝"],
    ["Набори карток", "Sammelkarten-Sets", "Collections de cartes", "Colecciones de cartas", "Set di carte", "Zestawy kart", "Coleções de cartas", "Koleksiyon kartı setleri", "收藏卡套组", "收藏卡套組"],
    ["Місця для WAiNK", "WAiNK-Orte", "Lieux WAiNK", "Lugares de WAiNK", "Luoghi WAiNK", "Miejsca WAiNK", "Locais do WAiNK", "WAiNK konumları", "WAiNK地点", "WAiNK地點"],
    ["Знахідки під водою", "Unterwasserfunde", "Découvertes sous-marines", "Hallazgos submarinos", "Scoperte subacquee", "Podwodne odkrycia", "Descobertas subaquáticas", "Su altı keşifleri", "水下发现", "水下發現"],
    ["Журнали, книжки й комікси", "Magazine, Bücher und Comics", "Magazines, livres et BD", "Revistas, libros y cómics", "Riviste, libri e fumetti", "Czasopisma, książki i komiksy", "Revistas, livros e quadrinhos", "Dergi, kitap ve çizgi roman", "杂志、书籍和漫画", "雜誌、書籍和漫畫"],
    ["Місця для медитації", "Meditationsorte", "Lieux de méditation", "Puntos de meditación", "Punti di meditazione", "Miejsca medytacji", "Pontos de meditação", "Meditasyon noktaları", "冥想点", "冥想點"],
    ["Кокаїнові фламінго", "Kokain-Flamingos", "Flamants à la cocaïne", "Flamencos de cocaína", "Fenicotteri di cocaina", "Kokainowe flamingi", "Flamingos de cocaína", "Kokain flamingoları", "可卡因火烈鸟", "古柯鹼紅鶴"],
    ["Особливі плейлисти", "Besondere Playlists", "Playlists uniques", "Listas únicas", "Playlist uniche", "Wyjątkowe playlisty", "Playlists únicas", "Özel çalma listeleri", "独特歌单", "獨特歌單"],
    ["Відкрито стилів", "Entdeckte Styles", "Styles découverts", "Estilos descubiertos", "Stili scoperti", "Odkryte style", "Estilos descobertos", "Keşfedilen stiller", "已发现风格", "已發現風格"],
    ["Виграно перегонів", "Gewonnene Rennen", "Courses gagnées", "Carreras ganadas", "Gare vinte", "Wygrane wyścigi", "Corridas vencidas", "Kazanılan yarışlar", "赢得的竞速", "贏得的競速"],
    ["Золото в гоночних випробуваннях", "Gold in Rennherausforderungen", "Ors en défis de course", "Oros en desafíos de carrera", "Ori nelle sfide di corsa", "Złota w wyzwaniach wyścigowych", "Ouros em desafios de corrida", "Yarış meydan okuması altınları", "竞速挑战金牌", "競速挑戰金牌"],
    ["Золото в тирах", "Gold am Schießstand", "Ors au stand de tir", "Oros en el campo de tiro", "Ori al poligono", "Złota na strzelnicy", "Ouros no estande de tiro", "Atış poligonu altınları", "靶场金牌", "靶場金牌"],
    ["Відеоігри", "Gespielte Videospiele", "Jeux vidéo joués", "Videojuegos jugados", "Videogiochi giocati", "Zagrane gry wideo", "Videogames jogados", "Oynanan video oyunları", "玩过的电子游戏", "玩過的電子遊戲"],
    ["Суперники в більярді", "Billardgegner besiegt", "Adversaires de billard battus", "Rivales de billar vencidos", "Avversari a biliardo battuti", "Pokonani rywale w bilard", "Adversários de sinuca vencidos", "Bilardoda yenilen rakipler", "击败的台球对手", "擊敗的撞球對手"],
    ["Міні-гольф", "Minigolfplätze", "Parcours de minigolf", "Campos de minigolf", "Percorsi di minigolf", "Pola do minigolfa", "Campos de minigolfe", "Mini golf parkurları", "迷你高尔夫球场", "迷你高爾夫球場"],
    ["Баскетбольні кільця", "Basketballkörbe", "Paniers de basket", "Canastas de baloncesto", "Canestri da basket", "Kosze do koszykówki", "Cestas de basquete", "Basketbol potaları", "篮球框", "籃球框"],
    ["Перегони дронів на час", "Drohnen-Zeitrennen", "Contre-la-montre en drone", "Contrarrelojes de drones", "Prove a tempo con drone", "Wyścigi dronów na czas", "Contrarrelógios de drone", "Drone zaman yarışları", "无人机计时赛", "無人機計時賽"],
    ["Трюки", "Stunts", "Cascades", "Acrobacias", "Acrobazie", "Ewolucje", "Manobras", "Akrobasiler", "特技", "特技"],
    ["Випробування", "Herausforderungen", "Défis", "Desafíos", "Sfide", "Wyzwania", "Desafios", "Meydan okumalar", "挑战", "挑戰"],
    ["Мішені Брета", "Brets Zielscheiben", "Cibles de Bret", "Dianas de Bret", "Bersagli di Bret", "Tarcze Breta", "Alvos do Bret", "Bret'in hedefleri", "布雷特的靶子", "布雷特的靶子"],
    ["Відскановано машин", "Gescannte Fahrzeuge", "Véhicules scannés", "Vehículos escaneados", "Veicoli scansionati", "Zeskanowane pojazdy", "Veículos escaneados", "Taranan araçlar", "已扫描载具", "已掃描載具"],
    ["Знайдено звичайної зброї", "Gefundene Standardwaffen", "Armes standard trouvées", "Armas estándar encontradas", "Armi standard trovate", "Znaleziona broń standardowa", "Armas padrão encontradas", "Bulunan standart silahlar", "发现的标准武器", "發現的標準武器"],
    ["Вивчено тварин", "Untersuchte Tiere", "Animaux étudiés", "Animales estudiados", "Animali studiati", "Zbadane zwierzęta", "Animais estudados", "İncelenen hayvanlar", "已研究动物", "已研究動物"],
];

fn column(lang: Lang) -> Option<usize> {
    Some(match lang {
        Lang::Uk => 0,
        Lang::De => 1,
        Lang::Fr => 2,
        Lang::Es => 3,
        Lang::It => 4,
        Lang::Pl => 5,
        Lang::PtBr => 6,
        Lang::Tr => 7,
        Lang::ZhCn => 8,
        Lang::ZhTw => 9,
        Lang::En | Lang::Ru => return None,
    })
}

/// Group 0..=2 in `lang`, `None` for English and Russian.
pub fn group(group: u8, lang: Lang) -> Option<&'static str> {
    Some(ROWS[usize::from(group.min(2))][column(lang)?])
}

/// Checklist line 0..35 in `lang`, `None` for English and Russian.
pub fn line(index: usize, lang: Lang) -> Option<&'static str> {
    let c = column(lang)?;
    ROWS.get(3 + index).map(|r| r[c])
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_language_has_every_row() {
        for lang in [Lang::Uk, Lang::De, Lang::Fr, Lang::Es, Lang::It, Lang::Pl, Lang::PtBr, Lang::Tr, Lang::ZhCn, Lang::ZhTw] {
            for g in 0..3 {
                assert!(group(g, lang).is_some_and(|s| !s.is_empty()));
            }
            for i in 0..35 {
                assert!(line(i, lang).is_some_and(|s| !s.is_empty()), "{lang:?} line {i}");
            }
        }
        assert_eq!(line(0, Lang::En), None);
        assert_eq!(line(35, Lang::De), None);
    }
}
