//! Farben, Schriften und Maße nach der Vorlage: Lavendel-Seitenleiste, weißes Blatt mit
//! schwarzer Kante, Pastell-Marker, gelbe Hervorhebungen und eine Handschrift für Akzente.

use rune::tok::{Family, TextStyle};
use rune::Color;

pub const SANS: &str = "Archivo";
pub const HAND: &str = "Caveat";

pub static FONTS: &[&[u8]] = &[
    include_bytes!("../../assets/fonts/Archivo.ttf"),
    include_bytes!("../../assets/fonts/Caveat.ttf"),
];

/// Abstände: ein Raster aus Vielfachen von 4.
pub const S1: f32 = 4.0;
pub const S2: f32 = 8.0;
pub const S3: f32 = 12.0;
pub const S4: f32 = 16.0;
pub const S5: f32 = 24.0;
pub const S6: f32 = 32.0;

/// Radien: Karten und Kästen bleiben eckig wie in der Vorlage, Bedienelemente leicht gerundet.
pub const R_KLEIN: f32 = 3.0;
pub const R: f32 = 5.0;

/// Höhen von Bedienelementen.
pub const H: f32 = 36.0;
pub const H_KLEIN: f32 = 30.0;

/// Linienstärken: Rahmen von Karten und Bedienelementen, Trennlinien.
pub const RAHMEN: f32 = 1.2;

pub fn c(hex: u32) -> Color {
    Color::srgb(hex)
}

pub fn tinte() -> Color {
    c(0x1d1c22)
}
pub fn tinte_weich() -> Color {
    c(0x55545e)
}
pub fn tinte_leise() -> Color {
    c(0x9796a2)
}
pub fn seitenleiste() -> Color {
    c(0xf3eef8)
}
pub fn papier() -> Color {
    c(0xffffff)
}
pub fn linie() -> Color {
    c(0xe7e4ec)
}
pub fn zelle() -> Color {
    c(0xf5f4f8)
}
pub fn zelle_rand() -> Color {
    c(0xe9e7ef)
}
pub fn grau() -> Color {
    c(0xd3d2da)
}
pub fn gelb() -> Color {
    c(0xf6c744)
}
pub fn gelb_weich() -> Color {
    c(0xfdf0c4)
}
pub fn gelb_badge() -> Color {
    c(0xfbe1a0)
}
pub fn fortschritt() -> Color {
    c(0xe46f8b)
}
pub fn fortschritt_spur() -> Color {
    c(0xf6dbe2)
}
pub fn hover() -> Color {
    c(0x1d1c22).alpha(0.05)
}
pub fn rot() -> Color {
    c(0xc0392b)
}
pub fn gruen() -> Color {
    c(0x2e8b57)
}
pub fn auswahl() -> Color {
    c(0xfff7dc)
}

/// Pastellfarben für Kurse und Zeilenmarker (wie die Monatslabels der Vorlage).
pub fn marker(i: usize) -> Color {
    const M: [u32; 8] = [0xf8c9d4, 0xf9d9b5, 0xf6e7a1, 0xcdebcf, 0xcfe3f6, 0xe2d5f4, 0xc9ece7, 0xf6d0c2];
    c(M[i % M.len()])
}

/// Farbe einer Stufe von -2 bis +2.
pub fn stufe(p: i8) -> Color {
    match p {
        -2 => c(0xf09aae),
        -1 => c(0xf8d0da),
        0 => c(0xe4e2ea),
        1 => c(0xc9ead0),
        _ => c(0x86cf9b),
    }
}


const fn s(size: f32, weight: f32) -> TextStyle {
    TextStyle::new(size, weight).family(Family::Named(SANS))
}

const fn h(size: f32, weight: f32) -> TextStyle {
    TextStyle::new(size, weight).family(Family::Named(HAND))
}

pub const TITEL: TextStyle = s(40.0, 800.0).tracking(-0.8).lh(46.0);
pub const TITEL_HAND: TextStyle = h(50.0, 600.0).lh(46.0);
pub const HAND_KLEIN: TextStyle = h(21.0, 500.0);
pub const APP_TITEL: TextStyle = s(17.0, 800.0).tracking(-0.3).lh(19.0);
pub const ABSCHNITT: TextStyle = s(17.0, 800.0).tracking(-0.2);
pub const TEXT: TextStyle = s(13.5, 400.0);
pub const TEXT_FETT: TextStyle = s(13.5, 650.0);
pub const KLEIN: TextStyle = s(11.5, 500.0);
pub const KLEIN_FETT: TextStyle = s(11.5, 700.0);
pub const WINZIG: TextStyle = s(10.0, 500.0);
pub const NAV: TextStyle = s(13.0, 500.0);
pub const ZAHL: TextStyle = s(30.0, 800.0).tracking(-0.6).features("'tnum' 1");
pub const ZAHL_KLEIN: TextStyle = s(13.0, 700.0).features("'tnum' 1");
pub const NAME_GROSS: TextStyle = s(26.0, 800.0).tracking(-0.4);
pub const KNOPF: TextStyle = s(13.0, 650.0);
pub const TASTE: TextStyle = s(11.0, 700.0);
pub const EINGABE: TextStyle = s(14.0, 450.0);
