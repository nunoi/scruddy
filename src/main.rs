// use std::collections::{BTreeSet, HashMap};
use std::env;

pub mod conf;
pub mod filedata;

// fn main() -> io::Result<()> {
fn main() {
    let path = env::current_dir().unwrap();
    println!("The current directory is {}", path.display());
    // Ok(());

    let conf = conf::get_conf(None);
    println!("{:?}", conf);

    let fdata = filedata::get_file_data(conf);

    println!("{:?}", fdata);

    filedata::pretty_print(fdata);
}

/*

"/home/nuno/src/bash-scripts/src/legacy"
"/home/nuno/src/bash-scripts/src/legacy/weather.sh"
"/home/nuno/src/bash-scripts/src/legacy/kwallet"
"/home/nuno/src/bash-scripts/src/legacy/kwallet/ssh-agent-shutdown.sh"
"/home/nuno/src/bash-scripts/src/legacy/kwallet/xprofile"
"/home/nuno/src/bash-scripts/src/legacy/kwallet/ssh-agent-startup.sh"
"/home/nuno/src/bash-scripts/src/legacy/kwallet/kwallet.sh"
"/home/nuno/src/bash-scripts/src/legacy/kwallet/README.md"
"/home/nuno/src/bash-scripts/src/legacy/tvtime.sh"
"/home/nuno/src/bash-scripts/src/legacy/irexec.sh"
"/home/nuno/src/bash-scripts/src/legacy/vimrc_old"
"/home/nuno/src/bash-scripts/src/legacy/smart_hdd_temp.sh"
"/home/nuno/src/bash-scripts/src/legacy/et-sound.sh"
"/home/nuno/src/bash-scripts/src/legacy/vimrc_python"
"/home/nuno/src/bash-scripts/src/legacy/mplayer-tv.sh"
"/home/nuno/src/bash-scripts/src/legacy/README.md"
"/home/nuno/src/bash-scripts/src/legacy/wget_kdialog.sh"
"/home/nuno/src/bash-scripts/src/legacy/mybooklive_confs"
"/home/nuno/src/bash-scripts/src/legacy/mybooklive_confs/check-load-cycle.txt"
"/home/nuno/src/bash-scripts/src/legacy/mybooklive_confs/versions.txt"
"/home/nuno/src/bash-scripts/src/legacy/mybooklive_confs/root.config.transmission-daemon.settings.json.txt"
"/home/nuno/src/bash-scripts/src/legacy/mybooklive_confs/etc.default.transmission-daemon.txt"
"/home/nuno/src/bash-scripts/src/legacy/code-update.py"
"/home/nuno/src/bash-scripts/src/legacy/rfcomm.sh"
"/home/nuno/src/bash-scripts/src/legacy/tv-reset.sh"
"/home/nuno/src/bash-scripts/src/legacy/fusesmb.sh"
"/home/nuno/src/bash-scripts/src/legacy/noexec_fatfiles.sh"
"/home/nuno/src/bash-scripts/src/legacy/code-update.sh"
"/home/nuno/src/bash-scripts/src/legacy/starcraft.sh"
"/home/nuno/src/bash-scripts/src/legacy/noblank.sh"
"/home/nuno/src/bash-scripts/src/legacy/xbmc.sh"
"/home/nuno/src/bash-scripts/src/alacritty.sh"
"/home/nuno/src/bash-scripts/src/razerd.sh"
"/home/nuno/src/bash-scripts/src/git-check.sh"
"/home/nuno/src/bash-scripts/src/bashrc.sh"
"/home/nuno/src/bash-scripts/src/dotstow.sh"
"/home/nuno/src/bash-scripts/src/polychromatic"
"/home/nuno/src/bash-scripts/src/polychromatic/README.md"
"/home/nuno/src/bash-scripts/src/polychromatic/polychromatic-controller.sh"
"/home/nuno/src/bash-scripts/src/polychromatic/polychromatic-tray-applet.sh"
"/home/nuno/src/bash-scripts/src/code.sh"
"/home/nuno/src/bash-scripts/src/samba"
"/home/nuno/src/bash-scripts/src/samba/README.md"
"/home/nuno/src/bash-scripts/src/samba/old"
"/home/nuno/src/bash-scripts/src/samba/old/mount_nuno.sh"
"/home/nuno/src/bash-scripts/src/samba/old/umount_nuno.sh"
"/home/nuno/src/bash-scripts/src/samba/old/umount_public.sh"
"/home/nuno/src/bash-scripts/src/samba/old/mount_public.sh"
"/home/nuno/src/bash-scripts/src/samba/fstab.txt"
"/home/nuno/src/bash-scripts/src/classdojo"
"/home/nuno/src/bash-scripts/src/classdojo/rename.py"
"/home/nuno/src/bash-scripts/src/konsole"
"/home/nuno/src/bash-scripts/src/konsole/konsole-base-2x2.sh"
"/home/nuno/src/bash-scripts/src/konsole/konsole-base-1x2.sh"
"/home/nuno/src/bash-scripts/src/konsole/layouts"
"/home/nuno/src/bash-scripts/src/konsole/layouts/base-2x2-4k.json"
"/home/nuno/src/bash-scripts/src/konsole/layouts/base-1x1-4k.json"
"/home/nuno/src/bash-scripts/src/konsole/layouts/base-1x1.json"
"/home/nuno/src/bash-scripts/src/konsole/layouts/base-2x2.json"
"/home/nuno/src/bash-scripts/src/konsole/layouts/base-1x2-4k.json"
"/home/nuno/src/bash-scripts/src/konsole/layouts/base-1x2.json"
"/home/nuno/src/bash-scripts/src/konsole/konsole-base-1x1.sh"
"/home/nuno/src/bash-scripts/src/update-code.sh"
"/home/nuno/src/bash-scripts/src/install-scripts.sh"
"/home/nuno/src/bash-scripts/src/keychain.sh"
"/home/nuno/bin"
"/home/nuno/bin/konsole-base-2x2.sh"
"/home/nuno/bin/alacritty.sh"
"/home/nuno/bin/exercism"
"/home/nuno/bin/konsole-base-1x2.sh"
"/home/nuno/bin/git-check.sh"
"/home/nuno/bin/bashrc.sh"
"/home/nuno/bin/code.sh"
"/home/nuno/bin/batman"
"/home/nuno/bin/polychromatic-controller.sh"
"/home/nuno/bin/polychromatic-tray-applet.sh"
"/home/nuno/bin/konsole-base-1x1.sh"


*/
