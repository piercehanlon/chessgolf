//! Each start of an engine has its own copy of the run folder, and only that
//! copy is removed.

mod common;

use std::os::unix::fs::symlink;
use std::path::{Path, PathBuf};

use common::{scratch, Marker};

/// Says what it finds, writes a file, then answers as its first argument says.
const ENGINE: &str = r#"
while read -r line; do
  case $line in
    uci) echo "found: $(ls -A | tr '\n' ' ')"; cat data 2>/dev/null; echo left > left
         echo changed > data; mkdir -p shut; chmod 0 shut
         ln -s "$OUTSIDE" out 2>/dev/null; echo uciok ;;
    isready) echo readyok ;;
    go*) if [ "$HOW" = fault ]; then exit 3; fi; echo "bestmove e2e4" ;;
  esac
done
"#;

struct Folders {
    run: PathBuf,
    temporary: PathBuf,
    outside: PathBuf,
}

fn folders(name: &str) -> Folders {
    let root = scratch(&format!("copy-{name}"));
    let found = Folders {
        run: root.join("run"),
        temporary: root.join("tmp"),
        outside: root.join("outside"),
    };
    for folder in [&found.run, &found.temporary, &found.outside] {
        std::fs::create_dir_all(folder).unwrap();
    }
    std::fs::write(found.run.join("engine.sh"), ENGINE).unwrap();
    std::fs::write(found.run.join("data"), "original\n").unwrap();
    std::fs::write(found.outside.join("kept"), "kept").unwrap();
    // A folder of the same kind that this driver did not make.
    let other = found.temporary.join("chessgolf-run-1-0");
    std::fs::create_dir(&other).unwrap();
    std::fs::write(other.join("kept"), "kept").unwrap();
    found
}

/// Every name in a folder, with what each file holds.
fn contents(folder: &Path) -> Vec<(String, Vec<u8>)> {
    let mut found: Vec<_> = std::fs::read_dir(folder)
        .unwrap()
        .map(|entry| {
            let entry = entry.unwrap();
            let data = std::fs::read(entry.path()).unwrap_or_default();
            (entry.file_name().to_string_lossy().into_owned(), data)
        })
        .collect();
    found.sort();
    found
}

fn copies(folders: &Folders) -> Vec<String> {
    let names = contents(&folders.temporary).into_iter().map(|c| c.0);
    names.filter(|n| n != "chessgolf-run-1-0").collect()
}

fn start(folders: &Folders, how: &str, extra: &[&str]) -> Marker {
    let engine = "format = 1\nname = fake\nconnection = uci\nrun = sh engine.sh\n";
    let mut options = vec![
        "--setenv".to_string(),
        format!("HOW={how}"),
        "--setenv".to_string(),
        format!("OUTSIDE={}", folders.outside.display()),
    ];
    options.extend(extra.iter().map(|e| e.to_string()));
    let options: Vec<&str> = options.iter().map(String::as_str).collect();
    let mut marker = Marker::start_in(Some(&folders.temporary), engine, &folders.run, &options);
    marker.send("uci");
    marker
}

/// The engine found the folder as it was built.
fn fresh(marker: &mut Marker) {
    let found = marker.expect("info string raw found:");
    assert_eq!(found.trim(), "info string raw found: data engine.sh");
    marker.expect("info string raw original");
    marker.expect("info string raw uciok");
}

/// Nothing of the driver's is left, and nothing else was touched.
fn untouched(folders: &Folders, before: &[(String, Vec<u8>)]) {
    assert_eq!(copies(folders), Vec::<String>::new());
    assert_eq!(contents(&folders.run), before);
    assert_eq!(
        contents(&folders.outside),
        [("kept".into(), b"kept".to_vec())]
    );
    let other = folders.temporary.join("chessgolf-run-1-0/kept");
    assert_eq!(std::fs::read(other).unwrap(), b"kept");
}

#[test]
fn every_start_is_fresh_and_the_copy_is_removed() {
    for (name, extra) in [("isolated", &[][..]), ("open", &["--no-isolate"][..])] {
        let folders = folders(name);
        let before = contents(&folders.run);
        let mut marker = start(&folders, "fault", extra);
        fresh(&mut marker);
        assert_eq!(copies(&folders).len(), 1, "{name}");
        // A fault, then a new game, which starts the engine again.
        marker.send("position startpos");
        marker.send("go movetime 100");
        assert!(marker.turn().starts_with("info string fault"), "{name}");
        marker.send("ucinewgame");
        fresh(&mut marker);
        assert_eq!(copies(&folders).len(), 1, "{name}");
        marker.quit();
        untouched(&folders, &before);
    }
}

#[test]
fn the_copy_is_removed_however_the_driver_ends() {
    for how in ["quit", "closed-input", "fault"] {
        let folders = folders(how);
        let before = contents(&folders.run);
        let mut marker = start(&folders, how, &[]);
        fresh(&mut marker);
        if how == "fault" {
            marker.send("position startpos");
            marker.send("go movetime 100");
            assert!(marker.turn().starts_with("info string fault"));
        }
        if how == "closed-input" {
            marker.close_input();
        } else {
            marker.quit();
        }
        untouched(&folders, &before);
    }
}

#[test]
fn a_link_that_leaves_the_run_folder_is_refused() {
    for (name, target) in [
        ("absolute", "outside"),
        ("relative", "../outside"),
        ("broken", "no"),
    ] {
        let folders = folders(&format!("link-{name}"));
        let target = match name {
            "absolute" => folders.outside.join("kept"),
            _ => PathBuf::from(target),
        };
        symlink(target, folders.run.join("z")).unwrap();
        let mut marker = start(&folders, "ok", &[]);
        let fault = marker.expect("info string limit");
        assert!(fault.contains("link that leaves it: z"), "{name}: {fault}");
        marker.quit();
        assert_eq!(copies(&folders), Vec::<String>::new(), "{name}");
        assert_eq!(
            std::fs::read(folders.outside.join("kept")).unwrap(),
            b"kept"
        );
    }
}

#[test]
fn a_link_inside_the_run_folder_stays_inside_the_copy() {
    let folders = folders("link-inside");
    std::fs::create_dir(folders.run.join("sub")).unwrap();
    // An absolute link to the original must not let the engine write there.
    symlink(folders.run.join("data"), folders.run.join("sub/same")).unwrap();
    std::fs::write(
        folders.run.join("engine.sh"),
        "read -r line; echo changed > sub/same; cat data; echo uciok; read -r line\n",
    )
    .unwrap();
    let mut marker = start(&folders, "ok", &["--no-isolate"]);
    marker.expect("info string raw changed");
    marker.quit();
    assert_eq!(
        std::fs::read(folders.run.join("data")).unwrap(),
        b"original\n"
    );
}

#[test]
fn a_start_that_is_given_up_says_why() {
    let folders = folders("not-started");
    std::fs::write(folders.run.join("engine.sh"), "sleep 30\n").unwrap();
    let mut marker = start(&folders, "ok", &[]);
    marker.send("quit");
    marker.expect("info string fault told to stop before the engine had started");
    marker.close_input();
    assert_eq!(copies(&folders), Vec::<String>::new());
}
