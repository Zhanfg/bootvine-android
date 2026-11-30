package bootvine;
public final class GridSizingTest {
    public static void main(String[] args) {
        for (int cols : new int[]{44,52,64,76}) {
            GridSizing qhd = new GridSizing(1440,3168,cols);
            GridSizing fhd = new GridSizing(1080,2376,cols);
            assert Math.abs(qhd.cellWidth/1440 - fhd.cellWidth/1080) < 0.0001f;
            assert Math.abs(qhd.usableHeight/3168f-fhd.usableHeight/2376f) < 0.001f;
            assert qhd.cellWidth * cols < 1440;
            assert fhd.cellWidth * cols < 1080;
        }
        assert GridSizing.parseColumns("44")==44;
        assert GridSizing.parseColumns("76")==76;
        assert GridSizing.parseColumns("0")==52;
        assert GridSizing.parseColumns("999")==52;
        assert GridSizing.parseColumns(null)==52;
        assert GridSizing.parseColumns("bad")==52;
        assert new GridSizing(1440,3168,52).cellWidth/new GridSizing(1440,3168,76).cellWidth > 1.45f;
        System.out.println("Grid geometry and input validation passed");
    }
}
