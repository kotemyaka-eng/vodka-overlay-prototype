//! Offline LMB release journal. Only the existing updater can add a newer tag.
use super::{
    paint::{BASE, CYAN, DARK, LINE, PANEL, SUB, WHITE, ty},
    *,
};
use legacy::parse_engine_version as parse;

const BLOCK: u32 = 31000;
const DISMISS: u32 = 31001;
const RU: u32 = 31002;
const EN: u32 = 31003;
const CLOSE: u32 = 31004;
const SOURCE: u32 = 31005;
const TOP: u32 = 31006;
const TRACK: u32 = 31007;
const VERSION: u32 = 31100;
const CHAPTER: u32 = 32000;
const DETAILS: u32 = 33000;
const WIDTH: f32 = 752.;
const HEIGHT: f32 = 600.;
const TEXT: Rgba = Rgba::hex(0xe1e0de);

#[derive(serde::Deserialize)]
#[serde(rename_all = "camelCase")]
struct Release {
    app: String,
    version: String,
    date: String,
    url: String,
    title_ru: String,
    title_en: String,
    ru: String,
    en: String,
    #[serde(skip)]
    original_text: String,
}

// Updater text is untrusted. Keep it separate from bundled markup and links.
fn plain_notes(notes: &str) -> String {
    static MARKUP: std::sync::LazyLock<regex::Regex> = std::sync::LazyLock::new(|| {
        regex::Regex::new(
            r"(?im)!?\[([^\]\n]+)\]\([^\n)]*\)|<[^>\n]*>|(?:[a-z]+://|www\.)\S+|^\s*[#>]+\s*|\*\*|__|`+",
        )
        .unwrap()
    });
    let mut raw = notes
        .chars()
        .take(24000)
        .filter(|&c| {
            c == '\n' || (!c.is_control() && !matches!(c,'\u{202a}'..='\u{202e}'|'\u{2066}'..='\u{2069}'))
        })
        .collect::<String>();
    if raw.len() < notes.len() && notes.chars().nth(24000).is_some() {
        raw.push('…');
    }
    MARKUP.replace_all(&raw, "$1").trim().to_owned()
}

impl Release {
    fn original(&self) -> Option<&str> {
        let tag = self.url.strip_prefix(updater::DEFAULT_RELEASES_PAGE)?.strip_prefix("/tag/")?;
        (tag.strip_prefix('v').unwrap_or(tag) == self.version && valid(&self.version)).then_some(&self.url)
    }
    fn date(&self, ru: bool) -> String {
        let months = if ru {
            [
                "января",
                "февраля",
                "марта",
                "апреля",
                "мая",
                "июня",
                "июля",
                "августа",
                "сентября",
                "октября",
                "ноября",
                "декабря",
            ]
        } else {
            [
                "January",
                "February",
                "March",
                "April",
                "May",
                "June",
                "July",
                "August",
                "September",
                "October",
                "November",
                "December",
            ]
        };
        let mut parts = self.date.split('-');
        if let (Some(year), Some(month), Some(day)) = (parts.next(), parts.next(), parts.next())
            && let Ok(i @ 1..=12) = month.parse::<usize>()
        {
            format!(
                "{} {} {year}{}",
                day.trim_start_matches('0'),
                months[i - 1],
                if ru { " г." } else { "" }
            )
        } else {
            self.date.clone()
        }
    }
}
fn valid(v: &str) -> bool {
    !v.is_empty() && v.bytes().all(|b| b.is_ascii_digit() || b == b'.') && parse(v).is_some()
}

pub(super) struct Journal {
    entries: Vec<Release>,
    installed: String,
    selected: usize,
    ru: bool,
    scroll: f32,
    layout: Layout,
    expanded: Vec<u32>,
    keyboard: Option<u32>,
}
impl Journal {
    fn new(installed: &str) -> Result<Self> {
        let mut entries: Vec<Release> = serde_json::from_str(include_str!("../release-history.json"))?;
        entries.retain(|e| e.app == "lmb" && e.original().is_some());
        ensure!(!entries.is_empty(), "Missing LMB release notes");
        entries.sort_by_cached_key(|e| std::cmp::Reverse(parse(&e.version)));
        let installed = installed.trim().trim_start_matches(['v', 'V']);
        let selected = entries.iter().position(|e| e.version == installed).unwrap_or(0);
        Ok(Self {
            entries,
            installed: installed.into(),
            selected,
            ru: larp_ui::i18n::language() == "ru",
            scroll: 0.,
            layout: Layout::default(),
            expanded: vec![],
            keyboard: None,
        })
    }
    pub(super) fn include_update(&mut self, info: &updater::ReleaseInfo) {
        let version = info.tag.strip_prefix('v').unwrap_or(&info.tag);
        if info.prerelease
            || !valid(version)
            || parse(version) <= parse(&self.entries[0].version)
            || parse(version) <= parse(&self.installed)
        {
            return;
        }
        self.entries.insert(
            0,
            Release {
                app: "lmb".into(),
                version: version.into(),
                date: String::new(),
                url: format!("{}/tag/{}", updater::DEFAULT_RELEASES_PAGE, info.tag),
                title_ru: "Перевод готовится".into(),
                title_en: "New LMB release".into(),
                original_text: plain_notes(&info.notes),
                ru: "Полное описание новой версии доступно по ссылке «Оригинал» на GitHub.".into(),
                en: "Translation pending. Select Original notes for the full announcement on GitHub."
                    .into(),
            },
        );
        self.selected += 1;
    }
    fn reset(&mut self) {
        self.scroll = 0.;
        self.layout = Layout::default();
        self.expanded.clear();
        self.keyboard = None;
    }
    fn scroll_to(&mut self, y: f32) {
        self.scroll = y.clamp(0., self.layout.max)
    }
    fn activate(&mut self, id: u32) -> Action {
        match id {
            RU | EN => {
                self.ru = id == RU;
                self.reset()
            }
            TOP => self.scroll = 0.,
            SOURCE => {
                if let Some(url) = self.entries[self.selected].original() {
                    return Action::Draft(url.into());
                }
            }
            VERSION..CHAPTER if ((id - VERSION) as usize) < self.entries.len() => {
                self.selected = (id - VERSION) as usize;
                self.reset()
            }
            CHAPTER..DETAILS => {
                if let Some(&to) = self.layout.positions.get((id - CHAPTER) as usize) {
                    self.scroll_to(to);
                    self.keyboard = None;
                }
            }
            DETAILS..40000 => {
                if self.expanded.contains(&id) {
                    self.expanded.retain(|&val| val != id)
                } else {
                    self.expanded.push(id)
                }
                self.layout.scale = 0.;
            }
            _ => {}
        }
        Action::None
    }
}

impl AppState {
    pub(super) fn open_journal(&mut self) -> Result<()> {
        let mut j = Journal::new(&self.version)?;
        if let Some(info) = &self.update {
            j.include_update(info)
        }
        self.journal = Some(j);
        self.down = None;
        self.hover = None;
        Ok(())
    }
    pub(super) fn journal_input(&mut self, input: Input) -> Action {
        let j = self.journal.as_mut().unwrap();
        let mut activate = None;
        match input {
            Input::Move(x, y) | Input::Down(x, y) | Input::Up(x, y) => {
                self.pointer = Some((x, y));
                let hit = self
                    .hits
                    .test(x, y, self.displayed, self.mask)
                    .filter(|h| (BLOCK..40000).contains(&h.node));
                self.hover = hit.map(|h| h.node);
                j.keyboard = None;
                if matches!(input, Input::Down(..)) {
                    self.down = hit.map(|h| (h.node, h.part))
                }
                if self.down.is_some_and(|(id, _)| id == TRACK)
                    && let Some(track) = self.hits.iter().find(|h| h.node == TRACK)
                {
                    let frac = (y - track.rect.y) / track.rect.h;
                    j.scroll_to(frac * (HEIGHT + j.layout.max) - HEIGHT / 2.);
                }
                if matches!(input, Input::Up(..)) {
                    let pressed = self.down.take();
                    activate = hit.filter(|h| Some((h.node, h.part)) == pressed).map(|h| h.node);
                }
            }
            Input::Wheel(n) => j.scroll_to(j.scroll - 108. * n),
            Input::Key(27) | Input::Pad(8192) => activate = Some(CLOSE),
            Input::Key(38) | Input::Pad(1) => j.scroll_to(j.scroll - 56.),
            Input::Key(40) | Input::Pad(2) => j.scroll_to(j.scroll + 56.),
            Input::Key(37) | Input::Pad(4) => {
                activate = Some(VERSION + j.selected.saturating_sub(1) as u32)
            }
            Input::Key(39) | Input::Pad(8) => activate = Some(VERSION + j.selected as u32 + 1),
            Input::Key(9) => {
                let ids: Vec<_> = self
                    .hits
                    .iter()
                    .filter(|h| (RU..40000).contains(&h.node) && h.node != TRACK)
                    .map(|h| h.node)
                    .collect();
                let pos = ids.iter().position(|&id| Some(id) == j.keyboard).map_or(0, |v| v + 1);
                j.keyboard = ids.get(pos).or(ids.first()).copied();
                self.hover = None;
            }
            Input::Key(13 | 32) | Input::Pad(4096) => activate = j.keyboard,
            _ => {}
        }
        match activate {
            Some(CLOSE | DISMISS) => {
                self.journal = None;
                self.hover = None;
                self.down = None;
                self.focus = amber::WHATS_NEW;
            }
            Some(id) => return j.activate(id),
            None => {}
        }
        Action::None
    }
}

fn font(size: f32, bold: bool, line: f32) -> TypeToken {
    TypeToken { size, line, semibold: bold }
}
fn text(p: &mut Painter, t: &str, x: f32, y: f32, size: f32, c: Rgba, bold: bool) {
    p.text(t, x, y, font(size, bold, size * 1.35), c, false);
}
pub(super) fn clock(p: &mut Painter, x: f32, y: f32, size: f32) {
    let pt = |a: f32, b: f32| [x + a * size, y + b * size];
    let seg = |p: &mut Painter, a, b| p.segment(a, b, size * 0.085, CYAN);
    let mut last = pt(0.08, 0.3);
    for i in 0..=23 {
        let angle = 3.63 + i as f32 * 5.53 / 23.;
        let next = pt(0.51 + 0.416 * angle.cos(), 0.51 + 0.416 * angle.sin());
        seg(p, last, next);
        last = next;
    }
    seg(p, pt(0.08, 0.07), pt(0.08, 0.32));
    seg(p, pt(0.08, 0.32), pt(0.33, 0.32));
    seg(p, pt(0.51, 0.25), pt(0.51, 0.53));
    seg(p, pt(0.51, 0.53), pt(0.7, 0.64));
}

#[derive(Default)]
struct Layout {
    scale: f32,
    max: f32,
    blocks: Vec<Block>,
    positions: Vec<f32>,
}
enum Kind {
    Normal,
    Bullet,
    Warning,
    Metric(String, f32),
    Cell(bool, bool),
    Button(u32),
}
struct Block {
    rect: Rect,
    kind: Kind,
    body: String,
    token: TypeToken,
    color: Rgba,
}

fn short(s: &str) -> &str {
    match s {
        "Что изменится после обновления" => "Обновление",
        "Отражения без фильтра · Beer RR" => "Отражения",
        "Чёткость текстур" => "Текстуры",
        "Генерация кадров и камера" => "Генерация",
        "Настройки и интерфейс" => "Интерфейс",
        "Авторы и файлы" => "Авторы",
        _ => s,
    }
}
fn clean(s: &str) -> String {
    static LINK: std::sync::LazyLock<regex::Regex> =
        std::sync::LazyLock::new(|| regex::Regex::new(r"\[([^\]]+)\]\(https?://[^)]+\)").unwrap());
    LINK.replace_all(s, "$1").replace("**", "").replace('`', "")
}
impl Layout {
    fn build(p: &mut Painter, e: &Release, ru: bool, expanded: &[u32]) -> Self {
        let mut l = Self { scale: p.s, ..Self::default() };
        let date = e.date(ru);
        let mut lead = format!("{} {}", if ru { "Выпуск" } else { "Release" }, e.version);
        if !date.is_empty() {
            lead.push_str(&format!("    ·    {date}"))
        }
        l.blocks.push(Block {
            rect: Rect::new(0., 27., WIDTH, 20.),
            kind: Kind::Normal,
            body: lead,
            token: font(13., true, 20.),
            color: CYAN,
        });
        let title = if ru { &e.title_ru } else { &e.title_en };
        let head = font(28., true, 34.);
        let h = p.wrapped_height(title, WIDTH, head);
        l.blocks.push(Block {
            rect: Rect::new(0., 51., WIDTH, h),
            kind: Kind::Normal,
            body: title.clone(),
            token: head,
            color: WHITE,
        });
        let mut y = 51. + h + 14.;
        let raw = clean(if ru { &e.ru } else { &e.en });
        let lines = raw.lines().map(str::trim).filter(|s| !s.is_empty());
        let mut x = 0.;
        for (i, s) in lines.clone().filter_map(|s| s.strip_prefix("## ")).enumerate() {
            let name = short(s);
            let token = font(13., true, 18.);
            let w = (p.measure(name, token, false) + 26.).ceil().min(WIDTH);
            if x + w > WIDTH {
                x = 0.;
                y += 38.;
            }
            l.blocks.push(Block {
                rect: Rect::new(x, y, w, 32.),
                kind: Kind::Button(CHAPTER + i as u32),
                body: name.into(),
                token,
                color: TEXT,
            });
            x += w + 6.;
        }
        if x > 0. {
            y += 46.;
        }
        let mut table = false;
        let mut details = DETAILS;
        for (i, s) in lines.enumerate() {
            if s.starts_with('|') {
                if s.chars().all(|c| "|- :".contains(c)) {
                    continue;
                }
                let row: Vec<_> = s.trim_matches('|').split('|').map(str::trim).collect();
                let active = row[0].starts_with(&e.version);
                let w = WIDTH / row.len() as f32;
                let token = font(if table { 14. } else { 13. }, true, 20.);
                let h = row.iter().map(|t| p.wrapped_height(t, w - 16., token)).fold(0., f32::max) + 18.;
                for (k, c) in row.iter().enumerate() {
                    l.blocks.push(Block {
                        rect: Rect::new(w * k as f32, y, w, h),
                        kind: Kind::Cell(active, k != 0),
                        body: c.to_string(),
                        token,
                        color: if active {
                            CYAN
                        } else if table {
                            TEXT
                        } else {
                            SUB
                        },
                    });
                }
                y += h;
                table = true;
                continue;
            }
            if table {
                table = false;
                y += 12.;
            }
            let (kind, body, token, color, pad) = if let Some(t) = s.strip_prefix("## ") {
                y += 20.;
                l.positions.push(y - 16.);
                (Kind::Normal, t, font(20., true, 28.), WHITE, 0.)
            } else if let Some(t) = s.strip_prefix("- ") {
                (Kind::Bullet, t, font(15., false, 24.), TEXT, 20.)
            } else if let Some(t) = s.strip_prefix("! ") {
                (Kind::Warning, t, font(14., false, 22.), WHITE, 48.)
            } else if let Some((number, desc)) = s.strip_prefix("~ ").and_then(|v| v.split_once(" / ")) {
                let advance = p.measure(number, ty(24.), false) + 16.;
                (
                    Kind::Metric(number.to_owned(), advance),
                    desc,
                    font(14., false, 22.),
                    WHITE,
                    32. + advance,
                )
            } else if let Some(t) = s.strip_prefix(">> ") {
                let id = details;
                details += 1;
                let open = expanded.contains(&id);
                let caption = if ru { "Условия теста" } else { "Test conditions" };
                l.blocks.push(Block {
                    rect: Rect::new(0., y, 166., 32.),
                    kind: Kind::Button(id),
                    body: format!("{}  {caption}", if open { "−" } else { "+" }),
                    token: ty(14.),
                    color: SUB,
                });
                y += 40.;
                if !open {
                    continue;
                }
                (Kind::Normal, t, font(14., false, 22.), SUB, 0.)
            } else if i == 0 {
                (Kind::Normal, s, font(16., true, 24.), WHITE, 0.)
            } else {
                (Kind::Normal, s, font(15., false, 24.), TEXT, 0.)
            };
            let h = p.wrapped_height(body, WIDTH - pad, token)
                + if matches!(kind, Kind::Warning | Kind::Metric(..)) { 24. } else { 0. };
            l.blocks.push(Block {
                rect: Rect::new(0., y, WIDTH, h),
                kind,
                body: body.into(),
                token,
                color,
            });
            y += h + 8.;
        }
        let token = font(15., false, 24.);
        for paragraph in e.original_text.lines().map(str::trim).filter(|s| !s.is_empty()) {
            for body in plain_lines(p, paragraph, token) {
                l.blocks.push(Block {
                    rect: Rect::new(0., y, WIDTH, token.line),
                    kind: Kind::Normal,
                    body,
                    token,
                    color: TEXT,
                });
                y += token.line;
            }
            y += 8.;
        }
        l.max = (y + 24. - HEIGHT).max(0.);
        l
    }
    fn draw(&self, p: &mut Painter, area: Rect, scroll: f32, hover: Option<u32>) {
        p.push_clip(area);
        for b in &self.blocks {
            let mut r = b.rect;
            r.y += area.y - scroll;
            r.x += area.x + 32.;
            if r.bottom() <= area.y || r.y >= area.bottom() {
                continue;
            }
            match b.kind {
                Kind::Button(id) => {
                    let hot = hover == Some(id);
                    if hot {
                        p.rect(r, CYAN.with_alpha(24), 16.);
                    }
                    p.border(r, if hot { CYAN } else { LINE }, 1., 16., None);
                    p.text_center(
                        &b.body,
                        r.x + r.w / 2.,
                        r.y + 21.,
                        b.token,
                        if hot { CYAN } else { b.color },
                    );
                    p.hit(id, Part::Button, r);
                    continue;
                }
                Kind::Bullet => {
                    p.rect(Rect::new(r.x + 3., r.y + 9., 5., 5.), CYAN, 3.);
                    r.x += 20.;
                    r.w -= 20.;
                }
                Kind::Warning => {
                    p.rect(r, PANEL, 10.);
                    text(p, "!", r.x + 15., r.y + 29., 16., CYAN, true);
                    r.x += 36.;
                    r.w -= 48.;
                    r.y += 12.;
                }
                Kind::Metric(ref number, advance) => {
                    p.rect(r, CYAN.with_alpha(24), 10.);
                    r = r.inset(16., 12.);
                    text(p, number, r.x, r.y + r.h * 0.5 + 8., 24., CYAN, true);
                    r.x += advance;
                    r.w -= advance;
                }
                Kind::Cell(active, right) => {
                    p.rect(r, if active { CYAN.with_alpha(24) } else { PANEL }, 0.);
                    p.border(r, LINE, 1., 0., None);
                    r = r.inset(8., 9.);
                    if right && p.measure(&b.body, b.token, false) <= r.w {
                        p.text_right(&b.body, r.right(), r.y + b.token.size + 2., b.token, b.color, false);
                        continue;
                    }
                }
                Kind::Normal => {}
            }
            p.wrap(&b.body, r.x, r.y + b.token.size + 2., r.w, b.token, b.color);
        }
        p.pop_clip();
        if self.max > 0. {
            let track = Rect::new(area.right() - 14., area.y, 14., HEIGHT);
            let thumb = (HEIGHT * HEIGHT / (HEIGHT + self.max)).max(22.);
            p.rect(
                Rect::new(track.x + 4., track.y + scroll / self.max * (HEIGHT - thumb), 5., thumb),
                CYAN.with_alpha(185),
                3.,
            );
            p.hit(TRACK, Part::Button, track);
        }
    }
}

impl Journal {
    pub(super) fn paint(&mut self, p: &mut Painter, cx: f32, cy: f32, hover: Option<u32>) {
        let hover = self.keyboard.or(hover);
        let ru = self.ru;
        let t = |r, e| if ru { r } else { e };
        let previous = p.translate;
        p.translate = false;
        let screen = Rect::new(0., 0., 1280. + 2. * cx, 800. + 2. * cy);
        p.rect(screen, Rgba::hex(0).with_alpha(163), 0.);
        p.hit(DISMISS, Part::Button, screen);
        let x = cx + 110.;
        let y = cy + 40.;
        let r = |dx, dy, w, h| Rect::new(x + dx, y + dy, w, h);
        let panel = r(0., 0., 1060., 720.);
        p.rect(panel, BASE, 16.);
        p.hit(BLOCK, Part::Button, panel);
        let area = r(244., 68., 816., HEIGHT);
        p.rect(area, DARK, 0.);
        for line in
            [r(0., 67., 1060., 1.), r(0., 668., 1060., 1.), r(243., 68., 1., 600.), r(179., 24., 1., 20.)]
        {
            p.rect(line, LINE, 0.)
        }
        clock(p, x + 24., y + 22., 24.);
        text(p, t("Что нового", "What’s new"), x + 60., y + 41., 20., WHITE, true);
        text(p, "Larp More Better", x + 192., y + 40., 14., SUB, false);
        p.rect(r(900., 16., 84., 36.), PANEL, 8.);
        for (id, rect, label, active) in
            [(RU, r(904., 20., 37., 28.), "RU", ru), (EN, r(943., 20., 37., 28.), "EN", !ru)]
        {
            if active || hover == Some(id) {
                p.rect(rect, if active { CYAN } else { LINE }, 6.)
            }
            p.text_center(label, rect.x + 18.5, y + 38., ty(12.), if active { DARK } else { WHITE });
            p.hit(id, Part::Button, rect)
        }
        for (id, rect, label, size) in [
            (CLOSE, r(1000., 16., 36., 36.), "×", 20.),
            (TOP, r(927., 679., 109., 30.), t("↑  Наверх", "↑  Back to top"), 14.),
            (SOURCE, r(763., 679., 156., 30.), t("Оригинал  ↗", "Original notes  ↗"), 14.),
        ] {
            let hot = hover == Some(id);
            if hot || id != SOURCE {
                p.rect(rect, if hot { LINE } else { PANEL }, 8.)
            }
            p.text_center(
                label,
                rect.x + rect.w / 2.,
                rect.y + rect.h / 2. + size * 0.35,
                ty(size),
                if id == SOURCE || hot { CYAN } else { WHITE },
            );
            p.hit(id, Part::Button, rect);
        }
        text(p, t("ВЕРСИИ", "VERSIONS"), x + 24., y + 101., 12., SUB, true);
        let stride = (540. / self.entries.len() as f32).min(82.);
        for (i, e) in self.entries.iter().enumerate() {
            let id = VERSION + i as u32;
            let rect = r(12., 118. + stride * i as f32, 220., stride - 4.);
            let sel = i == self.selected;
            if sel || hover == Some(id) {
                p.rect(rect, if sel { Rgba::hex(0x342418) } else { PANEL }, 10.);
            }
            text(
                p,
                &e.version,
                rect.x + 14.,
                rect.y + stride / 2. - 7.,
                18.,
                if sel { CYAN } else { WHITE },
                true,
            );
            text(p, &e.date(ru), rect.x + 14., rect.y + stride / 2. + 19., 13., SUB, false);
            let installed = e.version == self.installed;
            if installed || i == 0 {
                let state = if installed {
                    t("Установлена", "Installed")
                } else {
                    t("Новая", "Latest")
                };
                let at = p.text_right(
                    state,
                    rect.right() - 14.,
                    rect.y + stride / 2. - 10.,
                    ty(12.),
                    CYAN,
                    false,
                );
                if installed {
                    p.check(at - 16., rect.y + stride / 2. - 19., 10., CYAN)
                }
            }
            p.hit(id, Part::Button, rect);
        }
        for dx in [25., 32.] {
            p.border(r(dx, 688., 7., 12.), SUB, 1., 2., None)
        }
        text(
            p,
            t("По материалам разработчиков", "From the developers’ release notes"),
            x + 52.,
            y + 699.,
            13.,
            SUB,
            false,
        );
        if self.layout.scale != p.s {
            self.layout = Layout::build(p, &self.entries[self.selected], ru, &self.expanded);
            self.scroll_to(self.scroll);
        }
        self.layout.draw(p, area, self.scroll, hover);
        p.border(panel, LINE, 1., 16., None);
        p.translate = previous;
    }
}

// Pre-split even unbroken strings. Only visible lines enter the frame packet.
fn plain_lines(p: &mut Painter, s: &str, token: TypeToken) -> Vec<String> {
    let mut rows = vec![];
    let mut rest = s.trim();
    while !rest.is_empty() {
        let bounds = rest.char_indices().map(|(i, c)| i + c.len_utf8()).take(200).collect::<Vec<_>>();
        let count = bounds.partition_point(|&i| p.measure(&rest[..i], token, false) <= WIDTH);
        let end = bounds[count.max(1) - 1];
        let cut =
            if end == rest.len() { end } else { rest[..end].rfind(char::is_whitespace).unwrap_or(end) };
        rows.push(rest[..cut].to_owned());
        rest = rest[cut..].trim_start();
    }
    rows
}

#[cfg(test)]
mod tests {
    use super::*;
    fn shot(a: &AppState, name: &str) -> Result<()> {
        if let Some(out) = std::env::var_os("VP_SHOTS") {
            larp_ui::soft::write_png(
                &a.software(),
                &PathBuf::from(out).join(format!("history-lmb-{name}.png")),
            )?;
        }
        Ok(())
    }
    #[test]
    fn update_link_is_confined_to_lmb_stable_tags() -> Result<()> {
        let current = Journal::new(env!("CARGO_PKG_VERSION"))?;
        assert_eq!(current.entries[current.selected].version, "0.9.1");
        let mut j = Journal::new("v0.8.1")?;
        let mut info =
            updater::parse_release_json(br#"{"tag_name":"v9.1.0","html_url":"https://evil.invalid/x"}"#)?;
        info.prerelease = true;
        let count = j.entries.len();
        j.include_update(&info);
        assert_eq!(j.entries.len(), count);
        info.prerelease = false;
        j.include_update(&info);
        j.include_update(&info);
        assert_eq!(j.entries.len(), count + 1);
        assert_eq!(j.entries[j.selected].version, "0.8.1");
        assert_eq!(
            j.entries[0].original(),
            Some("https://github.com/larp-more-better/larp-more-better/releases/tag/v9.1.0")
        );
        info.tag = "v9.2.0/../../escape".into();
        j.include_update(&info);
        assert_eq!(j.entries.len(), count + 1);
        j.entries[0].url =
            "https://github.com/larp-more-better/larp-more-better/releases/tag/v9.1.0?evil".into();
        assert!(j.entries[0].original().is_none());
        Ok(())
    }
    #[test]
    fn release_history_remote_text() -> Result<()> {
        let d = tempfile::tempdir()?;
        let mut a = smoke::fixture(d.path(), None, d.path().join("art"))?;
        a.version = "v0.8.1".into();
        a.open_journal()?;
        let mut info = updater::parse_release_json(br#"{"tag_name":"v9.1.1"}"#)?;
        info.notes = format!(
            "## Fixes\n**GPU** [docs](https://evil.invalid) <a>\nhttps://evil.invalid/\n{}",
            "Q".repeat(28000)
        );
        let j = a.journal.as_mut().unwrap();
        j.include_update(&info);
        j.activate(VERSION);
        let note = &j.entries[0].original_text;
        assert!(note.starts_with("Fixes\nGPU docs"));
        assert!(!note.contains("evil") && note.ends_with('…'));
        smoke::frame(&mut a)?;
        let j = a.journal.as_ref().unwrap();
        assert!(j.layout.positions.is_empty() && j.layout.max > 1000.);
        assert!(j.layout.blocks.iter().all(|b| b.body.len() < 200));
        a.input(Input::Wheel(-1000.))?;
        smoke::frame(&mut a)?;
        let j = a.journal.as_mut().unwrap();
        let selected = j.selected;
        let e = &mut j.entries[selected];
        e.original_text.clear();
        let sample =
            "## Results\n| Release | Average |\n|---|---|\n|9.1.1|60|\n~ 120 / frames\n! Note\n>> Monitor";
        e.ru = sample.into();
        e.en = sample.into();
        j.reset();
        smoke::frame(&mut a)?;
        let j = a.journal.as_ref().unwrap();
        assert_eq!(j.layout.blocks.iter().filter(|b| matches!(b.kind, Kind::Cell(..))).count(), 4);
        smoke::click(&mut a, DETAILS)?;
        smoke::frame(&mut a)?;
        assert!(a.journal.as_ref().unwrap().layout.blocks.iter().any(|b| b.body == "Monitor"));
        Ok(())
    }
    #[test]
    fn release_history_dialog() -> Result<()> {
        let dir = tempfile::tempdir()?;
        let mut a = smoke::fixture(dir.path(), None, dir.path().join("art"))?;
        a.version = "v0.8.1".into();
        let original = a.cfg.document();
        let before = larp_ui::i18n::language();
        larp_ui::i18n::set_language("ru");
        for &(w, h) in &[(1024, 640), (2460, 862), (1920, 1080), (1280, 800)] {
            for page in [Page::Controls, Page::Graphics] {
                a.goto(page);
                a.message.clear();
                a.until = 0.;
                a.undo = None;
                a.paint(OutputSpec::new(w, h, 1))?;
                a.soft_publish();
                let rect = |id| a.hits.iter().find(|h| h.node == id).unwrap().rect;
                if page == Page::Controls {
                    assert!(rect(30010).right() < rect(amber::FIND).x);
                }
                assert!(rect(amber::FIND).right() < rect(amber::WHATS_NEW).x);
                assert!(rect(amber::WHATS_NEW).right() < rect(amber::LANG_RU).x);
                if w == 1280 {
                    shot(&a, if page == Page::Controls { "controls" } else { "button" })?;
                }
                smoke::click(&mut a, amber::WHATS_NEW)?;
                a.paint(OutputSpec::new(w, h, 1))?;
                a.soft_publish();
                let j = a.journal.as_ref().unwrap();
                assert_eq!(j.entries[j.selected].version, "0.8.1");
                assert!(j.scroll == 0. && j.layout.max > 0.);
                if w == 1280 && page == Page::Graphics {
                    break;
                }
                smoke::click(&mut a, CLOSE)?;
                assert!(a.journal.is_none());
            }
        }
        shot(&a, "ru")?;
        a.input(Input::Search)?;
        a.input(Input::Char('v'))?;
        a.input(Input::DropFiles(vec!["foo.toml".into()]))?;
        assert!(!a.search_focused && a.settings_search.is_empty() && a.page == Page::Graphics);
        smoke::click(&mut a, CHAPTER + 1)?;
        smoke::frame(&mut a)?;
        let j = a.journal.as_ref().unwrap();
        assert!(j.scroll > 0.);
        assert_eq!(j.scroll, j.layout.positions[1].min(j.layout.max));
        a.input(Input::Wheel(-500.))?;
        smoke::frame(&mut a)?;
        let j = a.journal.as_ref().unwrap();
        assert_eq!(j.scroll, j.layout.max);
        shot(&a, "bottom")?;
        smoke::click(&mut a, TOP)?;
        smoke::frame(&mut a)?;
        assert_eq!(a.journal.as_ref().unwrap().scroll, 0.);
        smoke::click(&mut a, EN)?;
        smoke::frame(&mut a)?;
        assert!(!a.journal.as_ref().unwrap().ru);
        assert_eq!(larp_ui::i18n::language(), "ru");
        shot(&a, "en")?;
        let len = a.journal.as_ref().unwrap().entries.len();
        for lang in [RU, EN] {
            smoke::click(&mut a, lang)?;
            smoke::frame(&mut a)?;
            for index in 0..len {
                smoke::click(&mut a, VERSION + index as u32)?;
                smoke::frame(&mut a)?;
                let j = a.journal.as_ref().unwrap();
                let e = &j.entries[index];
                assert_eq!(j.selected, index);
                let url = e.original().unwrap().to_string();
                let version = e.version.clone();
                let end = j.layout.max;
                if lang == RU && matches!(version.as_str(), "0.9.0" | "0.8.0") {
                    let newer = version == "0.9.0";
                    if newer {
                        shot(&a, "new")?;
                    }
                    smoke::click(&mut a, CHAPTER + if newer { 2 } else { 1 })?;
                    smoke::frame(&mut a)?;
                    assert!(a.journal.as_ref().unwrap().scroll > 0.);
                    shot(&a, if newer { "table-090" } else { "table-080" })?;
                    smoke::click(&mut a, TOP)?;
                    smoke::frame(&mut a)?;
                }
                let mut y = 0.;
                while y < end {
                    a.input(Input::Wheel(-3.))?;
                    smoke::frame(&mut a)?;
                    y += 324.;
                }
                assert_eq!(a.journal.as_ref().unwrap().scroll, end);
                if lang == RU && version == "0.9.0" {
                    shot(&a, "bottom-090")?;
                }
                assert!(matches!(smoke::click(&mut a,SOURCE)?,Action::Draft(link) if link==url));
            }
        }
        a.input(Input::Key(27))?;
        assert!(a.journal.is_none());
        assert_eq!(a.cfg.document(), original);
        assert!(!dir.path().join("vp-language.txt").exists());
        larp_ui::i18n::set_language(before);
        Ok(())
    }
}
