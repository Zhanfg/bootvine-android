package bootvine;

/** Resolution-relative geometry: identical physical proportions across modes of one panel. */
final class GridSizing {
    final int padTop, usableHeight;
    final float cellWidth;
    static final int DEFAULT = 52;
    static int parseColumns(String raw) {
        if (raw == null) return DEFAULT;
        try {
            int n = Integer.parseInt(raw.trim());
            return n >= 44 && n <= 76 ? n : DEFAULT;
        } catch (NumberFormatException ignored) { return DEFAULT; }
    }
    GridSizing(int width, int height, int columns) {
        if (width <= 0 || height <= 0 || columns < 44 || columns > 76)
            throw new IllegalArgumentException("invalid display geometry");
        padTop = Math.round(height / 25f);
        usableHeight = height - padTop - Math.round(height / 36f);
        cellWidth = (width - 2 * Math.round(width / 36f)) / (float)columns;
    }
}
