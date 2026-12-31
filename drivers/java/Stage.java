// Writes Staged.java, a subclass of the one component among the built classes,
// which gives it our picture to draw into. Run while the engine is built.
//
// usage: java -cp <classes> Stage <classes>

import java.awt.Component;
import java.io.File;
import java.io.IOException;
import java.lang.reflect.Modifier;
import java.nio.file.Files;
import java.nio.file.Path;
import java.util.ArrayList;
import java.util.List;

public final class Stage {
    public static void main(String[] args) throws IOException, ClassNotFoundException {
        List<String> found = new ArrayList<>();
        for (File file : new File(args[0]).listFiles()) {
            String name = file.getName().replaceFirst("\\.class$", "");
            if (name.equals(file.getName()) || name.contains("$")) {
                continue;
            }
            Class<?> type = Class.forName(name, false, Stage.class.getClassLoader());
            if (Component.class.isAssignableFrom(type) && !Modifier.isAbstract(type.getModifiers())) {
                found.add(name);
            }
        }
        if (found.size() != 1) {
            throw new IllegalStateException("not one component: " + found);
        }
        Files.writeString(Path.of("Staged.java"), """
            import java.awt.Graphics;

            public class Staged extends %s {
                @Override public Graphics getGraphics() {
                    return AppletHost.graphics();
                }

                @Override public void paint(Graphics g) {
                    super.paint(g);
                    AppletHost.painted();
                }

                // Without a screen, a repaint would never come.
                @Override public void repaint(long time, int x, int y, int w, int h) {
                    update(getGraphics());
                }
            }
            """.formatted(found.get(0)));
    }
}
