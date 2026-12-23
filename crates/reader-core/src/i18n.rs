//! Reader interface texts in European Portuguese, English and German.

/// `(key, pt, en, de)`; keys match the `data-i18n` attributes in `web/book.html`.
pub const TEXTS: &[(&str, &str, &str, &str)] = &[
    ("read_to_me", "Lê-me", "Read to me", "Lies mir vor"),
    ("let_me_read", "Eu leio", "I read", "Ich lese"),
    (
        "prev",
        "Página anterior",
        "Previous page",
        "Vorherige Seite",
    ),
    ("next", "Próxima página", "Next page", "Nächste Seite"),
    (
        "play_label",
        "Tocar ou pausar narração",
        "Play or pause narration",
        "Vorlesung abspielen oder pausieren",
    ),
    (
        "progress_label",
        "Progresso da narração",
        "Narration progress",
        "Vorlesungsfortschritt",
    ),
    ("music_on", "Música", "Music", "Musik"),
    ("music_off", "Sem música", "Mute", "Stumm"),
    (
        "music_aria",
        "Ativar ou desativar música de fundo",
        "Toggle background music",
        "Hintergrundmusik umschalten",
    ),
    ("listen_page", "🔊 Ouvir página", "🔊 Listen", "🔊 Anhören"),
    (
        "tap_fire",
        "🔥 Toca na Estrela!",
        "🔥 Tap Estrela!",
        "🔥 Tippe auf Estrela!",
    ),
    (
        "watch_video",
        "▶ Ver a Estrela em movimento",
        "▶ Watch Estrela in motion",
        "▶ Estrela in Bewegung ansehen",
    ),
    (
        "hide_video",
        "▲ Esconder vídeo",
        "▲ Hide video",
        "▲ Video ausblenden",
    ),
    (
        "video_title",
        "★ Vídeo: a Estrela em movimento! ★",
        "★ Video: Estrela in motion! ★",
        "★ Video: Estrela in Bewegung! ★",
    ),
    (
        "video_sub",
        "Carrega no botão para ver a Estrela a voar pela cidade dos comboios.",
        "Tap the button to watch Estrela soar above the city of trains.",
        "Tippe auf den Knopf, um Estrela über die Zugstadt fliegen zu sehen.",
    ),
    (
        "end_badge",
        "★ MISSÃO CUMPRIDA ★",
        "★ STORY COMPLETE ★",
        "★ GESCHICHTE GESCHAFFT ★",
    ),
    (
        "finish_title",
        "Acabaste a história!",
        "You finished the story!",
        "Du hast die Geschichte beendet!",
    ),
    (
        "finish_text",
        "Parabéns, pequeno explorador! Arrasta a estrela dourada ou lê a aventura outra vez.",
        "Well done, little explorer! Drag the golden star or read the adventure again.",
        "Super gemacht, kleiner Entdecker! Zieh den goldenen Stern oder lies noch einmal.",
    ),
    (
        "read_again",
        "▶ Ler de novo",
        "▶ Read again",
        "▶ Noch einmal lesen",
    ),
    ("celebrate", "🎉 Celebrar!", "🎉 Celebrate!", "🎉 Feiern!"),
    ("back", "↩ Prateleira", "↩ Shelf", "↩ Regal"),
    (
        "back_full",
        "↩ Voltar à prateleira",
        "↩ Back to shelf",
        "↩ Zurück zum Regal",
    ),
    ("age_prefix", "Idades", "Ages", "Alter"),
    (
        "rail_label",
        "Seletor rápido de página",
        "Quick page selector",
        "Seitenauswahl",
    ),
    (
        "rail_btn",
        "Ir para página {p}",
        "Go to page {p}",
        "Gehe zu Seite {p}",
    ),
    (
        "page_num",
        "Página {p} de {n}",
        "Page {p} of {n}",
        "Seite {p} von {n}",
    ),
    (
        "img_alt",
        "Ilustração da página {p}",
        "Illustration for page {p}",
        "Illustration zu Seite {p}",
    ),
    (
        "sticker_hint",
        "Arrasta a estrela!",
        "Drag the star!",
        "Zieh den Stern!",
    ),
    (
        "player_region",
        "Controlo de narração",
        "Narration controls",
        "Vorlesungssteuerung",
    ),
    (
        "nav_group",
        "Navegação entre páginas",
        "Page navigation",
        "Seitennavigation",
    ),
    ("mode_group", "Modo de leitura", "Reading mode", "Lesemodus"),
    ("lang_group", "Idioma", "Language", "Sprache"),
    (
        "skip",
        "Saltar para a história",
        "Skip to the story",
        "Zur Geschichte springen",
    ),
];

/// Look up a text. Languages without a translated interface use Portuguese.
pub fn text(lang: &str, key: &str) -> Option<&'static str> {
    let row = TEXTS.iter().find(|row| row.0 == key)?;
    Some(match lang {
        "en" => row.2,
        "de" => row.3,
        _ => row.1,
    })
}
