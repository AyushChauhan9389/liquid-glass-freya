/// 1 around the middle of the grid, falling to 0 at its edge.
fn fade(col: usize, row: usize, cols: usize, rows: usize) -> f32 {
    let (c, r) = (cols as f32, rows as f32);
    let d = ((col as f32 - (c - 1.) / 2.) / (c / 2.)).hypot((row as f32 - (r - 1.) / 2.) / (r / 2.));
    ((1. - d) / 0.45).clamp(0., 1.)
}

/// The docs' stage: `relative isolate flex h-[22rem] w-full max-w-xl items-center justify-center`,
/// with the Press demo's fine grid behind it, centred (40 px cells, each drawing its own top and
/// left line, `bg-white/10`).
fn stage(demo: impl IntoElement) -> Rect {
    const COLS: usize = 13;
    const ROWS: usize = 7;
    let cells = (0..COLS * ROWS).map(|i| {
        let (col, row) = (i % COLS, i / COLS);
        let line = |w: f32, h: f32| rect().position(Position::new_absolute()).width(Size::px(w)).height(Size::px(h)).background((255, 255, 255, 26));
        rect()
            .position(Position::new_absolute().left(col as f32 * 40.).top(row as f32 * 40.))
            .width(Size::px(40.))
            .height(Size::px(40.))
            .opacity(fade(col, row, COLS, ROWS))
            .child(line(40., 1.))
            .child(line(1., 40.))
            .into()
    });
    let grid = rect().width(Size::px(COLS as f32 * 40.)).height(Size::px(ROWS as f32 * 40.)).children(cells.collect::<Vec<Element>>());
    rect()
        .width(Size::fill())
        .max_width(Size::px(576.))
        .height(Size::px(352.))
        .child(rect().position(Position::new_absolute()).width(Size::fill()).height(Size::fill()).center().child(grid))
        .child(rect().position(Position::new_absolute()).width(Size::fill()).height(Size::fill()).center().child(demo))
}
