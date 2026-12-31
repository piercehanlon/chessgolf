# Safety record: P4wn 5K

Source key: `git:https://github.com/douglasbagnall/p4wn`
Saved copy: `github/douglasbagnall__p4wn-fcdda9f5d7ae.tar.gz`
Commit: `fcdda9f5d7ae34bbbacc4caacdc78507b6a20394`
SHA-256 of the saved copy: `32ec95bc6f536b3b95030362833a4304356deabfe7a107948733fb38699adaf9`
This matches the checksum listed in `sources.json`.
Date: 2026-12-30

This record covers only the files that the commands in `p4wn-5k.engine` use. It was made by reading them. Nothing from the download was run before this record was written.

## Files

| File | SHA-256 |
| --- | --- |
| `5k/index.html` | `f7f321b8c19a94c439314f2de368884dcaaec446715fb0e708452bf05cc295d5` |
| `5k/0.gif` | `24e480e4659fbae818853a38f8a3036f529f539024dc3e772c0b594ce02ea9db` |
| `5k/1.gif` | `2aea595dfdc8c6b3e672ff169d42cfe90749c7da4258a35638fd147a195b1d52` |
| `5k/2.gif` | `1a8815b1d152c7b3ae18dc60734ba669d2222d021424024244e7e291128aae0b` |
| `5k/3.gif` | `7258c965179d7f7981bfdaf91e95cc9f8535446765861fe087344ebd2f075ead` |
| `5k/4.gif` | `ce145a06ff2ad7c21a54abaa6e58db835aa76f2b3d5523f8c5df966459e4f954` |
| `5k/5.gif` | `aec4825665c4f4e0991f03fe2b427b5c161e483c48e0090de339511c1c23b0d4` |
| `5k/6.gif` | `152b915959f401b2d638105b0ae68654a8cbc3370c1d53c405cd705b804c0b87` |
| `5k/9.gif` | `0ebbcbe01b273551168a0c0a7fe3ce7408454432e0872b87ca045aa74c46a5f2` |
| `5k/10.gif` | `4449baa954ad7e837bfbbc7ea1145d4ebcee00a8ce34ad61aad1c7298ff69d68` |
| `5k/11.gif` | `47b2ab3eced1e848b69ddc69710b20156c7cbe8b47882d059a7232cb8636d5dc` |
| `5k/12.gif` | `25807ec6a0394e697ecc9d6a93a2f563da3ee62b11592b8a368c759eef8c335f` |
| `5k/13.gif` | `2088c89379b1804fc1ae1d066263e8129fc261e127f58179de26b49e715503a7` |
| `5k/14.gif` | `4d50cb26a8747464add5080b0486d261cf498948f20f7e6532cc0113ae1abb5a` |

## What was found

- The page was read completely. It loads only the small pictures beside it, which were not decoded.
- No network, storage or `eval`. `new Function` is used once with a fixed text, to sort moves.
- Nothing is built.

## What the sealed setup still has to prevent

- Any network use. The sandbox has no network.
- Reading or writing outside the run folder.
- Running out of memory or processor time: keep the limits on time, memory and processes.

Result: may run
