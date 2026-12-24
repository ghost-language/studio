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
    BACK = "rotate-ccw";
    CHECK = "check";
    CHEVRON_DOWN = "chevron-down";
    CHEVRON_LEFT = "chevron-left";
    CHEVRON_RIGHT = "chevron-right";
    CLEAR = "eraser";
    CLOSE = "x";
    CODE = "file-text";
    COLORS = "palette";
    CONTRAST = "contrast";
    COPY = "copy";
    DATA = "file-braces";
    DOWN = "arrow-down";
    ENTER = "corner-down-left";
    EYE = "eye";
    FILE = "file";
    FIT = "maximize";
    FONT = "type";
    FOLDER = "folder";
    FOLDER_OPEN = "folder-open";
    GAME = "gamepad-2";
    GENERAL = "sliders-horizontal";
    HELP = "lightbulb";
    KEYBOARD = "keyboard";
    LEFT = "arrow-left";
    LIST = "list-filter";
    LOGO = "sun";
    LOOP = "repeat";
    MINUS = "minus";
    NEW = "circle-plus";
    OPEN_OUTSIDE = "external-link";
    OUTPUT = "terminal";
    PAGE = "book-open";
    PAUSE = "pause";
    PICTURE = "image";
    PLAY = "play";
    PLAYER = "gamepad-directional";
    PLUS = "plus";
    RELOADED = "refresh-cw";
    RIGHT = "arrow-right";
    SAVE = "save";
    SEARCH = "search";
    SETTINGS = "settings";
    SIDE_BOTTOM = "panel-bottom";
    SIDE_LEFT = "panel-left";
    SIDE_RIGHT = "panel-right";
    SOUND = "audio-lines";
    SOURCE = "code";
    STOP = "square";
    UNDO = "undo-2";
    UP = "arrow-up";
    UP_DOWN = "chevrons-up-down";
}
