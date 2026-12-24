//! The icons, which are Lucide's. `sun` is the logo, and is used for nothing else.

use rune::Icon;

macro_rules! icons {
    ($($name:ident = $file:literal;)*) => {
        $(pub static $name: Icon =
            Icon::svg($file, include_str!(concat!("../../../resources/icons/", $file, ".svg")));)*
    };
}

icons! {
    AGAIN = "rotate-cw";
    CODE = "file-text";
    COLORS = "palette";
    CONTRAST = "contrast";
    DATA = "file-braces";
    FILE = "file";
    FIT = "maximize";
    FOLDER = "folder";
    FOLDER_OPEN = "folder-open";
    LOGO = "sun";
    MINUS = "minus";
    OPEN_OUTSIDE = "external-link";
    PICTURE = "image";
    PLUS = "plus";
    SEARCH = "search";
    SIDE_LEFT = "panel-left";
    SIDE_RIGHT = "panel-right";
    SOUND = "audio-lines";
    UP_DOWN = "chevrons-up-down";
}
