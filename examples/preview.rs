// SumoNoir Achievements. Copyright (c) 2026 SumoNoir (github.com/Sumo1433). MIT License, see LICENSE.
//! Draws the toast and the list to PNG files, to look at the design without the game.
//!
//! `cargo run --release --example preview -- <out folder> [pack folder] [language]`
//! Append `--bench` for timings only, `--review` for key frames, or `--docs` for
//! standalone animated PNGs using only the mod's own art and fallback labels.
//! On Windows the text is drawn as in the game; elsewhere a system font (Noto Sans or DejaVu
//! Sans) stands in for Arial.

fn main() {
    use achievements::config::{Config, Theme};
    use achievements::gfx::{Canvas, Image};
    use achievements::i18n::{self, Lang};
    use achievements::input::Device;
    use achievements::progress::Progress;
    use achievements::skin;
    use achievements::ui::{self, Filter, ListState};
    use std::collections::HashMap;
    use std::path::{Path, PathBuf};

    let args: Vec<String> = std::env::args().skip(1).collect();
    let out = PathBuf::from(args.first().expect("output folder"));
    let pack_dir = args.get(1).filter(|a| !a.is_empty()).map(PathBuf::from);
    let lang = args
        .get(2)
        .and_then(|t| Lang::from_tag(t))
        .unwrap_or(Lang::Ru);
    std::fs::create_dir_all(&out).unwrap();
    let docs = args.iter().any(|a| a == "--docs");
    let pack = if docs {
        let mut demo = achievements::pack::builtin(lang);
        demo.label = "SumoNoir".into();
        demo
    } else {
        achievements::pack::load(pack_dir.as_deref(), lang)
    };

    // a played game: story start, some side content, a few half-way
    let mut p = Progress::from_text(
        "1 100 1796100000\n2 100 1796180000\n7 100 1796190000\n14 36 0\n15 100 1796200000\n19 100 1796210000\n\
         27 60 0\n29 33 0\n30 41 0\n31 100 1796220000\n34 74 0\n43 100 1796230000\n52 18 0\n53 100 1796240000\n",
    );
    p.apply(20, 100, 1796250000);

    let mut icons: HashMap<u32, Option<Image>> = HashMap::new();
    // optional fourth argument: a folder of icons named <id>.png, as get-icons.bat makes them
    let own = args
        .get(3)
        .filter(|a| !a.starts_with("--"))
        .map(PathBuf::from)
        .unwrap_or_else(|| out.join("no-own-icons"));
    for id in pack
        .all_ids(p.items.keys().copied())
        .into_iter()
        .filter(|_| !docs)
    {
        icons.insert(
            id,
            pack.icon_path(&own, id)
                .and_then(|f| achievements::icons::load(&f)),
        );
    }
    let icon = |id: u32| icons.get(&id).and_then(Option::as_ref);

    // a dim, blurred-looking "game" behind, so the alpha reads as it does in the game
    let backdrop = |c: &Canvas| -> Vec<u8> {
        let mut bg = Vec::with_capacity(c.w * c.h * 4);
        for y in 0..c.h {
            for x in 0..c.w {
                let t = (x as f32 / c.w as f32 + y as f32 / c.h as f32) / 2.0;
                let r = 40.0 + 60.0 * t;
                let g = 70.0 + 40.0 * (1.0 - t);
                let b = 90.0 + 50.0 * t;
                bg.extend_from_slice(&[r as u8, g as u8, b as u8, 255]);
            }
        }
        let fg = c.rgba();
        for i in 0..c.w * c.h {
            let a = fg[i * 4 + 3] as f32 / 255.0;
            for k in 0..3 {
                bg[i * 4 + k] = (fg[i * 4 + k] as f32 * a + bg[i * 4 + k] as f32 * (1.0 - a)) as u8;
            }
        }
        bg
    };
    let save = |c: &Canvas, name: &str| {
        let path: &Path = &out.join(name);
        let f = std::fs::File::create(path).unwrap();
        let mut e = png::Encoder::new(std::io::BufWriter::new(f), c.w as u32, c.h as u32);
        e.set_color(png::ColorType::Rgba);
        e.set_depth(png::BitDepth::Eight);
        e.write_header()
            .unwrap()
            .write_image_data(&backdrop(c))
            .unwrap();
        println!("{}", path.display());
        let raw = out.join("raw");
        std::fs::create_dir_all(&raw).unwrap();
        let f = std::fs::File::create(raw.join(name)).unwrap();
        let mut e = png::Encoder::new(std::io::BufWriter::new(f), c.w as u32, c.h as u32);
        e.set_color(png::ColorType::Rgba);
        e.set_depth(png::BitDepth::Eight);
        e.write_header()
            .unwrap()
            .write_image_data(&c.rgba())
            .unwrap();
    };

    let w = i18n::words(lang);
    let all = pack.all_ids(p.items.keys().copied());
    let got = p.unlocked_among(&all);
    let (name, _, _) = ui::label(w, &pack, &p, 20, true);
    let state = |filter, page, device| ListState {
        filter,
        page,
        cursor: 0,
        reveal_hidden: false,
        key: "F11".into(),
        device,
        settings: achievements::settings::view(&Config::default(), lang, 2, "", false),
        hundred: ui::HundredView {
            time: achievements::stats::PlayTime {
                total: Some(310306611),
                jason: Some(202053835),
                lucia: Some(108128804),
                together: Some(71288236),
            },
            percent: Some(56.43),
            live: false,
            save: "Autosave".into(),
            when: i18n::date(lang, 1_765_400_000),
            goals: achievements::saves::checklist(&p, lang, &HashMap::new()),
        },
        // long after opening: everything at rest
        motion: ui::Motion {
            clock: 10.0,
            ..Default::default()
        },
    };
    if args.iter().any(|a| a == "--bench") {
        let scale = if args.iter().any(|a| a == "--1080p") {
            1080.0 / 810.0
        } else {
            1.0
        };
        // Exclude disk I/O, PNG and the window upload. Include the first full surface
        // separately, so cache hits don't hide what a new page costs.
        for theme in Theme::ALL {
            let mut st = state(Filter::All, 0, Device::Keys);
            let draw = |st: &ListState| skin::list(theme, lang, &pack, &p, &icon, st, scale);
            let start = std::time::Instant::now();
            let first = draw(&st);
            println!(
                "{theme:?} {}x{} first {:.2} ms",
                first.w,
                first.h,
                start.elapsed().as_secs_f64() * 1000.0
            );
            drop(first);
            let measure = |label: &str, run: &mut dyn FnMut(usize) -> Canvas| {
                let mut times = Vec::new();
                for frame in 0..120 {
                    let start = std::time::Instant::now();
                    let result = std::hint::black_box(run(frame));
                    times.push(start.elapsed().as_secs_f64() * 1000.0);
                    drop(result);
                }
                times.sort_by(f64::total_cmp);
                println!(
                    "  {label}: mean {:.3} ms, p95 {:.3} ms",
                    times.iter().sum::<f64>() / 120.0,
                    times[113]
                );
            };
            measure("opening", &mut |i| {
                st.motion.clock = (i % 30) as f32 / 60.0;
                draw(&st)
            });
            measure("rest", &mut |i| {
                st.motion.clock = 10.0 + i as f32 / 60.0;
                draw(&st)
            });
            measure("toast", &mut |i| {
                skin::toast(
                    theme,
                    lang,
                    20,
                    &name,
                    icon(20),
                    got,
                    all.len(),
                    1.0,
                    (i % 30) as f32 / 60.0 / skin::toast_in(theme),
                )
            });
            measure("opening + BGRA", &mut |i| {
                st.motion.clock = (i % 30) as f32 / 60.0;
                let frame = draw(&st);
                std::hint::black_box(frame.bgra());
                frame
            });
            measure("focus + BGRA", &mut |i| {
                st.motion.clock = 10.0 + i as f32 / 60.0;
                st.motion.changed_at = 10.0 + (i / 15) as f32 * 0.25;
                st.cursor = (i / 15) % skin::per_page(theme);
                let frame = draw(&st);
                std::hint::black_box(frame.bgra());
                frame
            });
            st.cursor = 0;
            measure("tabs", &mut |i| {
                st.filter = if i / 30 % 2 == 0 {
                    Filter::Unlocked
                } else {
                    Filter::All
                };
                st.motion.from_filter = Some(if st.filter == Filter::All {
                    Filter::Unlocked
                } else {
                    Filter::All
                });
                st.motion.changed_at = 15.0 + (i / 30) as f32 * 0.5;
                st.motion.clock = 15.0 + i as f32 / 60.0;
                draw(&st)
            });
        }
        return;
    }
    if args.iter().any(|a| a == "--review") {
        for theme in Theme::ALL {
            let t = theme.tag();
            let pad = if theme == Theme::PlayStation {
                Device::PlayStation
            } else {
                Device::Xbox
            };
            let mut st = state(Filter::All, 0, pad);
            let draw = |st: &ListState, scale, file: &str| {
                save(
                    &skin::list(theme, lang, &pack, &p, &icon, st, scale),
                    &format!("{t}-{file}.png"),
                )
            };
            st.motion.clock = 0.1;
            draw(&st, 1.0, "open");
            st.motion.clock = 1.0;
            draw(&st, 1.0, "list");
            st.motion = ui::Motion {
                clock: 1.08,
                changed_at: 1.0,
                from_filter: Some(Filter::All),
                ..Default::default()
            };
            st.filter = Filter::Unlocked;
            st.cursor = 3;
            draw(&st, 1.0, "tab");
            st.motion.clock = 2.0;
            st.filter = Filter::All;
            st.page = 1;
            st.cursor = skin::per_page(theme) - 1;
            draw(&st, 1.0, "page2");
            st.page = 0;
            st.filter = Filter::Hundred;
            st.cursor = 0;
            draw(&st, 1.0, "100");
            st.hundred.time = Default::default();
            draw(&st, 0.75, "no-time");
            st.hundred.time = state(Filter::All, 0, pad).hundred.time;
            st.filter = Filter::Settings;
            let cfg = Config {
                theme,
                ..Default::default()
            };
            st.settings =
                achievements::settings::view(&cfg, lang, 10, "", pad == Device::PlayStation);
            draw(&st, 1.0, "settings");
            st.device = Device::Keys;
            st.settings.note = i18n::settings_words(lang).reset_ask.into();
            st.motion = ui::Motion {
                clock: 2.08,
                changed_at: 2.0,
                from_filter: Some(Filter::Settings),
                from_sel: 10,
                ..Default::default()
            };
            st.settings.sel = 11;
            draw(&st, 0.6, "moving");
            let mut hidden = achievements::pack::load(pack_dir.as_deref(), lang);
            hidden.hidden.insert(3);
            save(
                &skin::list(
                    theme,
                    lang,
                    &hidden,
                    &p,
                    &icon,
                    &state(Filter::All, 0, pad),
                    0.6,
                ),
                &format!("{t}-hidden.png"),
            );
            for (file, id, secret, sec, scale) in [
                ("toast", 20, false, 0.65, 1.0),
                ("toast-no-icon", 20, false, 0.65, 1.0),
                ("toast-pop", 20, false, 0.15, 1.0),
                ("toast-burst", 20, false, 0.4, 1.0),
                ("toast-burst-rare", 13, false, 0.5, 1.0),
                ("toast-rare", 13, false, 0.25, 1.0),
                ("toast-hidden", 20, true, 0.6, 1.0),
                ("toast-small", 13, false, 0.6, 0.6),
                ("toast-large", 13, true, 0.6, 2.0),
            ] {
                let n = ui::label(w, &pack, &p, id, true).0;
                let img = if file == "toast-no-icon" {
                    None
                } else {
                    icon(id)
                };
                save(
                    &skin::toast(
                        theme,
                        lang,
                        skin::Unlock { id, hidden: secret },
                        &n,
                        img,
                        got,
                        all.len(),
                        scale,
                        sec / skin::toast_in(theme),
                    ),
                    &format!("{t}-{file}.png"),
                );
            }
        }
        return;
    }
    if !docs {
        save(
            &ui::toast(w, &name, icon(20), got, all.len(), 1.0),
            "toast.png",
        );
        let (name, _, _) = ui::label(w, &pack, &p, 999, true);
        save(
            &ui::toast(w, &name, None, got, all.len(), 1.0),
            "toast-no-icon.png",
        );

        for (file, filter, page) in [
            ("list.png", Filter::All, 0),
            ("list-page3.png", Filter::All, 2),
            ("list-unlocked.png", Filter::Unlocked, 0),
        ] {
            save(
                &ui::list(
                    lang,
                    &pack,
                    &p,
                    &icon,
                    &state(filter, page, Device::Keys),
                    1.0,
                ),
                file,
            );
        }
        for (file, device) in [
            ("list-pad.png", Device::Xbox),
            ("list-ps.png", Device::PlayStation),
        ] {
            save(
                &ui::list(lang, &pack, &p, &icon, &state(Filter::All, 0, device), 1.0),
                file,
            );
        }
    }
    // every theme: toast (the Xbox one also half unfolded), list, settings
    for theme in Theme::ALL {
        let t = theme.tag();
        let device = if theme == Theme::PlayStation {
            Device::PlayStation
        } else {
            Device::Xbox
        };
        if !docs {
            let (name, _, _) = ui::label(w, &pack, &p, 20, true);
            save(
                &skin::toast(theme, lang, 20, &name, icon(20), got, all.len(), 1.0, 1.0),
                &format!("{t}-toast.png"),
            );
            save(
                &skin::toast(theme, lang, 20, &name, None, got, all.len(), 1.0, 1.0),
                &format!("{t}-toast-no-icon.png"),
            );
            if theme == Theme::Xbox {
                for k in [0.2, 0.5] {
                    save(
                        &skin::toast(theme, lang, 20, &name, icon(20), got, all.len(), 1.0, k),
                        &format!("{t}-toast-{k}.png"),
                    );
                }
            }

            save(
                &skin::list(
                    theme,
                    lang,
                    &pack,
                    &p,
                    &icon,
                    &state(Filter::All, 0, device),
                    1.0,
                ),
                &format!("{t}-list.png"),
            );
            if theme == Theme::Own {
                for height in [1080, 1440] {
                    let h = height as f32;
                    for (suffix, scale) in [
                        ("60", 0.6 * h / 934.0),
                        ("game", skin::list_scale(theme, h * 16.0 / 9.0, h, 1.0)),
                    ] {
                        save(
                            &skin::list(theme, lang, &pack, &p, &icon, &state(Filter::All, 0, device), scale),
                            &format!("own-list-{height}p-{suffix}.png"),
                        );
                    }
                }
            }
            let mut st = state(Filter::Settings, 0, Device::Keys);
            st.settings.note = achievements::i18n::settings_words(lang).reset_ask.into();
            save(
                &skin::list(theme, lang, &pack, &p, &icon, &st, 1.0),
                &format!("{t}-settings.png"),
            );
            save(
                &skin::list(
                    theme,
                    lang,
                    &pack,
                    &p,
                    &icon,
                    &state(Filter::Hundred, 0, device),
                    1.0,
                ),
                &format!("{t}-100.png"),
            );
            let mut mixed = state(Filter::Hundred, 0, device);
            for goal in mixed.hundred.goals.iter_mut().filter(|g| g.id == 0).take(3) {
                goal.have = Some(goal.need);
            }
            save(
                &skin::list(theme, lang, &pack, &p, &icon, &mixed, 1.0),
                &format!("{t}-100-states.png"),
            );
            mixed.hundred.percent = None;
            mixed.hundred.time = Default::default();
            mixed.hundred.save.clear();
            mixed.hundred.when.clear();
            save(
                &skin::list(theme, lang, &pack, &p, &icon, &mixed, 1.0),
                &format!("{t}-100-no-save.png"),
            );
            // the list as it opens, and right after a tab change
            for k in [0.0, 0.04, 0.08, 0.2, 0.35, 0.5] {
                let mut st = state(Filter::All, 0, device);
                st.motion.clock = k;
                save(
                    &skin::list(theme, lang, &pack, &p, &icon, &st, 1.0),
                    &format!("{t}-open-{k}.png"),
                );
                let mut st = state(Filter::Unlocked, 0, device);
                st.motion = ui::Motion {
                    clock: 5.0 + k,
                    changed_at: 5.0,
                    from_filter: Some(Filter::All),
                    from_page: 0,
                    from_sel: 0,
                };
                save(
                    &skin::list(theme, lang, &pack, &p, &icon, &st, 1.0),
                    &format!("{t}-tab-{k}.png"),
                );
            }
            // the toast a while after it came in (for themes whose toast keeps moving)
            save(
                &skin::toast(theme, lang, 20, &name, icon(20), got, all.len(), 1.0, 3.0),
                &format!("{t}-toast-later.png"),
            );
            for k in [0.0, 0.1, 0.3, 0.7, 1.5, 2.0, 4.0] {
                save(
                    &skin::toast(theme, lang, 20, &name, icon(20), got, all.len(), 1.0, k),
                    &format!("{t}-toast-frame-{k}.png"),
                );
            }
            let mut st = state(Filter::Settings, 0, Device::Keys);
            st.key = "Ctrl+Shift+A".into();
            st.settings.rows[8].value = st.key.clone();
            st.settings.sel = 8;
            st.settings.note = i18n::settings_words(lang).key_press.into();
            st.motion = ui::Motion {
                clock: 5.08,
                changed_at: 5.0,
                from_filter: Some(Filter::Settings),
                from_sel: 7,
                from_page: 0,
            };
            save(
                &skin::list(theme, lang, &pack, &p, &icon, &st, 1.0),
                &format!("{t}-key-recording.png"),
            );
        }
        // A six-second APNG storyboard, sampled at 20 fps. Uses exactly the runtime renderer.
        if docs || args.iter().any(|a| a == "--animate") {
            let scale = 0.75;
            let first = skin::list(
                theme,
                lang,
                &pack,
                &p,
                &icon,
                &state(Filter::All, 0, device),
                scale,
            );
            let width = first.w;
            let height = first.h + 116;
            let f = std::fs::File::create(out.join(format!("{t}-motion.png"))).unwrap();
            let mut e = png::Encoder::new(std::io::BufWriter::new(f), width as u32, height as u32);
            e.set_color(png::ColorType::Rgba);
            e.set_depth(png::BitDepth::Eight);
            e.set_compression(png::Compression::Best);
            e.set_filter(png::FilterType::Paeth);
            e.set_animated(120, 0).unwrap();
            e.set_frame_delay(1, 20).unwrap();
            let mut writer = e.write_header().unwrap();
            let mut previous = Vec::new();
            for frame in 0..120 {
                // Start on a useful poster even in viewers with no animation support.
                let time = ((frame + 13) % 120) as f32 / 20.0;
                let (filter, changed, from) = if time < 1.4 {
                    (Filter::All, 0.0, None)
                } else if time < 2.6 {
                    (Filter::Unlocked, 1.4, Some(Filter::All))
                } else if time < 3.8 {
                    (Filter::Hundred, 2.6, Some(Filter::Unlocked))
                } else {
                    (Filter::Settings, 3.8, Some(Filter::Hundred))
                };
                let mut st = state(filter, 0, device);
                st.motion = ui::Motion {
                    clock: time,
                    changed_at: changed,
                    from_filter: from,
                    from_sel: 2,
                    from_page: 0,
                };
                let cfg = Config {
                    theme,
                    ..Default::default()
                };
                st.settings =
                    achievements::settings::view(&cfg, lang, 2, "", device == Device::PlayStation);
                if time > 4.6 {
                    st.settings.sel = 10;
                    st.motion.changed_at = 4.6;
                    st.motion.from_filter = Some(Filter::Settings);
                }
                if time >= 0.85 && time < 1.4 {
                    st.cursor = 1;
                    st.motion.changed_at = 0.85;
                    st.motion.from_filter = Some(Filter::All);
                    st.motion.from_sel = 0;
                }
                let panel = skin::list(theme, lang, &pack, &p, &icon, &st, scale);
                let sample = time >= 4.95;
                let age = if sample { time - 4.95 } else { time };
                let id = if sample { 13 } else { 20 };
                let title = ui::label(w, &pack, &p, id, true).0;
                let toast = skin::toast(
                    theme,
                    lang,
                    id,
                    &title,
                    icon(id),
                    got,
                    all.len(),
                    scale,
                    age / skin::toast_in(theme),
                );
                let mut canvas = Canvas::new(width, height);
                canvas.rrect(
                    0.0,
                    0.0,
                    width as f32,
                    height as f32,
                    0.0,
                    achievements::gfx::Rgba::hex(0x111722),
                );
                let top = theme == Theme::PlayStation;
                canvas.place(&panel, 0, if top { 116 } else { 0 });
                let fade = if sample {
                    (6.0 - time) / 0.32
                } else {
                    (3.1 - time) / 0.45
                };
                let entry = if theme == Theme::Xbox {
                    1.0
                } else {
                    age / skin::toast_in(theme)
                };
                canvas.opacity(fade.min(entry));
                let x = if top {
                    width - toast.w - 12
                } else {
                    (width - toast.w) / 2
                };
                canvas.place(
                    &toast,
                    x,
                    if top {
                        14
                    } else {
                        first.h + (116 - toast.h) / 2
                    },
                );
                let pixels = canvas.rgba();
                if frame == 0 {
                    writer.write_image_data(&pixels).unwrap();
                } else {
                    let (mut x0, mut y0, mut x1, mut y1) = (width, height, 0, 0);
                    for i in 0..width * height {
                        if pixels[i * 4..i * 4 + 4] != previous[i * 4..i * 4 + 4] {
                            x0 = x0.min(i % width);
                            y0 = y0.min(i / width);
                            x1 = x1.max(i % width + 1);
                            y1 = y1.max(i / width + 1);
                        }
                    }
                    if x0 == width {
                        (x0, y0, x1, y1) = (0, 0, 1, 1);
                    }
                    writer.reset_frame_position().unwrap();
                    writer
                        .set_frame_dimension((x1 - x0) as u32, (y1 - y0) as u32)
                        .unwrap();
                    writer.set_frame_position(x0 as u32, y0 as u32).unwrap();
                    writer.set_blend_op(png::BlendOp::Source).unwrap();
                    let mut delta = Vec::with_capacity((x1 - x0) * (y1 - y0) * 4);
                    for row in y0..y1 {
                        delta.extend_from_slice(
                            &pixels[(row * width + x0) * 4..(row * width + x1) * 4],
                        );
                    }
                    writer.write_image_data(&delta).unwrap();
                }
                previous = pixels;
            }
        }
    }
    if docs {
        return;
    }
    let st = state(Filter::All, 0, Device::Keys);
    save(
        &ui::list(
            lang,
            &achievements::pack::load(None, lang),
            &p,
            &|_| None,
            &st,
            1.0,
        ),
        "list-no-pack.png",
    );

    // the emblem alone, on transparency
    let mut logo = Canvas::new(256, 256);
    ui::emblem(&mut logo, 128.0, 128.0, 120.0, true);
    let f = std::fs::File::create(out.join("logo.png")).unwrap();
    let mut e = png::Encoder::new(std::io::BufWriter::new(f), 256, 256);
    e.set_color(png::ColorType::Rgba);
    e.set_depth(png::BitDepth::Eight);
    e.write_header()
        .unwrap()
        .write_image_data(&logo.rgba())
        .unwrap();
}
