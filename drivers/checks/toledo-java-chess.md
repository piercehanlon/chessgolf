# Safety record: Toledo Java Chess

Source key: `https://nanochess.org/toledo_chess.java`
Saved copy: `web/nanochess.org/toledo_chess.java`
SHA-256 of the saved copy: `22cb446ef4c6a701525355d4c4ee728566415a1d12ac88219364f867c5c04ae5`
Second source key: `https://nanochess.org/archive/toledo_javascript_chess.zip`
Saved copy: `web/nanochess.org/archive__toledo_javascript_chess.zip`
SHA-256 of the saved copy: `c2eb1c0c06b0bd59048cb26dd7b3884508140b4df6b6dc21f4ef975c663e273f`
Both match the checksums listed in `sources.json`.
Date: 2026-12-29

This record covers only the files that the commands in `toledo-java-chess.engine` use. It was made by reading them. Nothing
from the downloads was built or run before it was written.

## Files read completely

| File | SHA-256 |
| --- | --- |
| `toledo_chess.java` | `22cb446ef4c6a701525355d4c4ee728566415a1d12ac88219364f867c5c04ae5` |
| `readme.txt` (in the zip) | `a4977afd53a69c82c139ffd2f64a7c51d83d57bc5b79d11fa9466f831c79d8de` |

## Looked at as data

The 13 pictures taken from the zip. Each is a GIF89a file of 8 by 8 pixels of 67 to 76 bytes, ending with the GIF end mark
and holding only a short copyright comment besides the picture. Together they are 967 bytes.

| File | SHA-256 |
| --- | --- |
| `0.gif` | `5a0e62ca0b46d76b880cb8187cb2e1b468cd59992dbd366213455d9ddd470fa0` |
| `1.gif` | `64910cfeb70ea353fafd9fa6fb306f680174e56885772fdfda8a1ad508e3380d` |
| `2.gif` | `ce6813161a81c3c149d0fecd287b1fa775c883c6d485aa26f5d8a4598be2d0e9` |
| `3.gif` | `bfeaf05336cef1110c89a533639a8283651b0cd71453db51b8f56d09fce5af94` |
| `4.gif` | `bf8f536fbb8a62e84243d6a3e228b0960d5ca0cfeae60aad6d449d796e5289f3` |
| `5.gif` | `42c89946eef7e797cecca94e0ac06716bfecd20b0b443711fe047d051c18de83` |
| `6.gif` | `e29b6204a48fe716dee7093de59bcfd52be22a5986bfe3c861012aa371a4d052` |
| `9.gif` | `3ade695009db00c35793617b660029291b086ec36bb412eb478da86e81354aff` |
| `10.gif` | `718a1d20f85ded32ce2b8ba7abc92995c38f7850ca2ce79fd4ae96a8921f4527` |
| `11.gif` | `99f82d3091de80225261a5729a0225c66091852aa39f3b885f2908e8b947ecc3` |
| `12.gif` | `6e98894c850a41cc3bb9aa5c64343f0c2d724540dc9070c4d78c86c8a8a6632f` |
| `13.gif` | `63328923cd84277deb6ccbd99e494c78345e1abf6b873d58bbc6063dd8e834c6` |
| `14.gif` | `188753d3f9198ddf2c06e78e9fc211007d9211d7cf67a896f56a1d6e02aa0bc7` |

The other files of the zip (five web pages) are not taken out and not used.

## What was found

- Build: `javac` compiles the file together with our own host. Run: `java`, which starts our host, which creates the applet.
- The source is deliberately tiny and was read whole. It imports only `java.applet`, `java.awt.event` and `java.awt`.
- It loads pictures named `0.gif` to `14.gif` (not 7 or 8) from the folder of its page, draws on its own graphics and listens
  to the mouse. It opens no file or network connection itself, starts no program, starts no thread, reads no property or
  environment variable and uses no reflection or native code.
- The search `X` runs inside the mouse event. Its recursion is bounded by the search depth.
- A click outside the board gives an index outside the meant squares. The host sends only clicks inside the board.

## What the sealed setup still has to prevent

- Any network use, reading the home folder, writing outside the run folder and the private temporary folder.
- Running on without end: the time limit and the end of the sandbox must stop it.

Result: may run
