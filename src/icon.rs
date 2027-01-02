// L'icona, su una griglia di 32: una H su una paletta, con la gamba destra fatta dalle tre tessere della HUD. La usano sia il programma sia `build.rs`, che la mette nel file .exe.
pub const ICON: [(u32, u32, u32, u32, u32); 8] = [
    (0, 0, 32, 16, 0x3560c8), (0, 16, 32, 16, 0x3f6fe0),
    (4, 4, 8, 24, 0xffffff), (12, 11, 8, 10, 0xffffff), (20, 4, 8, 8, 0xffffff), (20, 12, 8, 8, 0xff8052), (20, 20, 8, 8, 0xffd23f),
    // Il perno della paletta passa sopra a tutto.
    (0, 15, 32, 2, 0x1c3a86),
];
