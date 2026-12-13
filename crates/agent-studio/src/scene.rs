use crate::sprites::{FaceDir, Rgba, hex};

pub const NATIVE_W: usize = 176;
pub const NATIVE_H: usize = 68;

pub const DESK_COUNT: usize = 5;
pub const DESK_CENTERS: [f32; DESK_COUNT] = [40.0, 64.0, 88.0, 112.0, 136.0];
pub const SEATED_FOOT_Y: f32 = 47.0;
pub const INTERACT_FOOT_Y: f32 = 48.0;
pub const LANE_LEFT_Y: f32 = 54.0;
pub const LANE_RIGHT_Y: f32 = 59.0;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum SpotId {
    Desk(usize),
    Coffee,
    Window,
    Shelf,
    Plant,
    LoungeLeft,
    LoungeRight,
    RugLeft,
    CenterAir,
    LoungeCenter,
    RadarSpot,
    RugRight,
}

#[derive(Debug, Clone, Copy)]
pub struct SpotAnchor {
    pub x: f32,
    pub foot_y: f32,
    pub face: FaceDir,
    pub exclusive: bool,
}

pub fn anchor_for(spot: SpotId) -> SpotAnchor {
    match spot {
        SpotId::Desk(i) => SpotAnchor {
            x: DESK_CENTERS[i.min(DESK_COUNT - 1)],
            foot_y: SEATED_FOOT_Y,
            face: FaceDir::Front,
            exclusive: false,
        },
        SpotId::Coffee => SpotAnchor {
            x: 24.0,
            foot_y: INTERACT_FOOT_Y,
            face: FaceDir::Left,
            exclusive: true,
        },
        SpotId::Window => SpotAnchor {
            x: 27.0,
            foot_y: 45.0,
            face: FaceDir::Left,
            exclusive: true,
        },
        SpotId::Shelf => SpotAnchor {
            x: 152.0,
            foot_y: INTERACT_FOOT_Y,
            face: FaceDir::Right,
            exclusive: true,
        },
        SpotId::Plant => SpotAnchor {
            x: 153.0,
            foot_y: INTERACT_FOOT_Y,
            face: FaceDir::Right,
            exclusive: true,
        },
        SpotId::LoungeLeft => SpotAnchor {
            x: 61.0,
            foot_y: LANE_RIGHT_Y,
            face: FaceDir::Front,
            exclusive: false,
        },
        SpotId::LoungeRight => SpotAnchor {
            x: 121.0,
            foot_y: LANE_LEFT_Y,
            face: FaceDir::Front,
            exclusive: false,
        },
        SpotId::RugLeft => SpotAnchor {
            x: 52.0,
            foot_y: 57.0,
            face: FaceDir::Front,
            exclusive: false,
        },
        SpotId::CenterAir => SpotAnchor {
            x: 74.0,
            foot_y: 55.0,
            face: FaceDir::Front,
            exclusive: false,
        },
        SpotId::LoungeCenter => SpotAnchor {
            x: 88.0,
            foot_y: 58.0,
            face: FaceDir::Front,
            exclusive: false,
        },
        SpotId::RadarSpot => SpotAnchor {
            x: 108.0,
            foot_y: 55.0,
            face: FaceDir::Front,
            exclusive: false,
        },
        SpotId::RugRight => SpotAnchor {
            x: 126.0,
            foot_y: 58.0,
            face: FaceDir::Front,
            exclusive: false,
        },
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum DayPeriod {
    Morning,
    Afternoon,
    Dusk,
    Night,
}

impl DayPeriod {
    pub fn from_hour(hour: u32) -> Self {
        match hour {
            6..=11 => DayPeriod::Morning,
            12..=16 => DayPeriod::Afternoon,
            17..=19 => DayPeriod::Dusk,
            _ => DayPeriod::Night,
        }
    }
}

pub struct Canvas {
    pub w: usize,
    pub h: usize,
    pub pixels: Vec<u8>,
}

impl Canvas {
    pub fn new(w: usize, h: usize, bg: Rgba) -> Self {
        let mut pixels = Vec::with_capacity(w * h * 4);
        for _ in 0..(w * h) {
            pixels.extend_from_slice(&bg);
        }
        Self { w, h, pixels }
    }

    #[inline]
    pub fn set_px(&mut self, x: isize, y: isize, c: Rgba) {
        if x < 0 || y < 0 || x as usize >= self.w || y as usize >= self.h {
            return;
        }
        let idx = (y as usize * self.w + x as usize) * 4;
        if c[3] == 255 {
            self.pixels[idx..idx + 4].copy_from_slice(&c);
        } else if c[3] > 0 {
            let a = c[3] as f32 / 255.0;
            let inv = 1.0 - a;
            self.pixels[idx] = (c[0] as f32 * a + self.pixels[idx] as f32 * inv).round() as u8;
            self.pixels[idx + 1] =
                (c[1] as f32 * a + self.pixels[idx + 1] as f32 * inv).round() as u8;
            self.pixels[idx + 2] =
                (c[2] as f32 * a + self.pixels[idx + 2] as f32 * inv).round() as u8;
            self.pixels[idx + 3] = 255;
        }
    }

    pub fn fill_rect(&mut self, x: isize, y: isize, w: isize, h: isize, c: Rgba) {
        for py in y..(y + h) {
            for px in x..(x + w) {
                self.set_px(px, py, c);
            }
        }
    }
}

pub fn draw_background(
    c: &mut Canvas,
    period: DayPeriod,
    someone_holding_mug: bool,
    watering_plant: bool,
    tick: usize,
) {
    // Wall + trim + dado
    c.fill_rect(0, 0, NATIVE_W as isize, 46, hex("#0e1526"));
    c.fill_rect(0, 39, NATIVE_W as isize, 1, hex("#18233c"));
    c.fill_rect(0, 40, NATIVE_W as isize, 6, hex("#121b30"));
    c.fill_rect(0, 46, NATIVE_W as isize, 1, hex("#1d2b48"));

    // Checkered floor
    let floor_a = hex("#090e18");
    let floor_b = hex("#0c1321");
    for y in 47..NATIVE_H {
        for x in 0..NATIVE_W {
            let tile = ((x / 6) + ((y - 47) / 4)) % 2;
            c.set_px(
                x as isize,
                y as isize,
                if tile == 0 { floor_a } else { floor_b },
            );
        }
    }

    // Subtle central rug under walkway
    c.fill_rect(32, 51, 112, 13, hex("#141e35"));
    c.fill_rect(33, 52, 110, 11, hex("#10182b"));
    c.fill_rect(35, 53, 106, 1, hex("#192542"));
    c.fill_rect(35, 61, 106, 1, hex("#192542"));

    // Window (x=6..26, y=5..24, center=16)
    c.fill_rect(6, 5, 20, 19, hex("#1f2e4d"));
    let (sky_top, sky_bot) = match period {
        DayPeriod::Morning => (hex("#2563eb"), hex("#7dd3fc")),
        DayPeriod::Afternoon => (hex("#1d4ed8"), hex("#60a5fa")),
        DayPeriod::Dusk => (hex("#312e81"), hex("#f97316")),
        DayPeriod::Night => (hex("#070c17"), hex("#091122")),
    };
    for y in 6..23 {
        let col = if y < 14 { sky_top } else { sky_bot };
        c.fill_rect(7, y, 18, 1, col);
    }
    if period == DayPeriod::Night {
        // Moon + stars
        c.fill_rect(20, 8, 3, 3, hex("#fef08a"));
        c.set_px(22, 8, sky_top);
        for (sx, sy) in [(10, 9), (14, 12), (10, 19), (20, 20), (22, 17)] {
            c.set_px(sx, sy, hex("#93c5fd"));
        }
    } else if period == DayPeriod::Morning || period == DayPeriod::Afternoon {
        c.fill_rect(20, 8, 3, 3, hex("#fde047"));
        // Subtle cloud
        c.fill_rect(9, 11, 5, 2, hex("#e0f2fe"));
    }
    // Window crossbars
    c.fill_rect(15, 6, 2, 17, hex("#1a2640"));
    c.fill_rect(7, 14, 18, 1, hex("#1a2640"));

    // Coffee station (x=4..20, y=27..46)
    c.fill_rect(5, 36, 14, 10, hex("#1d2842"));
    c.fill_rect(4, 35, 16, 2, hex("#2c3c60"));
    // Espresso machine
    c.fill_rect(6, 27, 6, 8, hex("#334155"));
    c.fill_rect(7, 28, 4, 3, hex("#1e293b"));
    c.set_px(9, 29, hex("#fb7185"));
    c.fill_rect(7, 32, 3, 3, hex("#e2e8f0"));
    // Counter mug (hidden when an actor is holding it!)
    if !someone_holding_mug {
        c.fill_rect(14, 32, 4, 3, hex("#cbd5e1"));
        let steam_step = tick % 6;
        if steam_step < 4 {
            c.set_px(15, 30 - (steam_step as isize / 2), [203, 213, 225, 160]);
        }
    }

    // Bookshelf (right wall: x=158..170, y=10..29)
    c.fill_rect(158, 10, 12, 20, hex("#1c2740"));
    c.fill_rect(159, 11, 10, 8, hex("#0f172a"));
    c.fill_rect(159, 20, 10, 8, hex("#0f172a"));
    for (i, col) in ["#d97757", "#60a5fa", "#fbbf24", "#a78bfa", "#34d399"]
        .iter()
        .enumerate()
    {
        c.fill_rect(159 + i as isize * 2, 13, 2, 6, hex(col));
    }
    for (i, col) in ["#4ade80", "#f472b6", "#38bdf8", "#cbd5e1", "#f59e0b"]
        .iter()
        .enumerate()
    {
        c.fill_rect(159 + i as isize * 2, 22, 2, 6, hex(col));
    }

    // 5 Desks (back layer: 16px wide desks + chairs + 10px monitors with 8px gap between desks)
    for &cx_f in &DESK_CENTERS {
        let cx = cx_f as isize;
        // Desk top & body
        c.fill_rect(cx - 8, 34, 16, 2, hex("#334466"));
        c.fill_rect(cx - 8, 36, 16, 3, hex("#23304c"));
        c.fill_rect(cx - 7, 39, 2, 7, hex("#172035"));
        c.fill_rect(cx + 5, 39, 2, 7, hex("#172035"));
        // Chair behind seated position
        c.fill_rect(cx - 4, 41, 8, 2, hex("#1c2742"));
        c.fill_rect(cx - 1, 43, 2, 4, hex("#141d31"));
        // Monitor frame + stand + keyboard
        c.fill_rect(cx - 5, 23, 10, 8, hex("#273552"));
        c.fill_rect(cx - 4, 24, 8, 6, hex("#09101d"));
        c.fill_rect(cx - 1, 31, 2, 2, hex("#475569"));
        c.fill_rect(cx - 3, 33, 6, 1, hex("#64748b"));
    }

    // Potted plant (x=160..168, y=33..46)
    c.fill_rect(161, 41, 6, 5, hex("#9a4d36"));
    c.fill_rect(160, 40, 8, 2, hex("#b45b3e"));
    let leaf_pixels = [
        (163, 34),
        (164, 35),
        (161, 36),
        (165, 36),
        (162, 37),
        (164, 37),
        (166, 37),
        (163, 38),
        (164, 38),
        (162, 39),
        (165, 39),
    ];
    for (lx, ly) in leaf_pixels {
        let col = if watering_plant && (lx + ly + tick as isize) % 3 == 0 {
            hex("#6ee7b7")
        } else if (lx + ly) % 2 == 0 {
            hex("#34d399")
        } else {
            hex("#10b981")
        };
        c.set_px(lx, ly, col);
    }
}
