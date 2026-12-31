// Runs one applet, or other AWT component, without a screen. It gives it a
// picture to draw into, sends it mouse clicks and reads the picture back.
//
// It knows no chess. It knows a board of 8 by 8 rectangles, compares pictures
// with each other, and takes the names of the pieces in the first picture from
// its arguments. It never reads the fields of the component.
//
// usage: java -jar play.jar <width> <height> <8 rows> [name=value...]
//   The rows are the board as first drawn, top row first, with '.' for an empty
//   square. A name=value is passed to the applet as its parameter.
//
// Standard input takes one move to a line, such as e2e4: a click on the first
// square and one on the second, with a at the left and 1 at the bottom.
// Standard output has the board as eight lines, first at the start and then each
// time the component has drawn a different one in answer to the second click.
// "not taken" means that it drew no different board for the two clicks. What
// the component itself prints passes through unchanged.
//
// Two things here change what the Java library does, and nothing in the engine:
// - java.awt.headless is true, and no X server is used. The Applet constructor
//   refuses to run like that, so the library's own headless flag is false only
//   while the component is constructed. This needs
//   "Add-Opens: java.desktop/java.awt" in the manifest of play.jar.
// - A component without a screen has no graphics of its own, so the class
//   Staged, made by Stage, returns ours from getGraphics().

import java.applet.Applet;
import java.applet.AppletContext;
import java.applet.AppletStub;
import java.applet.AudioClip;
import java.awt.Color;
import java.awt.Component;
import java.awt.Graphics;
import java.awt.GraphicsEnvironment;
import java.awt.Image;
import java.awt.event.MouseEvent;
import java.awt.image.BufferedImage;
import java.io.BufferedReader;
import java.io.File;
import java.io.FileDescriptor;
import java.io.FileOutputStream;
import java.io.IOException;
import java.io.InputStream;
import java.io.InputStreamReader;
import java.io.PrintStream;
import java.lang.reflect.Field;
import java.net.URL;
import java.util.ArrayList;
import java.util.Collections;
import java.util.Enumeration;
import java.util.Iterator;
import java.util.List;
import javax.imageio.ImageIO;

public final class AppletHost implements AppletStub, AppletContext {
    /** Pixels left out at each edge of a square, where a mark may be drawn. */
    private static final int EDGE = 4;

    private static final PrintStream OUT =
        new PrintStream(new FileOutputStream(FileDescriptor.out), true);

    private static BufferedImage picture;
    private static Component component;
    private static int width, height;
    private static final java.util.Map<String, String> parameters = new java.util.HashMap<>();

    /** The pixels of each empty square, by shade. */
    private static final int[][] empty = new int[2][];
    /** The looks of each piece: its name, and its pixels where they differ. */
    private static final List<Character> names = new ArrayList<>();
    private static final List<int[]> looks = new ArrayList<>();

    /** While the second click runs, a different board is printed at once. */
    private static boolean reporting, reported;
    private static String shown;

    /** For Staged.getGraphics(). */
    static Graphics graphics() {
        return picture.createGraphics();
    }

    /** Called after each time the component has painted. */
    static void painted() {
        if (!reporting) {
            return;
        }
        String board = read();
        if (!board.equals(shown)) {
            shown = board;
            reported = true;
            OUT.print(board);
            OUT.flush();
        }
    }

    public static void main(String[] args) throws Exception {
        System.setProperty("java.awt.headless", "true");
        System.setOut(OUT);
        // A component that fails ends the program, as a crash.
        Thread.setDefaultUncaughtExceptionHandler((thread, failure) -> {
            failure.printStackTrace(OUT);
            System.exit(1);
        });
        width = Integer.parseInt(args[0]);
        height = Integer.parseInt(args[1]);
        for (int i = 10; i < args.length; i++) {
            String[] pair = args[i].split("=", 2);
            parameters.put(pair[0], pair.length > 1 ? pair[1] : "");
        }
        picture = new BufferedImage(width, height, BufferedImage.TYPE_INT_RGB);
        component = construct();
        component.setSize(width, height);
        AppletHost host = new AppletHost();
        if (component instanceof Applet applet) {
            applet.setStub(host);
            applet.init();
            applet.start();
        }
        Graphics first = graphics();
        first.setColor(Color.WHITE);
        first.fillRect(0, 0, width, height);
        component.paint(first);
        learn(args);
        shown = read();
        OUT.print(shown);
        OUT.flush();
        BufferedReader in = new BufferedReader(new InputStreamReader(System.in));
        for (String line; (line = in.readLine()) != null; ) {
            if (!line.matches("[a-h][1-8][a-h][1-8][qrbn]?")) {
                OUT.println("unknown input");
                continue;
            }
            click(line.charAt(0) - 'a', '8' - line.charAt(1));
            reporting = true;
            reported = false;
            click(line.charAt(2) - 'a', '8' - line.charAt(3));
            reporting = false;
            if (!reported) {
                OUT.println("not taken");
            }
        }
        System.exit(0);
    }

    private static Component construct() throws Exception {
        // Their native parts are set up while the library is still headless.
        for (String name : new String[] {
                "java.awt.Component", "java.awt.Container", "java.awt.Panel",
                "java.applet.Applet"}) {
            Class.forName(name);
        }
        GraphicsEnvironment.isHeadless();
        picture.createGraphics().dispose();
        Field headless = GraphicsEnvironment.class.getDeclaredField("headless");
        headless.setAccessible(true);
        headless.set(null, Boolean.FALSE);
        try {
            return (Component) Class.forName("Staged").getConstructor().newInstance();
        } finally {
            headless.set(null, Boolean.TRUE);
        }
    }

    /** A press, a release and a click in the middle of a square. */
    private static void click(int column, int row) {
        int x = (2 * column + 1) * width / 16, y = (2 * row + 1) * height / 16;
        for (int id : new int[] {
                MouseEvent.MOUSE_PRESSED, MouseEvent.MOUSE_RELEASED, MouseEvent.MOUSE_CLICKED}) {
            component.dispatchEvent(new MouseEvent(
                component, id, System.currentTimeMillis(), 0, x, y, 1, false, MouseEvent.BUTTON1));
        }
    }

    private static int[] square(int column, int row) {
        int x = column * width / 8 + EDGE, y = row * height / 8 + EDGE;
        int w = width / 8 - 2 * EDGE, h = height / 8 - 2 * EDGE;
        return picture.getRGB(x, y, w, h, null, 0, w);
    }

    private static void learn(String[] args) {
        for (int row = 0; row < 8; row++) {
            for (int column = 0; column < 8; column++) {
                if (args[2 + row].charAt(column) == '.') {
                    empty[(row + column) % 2] = square(column, row);
                }
            }
        }
        for (int row = 0; row < 8; row++) {
            for (int column = 0; column < 8; column++) {
                char name = args[2 + row].charAt(column);
                if (name == '.') {
                    continue;
                }
                int[] pixels = square(column, row), ground = empty[(row + column) % 2];
                for (int i = 0; i < pixels.length; i++) {
                    if (pixels[i] == ground[i]) {
                        pixels[i] = 0; // getRGB never gives 0: its alpha is full
                    }
                }
                names.add(name);
                looks.add(pixels);
            }
        }
    }

    /**
     * The name that fits a square: a piece's pixels laid on the empty square of
     * that shade. A few pixels may differ, where a color of a piece is that of
     * one shade. '?' if nothing fits or two names fit equally well.
     */
    private static char name(int column, int row) {
        int[] pixels = square(column, row), ground = empty[(row + column) % 2];
        int allowed = pixels.length / 50, best = differ(pixels, ground, null, allowed);
        char found = best <= allowed ? '.' : '?';
        for (int n = 0; n < looks.size(); n++) {
            int count = differ(pixels, ground, looks.get(n), allowed);
            if (count < best && count <= allowed) {
                best = count;
                found = names.get(n);
            } else if (count == best && count <= allowed && names.get(n) != found) {
                found = '?';
            }
        }
        return found;
    }

    private static int differ(int[] pixels, int[] ground, int[] look, int allowed) {
        int count = 0;
        for (int i = 0; i < pixels.length && count <= allowed; i++) {
            int wanted = look == null || look[i] == 0 ? ground[i] : look[i];
            if (pixels[i] != wanted) {
                count++;
            }
        }
        return count;
    }

    private static String read() {
        StringBuilder board = new StringBuilder();
        for (int row = 0; row < 8; row++) {
            for (int column = 0; column < 8; column++) {
                board.append(name(column, row));
            }
            board.append('\n');
        }
        return board.toString();
    }

    // What an applet may ask of its page.

    private static URL here(String name) {
        try {
            return new File(name).getAbsoluteFile().toURI().toURL();
        } catch (IOException e) {
            throw new IllegalStateException(e);
        }
    }

    @Override public boolean isActive() { return true; }
    @Override public URL getDocumentBase() { return here("page.html"); }
    @Override public URL getCodeBase() { return here("."); }
    @Override public String getParameter(String name) { return parameters.get(name); }
    @Override public AppletContext getAppletContext() { return this; }
    @Override public void appletResize(int w, int h) { }

    /** Pictures are read whole, so that drawing them is complete at once. */
    @Override public Image getImage(URL url) {
        try {
            Image image = "file".equals(url.getProtocol()) ? ImageIO.read(url) : null;
            if (image != null) {
                return image;
            }
        } catch (IOException e) {
            // Reported below.
        }
        OUT.println("cannot read the picture " + url.getPath());
        System.exit(1);
        return null;
    }

    @Override public void showStatus(String status) { OUT.println("status: " + status); }
    @Override public AudioClip getAudioClip(URL url) { return null; }
    @Override public Applet getApplet(String name) { return null; }
    @Override public Enumeration<Applet> getApplets() { return Collections.emptyEnumeration(); }
    @Override public void showDocument(URL url) { }
    @Override public void showDocument(URL url, String target) { }
    @Override public void setStream(String key, InputStream stream) { }
    @Override public InputStream getStream(String key) { return null; }
    @Override public Iterator<String> getStreamKeys() { return Collections.emptyIterator(); }
}
