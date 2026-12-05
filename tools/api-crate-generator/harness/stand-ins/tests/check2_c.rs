//! check-2's C games against the front through the serving glue and the fake through both glues, each alone under a
//! time limit: what each reports is printed, and each must return.
#![forbid(unsafe_code)]

use std::sync::mpsc::channel;
use std::time::Duration;

use wcontainers_direct3d_11_direct_harness::front::Front;
use wcontainers_direct3d_11_direct_harness::{Check2, Entry};

fn within_time(entry: Entry, game: Check2) -> Option<(i32, String)> {
    let (sender, receiver) = channel();
    std::thread::spawn(move || drop(sender.send(entry.check2(game))));
    receiver.recv_timeout(Duration::from_secs(10)).ok()
}

fn both(game: Check2) -> [Option<(i32, String)>; 2] {
    let outcomes = [within_time(Entry::served(Front), game), within_time(Entry::pass_through(), game)];
    println!("CHECK2 {game:?}: front {:?}; pass-through {:?}", outcomes[0], outcomes[1]);
    outcomes
}

macro_rules! game {
    ($($name:ident: $game:expr;)*) => {$(
        #[test]
        fn $name() {
            let outcomes = both($game);
            assert!(outcomes.iter().all(Option::is_some), "a game hung for 10 s");
        }
    )*};
}

/// What the meddler's game reports when the glue keeps Direct3D's rules: the attachment answers S_OK and takes a
/// reference of the meddler (ID3D11DeviceChild::SetPrivateDataInterface), whose AddRef lets go of the buffer's last
/// reference (IUnknown::Release answers the new count, 0); the buffer then dies and gives back every reference it took
/// of its data, so the meddler's Release runs (and draws, the context still set) and its own reference is left; a call
/// on the dead buffer finds no object, and the glue answers it as every refused call with an out pointer: null.
const CALLBACKS: &str = "attached 0x00000000; meddler references 1, its AddRef released the buffer to 0, its Release drew yes; GetDevice on the dead buffer wrote null";

#[test]
fn callbacks() {
    let expected = Some((0, CALLBACKS.to_string()));
    assert_eq!(both(Check2::Callbacks), [expected.clone(), expected], "front, then pass-through");
}

game! {
    get_device_twice: Check2::GetDeviceTwice;
    held_texture_after_draw: Check2::HeldTextureAfterDraw;
    get_type_then_get_desc: Check2::GetTypeThenGetDesc { exact: true };
    const_initial: Check2::ConstInitial;
    fill_by_depth_pitch: Check2::FillByDepthPitch;
    huge_texture: Check2::HugeTexture;
    write_after_release: Check2::WriteAfterRelease;
    map_race: Check2::MapRace { threads: 8, iterations: 2_000 };
}
