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
    CHEVRON_DOWN = "chevron-down";
    CHEVRON_RIGHT = "chevron-right";
    CODE = "file-text";
    COLORS = "palette";
    CONTRAST = "contrast";
    DATA = "file-braces";
    EYE = "eye";
    FILE = "file";
    FIT = "maximize";
    FOLDER = "folder";
    FOLDER_OPEN = "folder-open";
    LIST = "list-filter";
    LOGO = "sun";
    MINUS = "minus";
    OPEN_OUTSIDE = "external-link";
    PAGE = "book-open";
    PICTURE = "image";
    PLUS = "plus";
    SEARCH = "search";
    SIDE_LEFT = "panel-left";
    SIDE_RIGHT = "panel-right";
    SOURCE = "code";
    SOUND = "audio-lines";
    UP_DOWN = "chevrons-up-down";
}
