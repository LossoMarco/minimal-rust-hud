//! Nomi di mesi e giorni nelle lingue di `lang::LANGS`, gli stessi che usa Windows: mesi interi e brevi (come si scrivono dopo il giorno), giorni interi e brevi.
pub const NAMES: [[&str; 4]; 12] = [
    ["January|February|March|April|May|June|July|August|September|October|November|December",
     "Jan|Feb|Mar|Apr|May|Jun|Jul|Aug|Sep|Oct|Nov|Dec",
     "Sunday|Monday|Tuesday|Wednesday|Thursday|Friday|Saturday",
     "Sun|Mon|Tue|Wed|Thu|Fri|Sat"],
    ["gennaio|febbraio|marzo|aprile|maggio|giugno|luglio|agosto|settembre|ottobre|novembre|dicembre",
     "gen|feb|mar|apr|mag|giu|lug|ago|set|ott|nov|dic",
     "domenica|lunedì|martedì|mercoledì|giovedì|venerdì|sabato",
     "dom|lun|mar|mer|gio|ven|sab"],
    ["janvier|février|mars|avril|mai|juin|juillet|août|septembre|octobre|novembre|décembre",
     "janv.|févr.|mars|avr.|mai|juin|juil.|août|sept.|oct.|nov.|déc.",
     "dimanche|lundi|mardi|mercredi|jeudi|vendredi|samedi",
     "dim.|lun.|mar.|mer.|jeu.|ven.|sam."],
    ["Januar|Februar|März|April|Mai|Juni|Juli|August|September|Oktober|November|Dezember",
     "Jan|Feb|Mrz|Apr|Mai|Jun|Jul|Aug|Sep|Okt|Nov|Dez",
     "Sonntag|Montag|Dienstag|Mittwoch|Donnerstag|Freitag|Samstag",
     "So|Mo|Di|Mi|Do|Fr|Sa"],
    ["enero|febrero|marzo|abril|mayo|junio|julio|agosto|septiembre|octubre|noviembre|diciembre",
     "ene.|feb.|mar.|abr.|may.|jun.|jul.|ago.|sep.|oct.|nov.|dic.",
     "domingo|lunes|martes|miércoles|jueves|viernes|sábado",
     "do.|lu.|ma.|mi.|ju.|vi.|sá."],
    ["janeiro|fevereiro|março|abril|maio|junho|julho|agosto|setembro|outubro|novembro|dezembro",
     "jan|fev|mar|abr|mai|jun|jul|ago|set|out|nov|dez",
     "domingo|segunda-feira|terça-feira|quarta-feira|quinta-feira|sexta-feira|sábado",
     "dom|seg|ter|qua|qui|sex|sáb"],
    ["januari|februari|maart|april|mei|juni|juli|augustus|september|oktober|november|december",
     "jan|feb|mrt|apr|mei|jun|jul|aug|sep|okt|nov|dec",
     "zondag|maandag|dinsdag|woensdag|donderdag|vrijdag|zaterdag",
     "zo|ma|di|wo|do|vr|za"],
    ["stycznia|lutego|marca|kwietnia|maja|czerwca|lipca|sierpnia|września|października|listopada|grudnia",
     "sty|lut|mar|kwi|maj|cze|lip|sie|wrz|paź|lis|gru",
     "niedziela|poniedziałek|wtorek|środa|czwartek|piątek|sobota",
     "niedz.|pon.|wt.|śr.|czw.|pt.|sob."],
    ["Ocak|Şubat|Mart|Nisan|Mayıs|Haziran|Temmuz|Ağustos|Eylül|Ekim|Kasım|Aralık",
     "Oca|Şub|Mar|Nis|May|Haz|Tem|Ağu|Eyl|Eki|Kas|Ara",
     "Pazar|Pazartesi|Salı|Çarşamba|Perşembe|Cuma|Cumartesi",
     "Paz|Pzt|Sal|Çar|Per|Cum|Cmt"],
    ["января|февраля|марта|апреля|мая|июня|июля|августа|сентября|октября|ноября|декабря",
     "янв|фев|мар|апр|мая|июн|июл|авг|сен|окт|ноя|дек",
     "воскресенье|понедельник|вторник|среда|четверг|пятница|суббота",
     "Вс|Пн|Вт|Ср|Чт|Пт|Сб"],
    ["1月|2月|3月|4月|5月|6月|7月|8月|9月|10月|11月|12月",
     "1|2|3|4|5|6|7|8|9|10|11|12",
     "日曜日|月曜日|火曜日|水曜日|木曜日|金曜日|土曜日",
     "日|月|火|水|木|金|土"],
    ["一月|二月|三月|四月|五月|六月|七月|八月|九月|十月|十一月|十二月",
     "1月|2月|3月|4月|5月|6月|7月|8月|9月|10月|11月|12月",
     "星期日|星期一|星期二|星期三|星期四|星期五|星期六",
     "周日|周一|周二|周三|周四|周五|周六"],
];

/// Data nella lingua `lang`; il giorno è anno, mese e giorno.
/// Formati: "d" e "dd" il giorno, "ddd" e "dddd" il suo nome, "MMM" e "MMMM" il mese, "yyyy" l'anno.
pub fn date([y, m, d]: [u16; 3], fmt: &str, lang: usize) -> String {
    // Il giorno della settimana si ricava dalla data, come fa Windows.
    let (a, b) = if m < 3 { (y as i32 - 1, m as i32 + 12) } else { (y as i32, m as i32) };
    let week = (d as i32 + (13 * (b + 1)) / 5 + a + a / 4 - a / 100 + a / 400 + 6).rem_euclid(7) as usize;
    let name = |k: usize, i: usize| NAMES[lang][k].split('|').nth(i).unwrap_or_default();
    fmt.split(' ').map(|w| match w {
        "d" => d.to_string(), "dd" => format!("{d:02}"), "ddd" => name(3, week).into(), "dddd" => name(2, week).into(),
        "MMM" => name(1, (m as usize).wrapping_sub(1)).into(), "MMMM" => name(0, (m as usize).wrapping_sub(1)).into(), "yyyy" => y.to_string(), w => w.to_string(),
    }).collect::<Vec<_>>().join(" ")
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn date_note() {
        assert_eq!(date([2027, 1, 1], "dddd d MMMM", 1), "venerdì 1 gennaio");
        assert_eq!(date([2024, 2, 29], "ddd dd MMM yyyy", 0), "Thu 29 Feb 2024");
        assert_eq!(date([2026, 5, 9], "d MMMM yyyy", 9), "9 мая 2026");
    }
    /// Le stesse parole di Windows, per quattro anni di giorni e in tutte le lingue.
    #[test]
    #[cfg(windows)]
    fn come_windows() {
        for l in 0..12 {
            crate::lang::set(l);
            for y in 2024..2028u16 { for m in 1..=12u16 { for d in (1..=28u16).step_by(5) {
                let t = crate::sys::Time { wYear: y, wMonth: m, wDay: d, ..Default::default() };
                for f in ["d MMMM yyyy", "dd MMM", "dddd d MMMM", "ddd", "d MMM"] { assert_eq!(date([y, m, d], f, l), crate::sys::date(&t, f), "{l} {y}-{m}-{d} {f}") }
            } } }
        }
    }
}
