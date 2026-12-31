// A stand-in for the checks of the java family. It knows no chess: it moves any
// White piece where it is told, and answers with set moves. Its parameter "how"
// chooses the behaviour that check.py asks for.

import java.applet.Applet;
import java.awt.Color;
import java.awt.Graphics;
import java.awt.event.MouseAdapter;
import java.awt.event.MouseEvent;

public class StandIn extends Applet {
    private static final String KINDS = "pnbrqk";

    // Squares from the top left of the screen: a8 is 0 and h1 is 63.
    private final char[] board =
        ("rnbqkbnrpppppppp................................PPPPPPPPRNBQKBNR").toCharArray();
    private int chosen = -1;

    @Override public void init() {
        addMouseListener(new MouseAdapter() {
            @Override public void mouseReleased(MouseEvent e) {
                click(e.getY() / 40 * 8 + e.getX() / 40);
            }
        });
    }

    private void click(int square) {
        if (Character.isUpperCase(board[square])) {
            chosen = square;
            redraw();
        } else if (chosen >= 0) {
            shift(chosen, square);
            chosen = -1;
            redraw();
            answer();
        }
    }

    private void answer() {
        switch (getParameter("how")) {
            case "ok" -> shift(12, 28);          // e7e5
            case "illegal" -> shift(56, 0);      // a1a8
            case "wrong-ruling" -> {
                showStatus("checkmate");
                shift(12, 28);
            }
            case "silence" -> { }
            case "crash" -> throw new IllegalStateException("crash on purpose");
            case "flood" -> {
                while (true) {
                    System.out.println("flood");
                }
            }
            default -> throw new IllegalArgumentException("unknown behaviour");
        }
        redraw();
    }

    private void shift(int from, int to) {
        board[to] = board[from];
        board[from] = '.';
    }

    private void redraw() {
        paint(getGraphics());
    }

    @Override public void paint(Graphics g) {
        for (int square = 0; square < 64; square++) {
            int x = square % 8 * 40, y = square / 8 * 40;
            g.setColor((square / 8 + square % 8) % 2 == 0 ? Color.LIGHT_GRAY : Color.GRAY);
            g.fillRect(x, y, 40, 40);
            if (square == chosen) {
                g.setColor(Color.YELLOW);
                g.drawRect(x, y, 39, 39);
            }
            char piece = board[square];
            if (piece != '.') {
                // A bar whose length tells the kind, over a block of the side.
                g.setColor(Color.RED);
                g.fillRect(x + 8, y + 8, 4 + 4 * KINDS.indexOf(Character.toLowerCase(piece)), 8);
                g.setColor(Character.isUpperCase(piece) ? Color.WHITE : Color.BLACK);
                g.fillRect(x + 8, y + 20, 24, 12);
            }
        }
    }
}
