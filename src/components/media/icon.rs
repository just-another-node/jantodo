use crate::core::settings::colours::{ColourProfile, RGB};
use dioxus::prelude::*;
use dioxus_free_icons::icons::ld_icons;

#[derive(PartialEq, Clone, Debug, Copy)]
pub enum IconType {
    Inbox,     // Reserved
    Tag,       // Reserved
    ViewAll,   // Reserved
    Settings,  // Reserved
    Light,     // Reserved
    Dark,      // Reserved
    Add,       // Reserved
    Default,   // Reserved
    StarCheck, // Reserved
    StarCross, // Reserved
    Edit,      // Reserved
    Delete,    // Reserved
    List,      // Reserved
    Menu,      // Reserved
    Back,      // Reserved
    Project,
    User,
    House,
    MapPin,
    TriangleAlert,
    Users,
    Star,
    Sparkles,
    Calendar,
    Phone,
    Heart,
    Clock,
    Globe,
    Send,
    ShoppingCart,
    Bell,
    Zap,
    CalendarDays,
    Lock,
    Bot,
    Bookmark,
    Image,
    Lightbulb,
    Brain,
    CreditCard,
    GraduationCap,
    Camera,
    Rocket,
    Landmark,
    BookOpen,
    Store,
    Package,
    Truck,
    Wrench,
    Map,
    Headset,
    Video,
    Gift,
    Palette,
    Car,
    AudioLines,
    Printer,
    Plane,
    Code,
    FlaskConical,
    Sprout,
    Utensils,
    Bug,
    Monitor,
    Server,
    Factory,
    Warehouse,
    Coffee,
    Dumbbell,
    Hammer,
    Shirt,
    Clapperboard,
    Gamepad2,
    Music,
    Presentation,
    Armchair,
    Bike,
    Headphones,
    Drama,
    PaintRoller,
}

impl IconType {
    pub fn init_vec() -> Vec<Self> {
        vec![
            IconType::Project,
            IconType::User,
            IconType::House,
            IconType::MapPin,
            IconType::TriangleAlert,
            IconType::Users,
            IconType::Star,
            IconType::Sparkles,
            IconType::Calendar,
            IconType::Phone,
            IconType::Heart,
            IconType::Clock,
            IconType::Globe,
            IconType::Send,
            IconType::ShoppingCart,
            IconType::Bell,
            IconType::Zap,
            IconType::CalendarDays,
            IconType::Lock,
            IconType::Bot,
            IconType::Bookmark,
            IconType::Image,
            IconType::Lightbulb,
            IconType::Brain,
            IconType::CreditCard,
            IconType::GraduationCap,
            IconType::Camera,
            IconType::Rocket,
            IconType::Landmark,
            IconType::BookOpen,
            IconType::Store,
            IconType::Package,
            IconType::Truck,
            IconType::Wrench,
            IconType::Map,
            IconType::Headset,
            IconType::Video,
            IconType::Gift,
            IconType::Palette,
            IconType::Car,
            IconType::AudioLines,
            IconType::Printer,
            IconType::Plane,
            IconType::Code,
            IconType::FlaskConical,
            IconType::Sprout,
            IconType::Utensils,
            IconType::Bug,
            IconType::Monitor,
            IconType::Server,
            IconType::Factory,
            IconType::Warehouse,
            IconType::Coffee,
            IconType::Dumbbell,
            IconType::Hammer,
            IconType::Shirt,
            IconType::Clapperboard,
            IconType::Gamepad2,
            IconType::Music,
            IconType::Presentation,
            IconType::Armchair,
            IconType::Bike,
            IconType::Headphones,
            IconType::Drama,
            IconType::PaintRoller,
        ]
    }

    pub fn as_str(&self) -> &'static str {
        match self {
            IconType::Inbox => "inbox",
            IconType::Project => "project",
            IconType::Tag => "tag",
            IconType::ViewAll => "view_all",
            IconType::Settings => "settings",
            IconType::Light => "light",
            IconType::Dark => "dark",
            IconType::Add => "add",
            IconType::Default => "default",
            IconType::StarCheck => "star_check",
            IconType::StarCross => "star_cross",
            IconType::Edit => "edit",
            IconType::Delete => "delete",
            IconType::List => "list",
            IconType::Menu => "menu",
            IconType::Back => "back",
            IconType::User => "user",
            IconType::House => "house",
            IconType::MapPin => "map_pin",
            IconType::TriangleAlert => "triangle_alert",
            IconType::Users => "users",
            IconType::Star => "star",
            IconType::Sparkles => "sparkles",
            IconType::Calendar => "calendar",
            IconType::Phone => "phone",
            IconType::Heart => "heart",
            IconType::Clock => "clock",
            IconType::Globe => "globe",
            IconType::Send => "send",
            IconType::ShoppingCart => "shopping_cart",
            IconType::Bell => "bell",
            IconType::Zap => "zap",
            IconType::CalendarDays => "calendar_days",
            IconType::Lock => "lock",
            IconType::Bot => "bot",
            IconType::Bookmark => "bookmark",
            IconType::Image => "image",
            IconType::Lightbulb => "lightbulb",
            IconType::Brain => "brain",
            IconType::CreditCard => "credit_card",
            IconType::GraduationCap => "graduation_cap",
            IconType::Camera => "camera",
            IconType::Rocket => "rocket",
            IconType::Landmark => "landmark",
            IconType::BookOpen => "book_open",
            IconType::Store => "store",
            IconType::Package => "package",
            IconType::Truck => "truck",
            IconType::Wrench => "wrench",
            IconType::Map => "map",
            IconType::Headset => "headset",
            IconType::Video => "video",
            IconType::Gift => "gift",
            IconType::Palette => "palette",
            IconType::Car => "car",
            IconType::AudioLines => "audio_lines",
            IconType::Printer => "printer",
            IconType::Plane => "plane",
            IconType::Code => "code",
            IconType::FlaskConical => "flask_conical",
            IconType::Sprout => "sprout",
            IconType::Utensils => "utensils",
            IconType::Bug => "bug",
            IconType::Monitor => "monitor",
            IconType::Server => "server",
            IconType::Factory => "factory",
            IconType::Warehouse => "warehouse",
            IconType::Coffee => "coffee",
            IconType::Dumbbell => "dumbbell",
            IconType::Hammer => "hammer",
            IconType::Shirt => "shirt",
            IconType::Clapperboard => "clapperboard",
            IconType::Gamepad2 => "gamepad2",
            IconType::Music => "music",
            IconType::Presentation => "presentation",
            IconType::Armchair => "armchair",
            IconType::Bike => "bike",
            IconType::Headphones => "headphones",
            IconType::Drama => "drama",
            IconType::PaintRoller => "paint_roller",
        }
    }

    pub fn from_string(value: String) -> Self {
        let value = value.as_str();
        match value {
            "inbox" => IconType::Inbox,
            "project" => IconType::Project,
            "tag" => IconType::Tag,
            "view_all" => IconType::ViewAll,
            "settings" => IconType::Settings,
            "light" => IconType::Light,
            "dark" => IconType::Dark,
            "add" => IconType::Add,
            "star_check" => IconType::StarCheck,
            "star_cross" => IconType::StarCross,
            "edit" => IconType::Edit,
            "delete" => IconType::Delete,
            "list" => IconType::List,
            "menu" => IconType::Menu,
            "back" => IconType::Back,
            "user" => IconType::User,
            "house" => IconType::House,
            "map_pin" => IconType::MapPin,
            "triangle_alert" => IconType::TriangleAlert,
            "users" => IconType::Users,
            "star" => IconType::Star,
            "sparkles" => IconType::Sparkles,
            "calendar" => IconType::Calendar,
            "phone" => IconType::Phone,
            "heart" => IconType::Heart,
            "clock" => IconType::Clock,
            "globe" => IconType::Globe,
            "send" => IconType::Send,
            "shopping_cart" => IconType::ShoppingCart,
            "bell" => IconType::Bell,
            "zap" => IconType::Zap,
            "calendar_days" => IconType::CalendarDays,
            "lock" => IconType::Lock,
            "bot" => IconType::Bot,
            "bookmark" => IconType::Bookmark,
            "image" => IconType::Image,
            "lightbulb" => IconType::Lightbulb,
            "brain" => IconType::Brain,
            "credit_card" => IconType::CreditCard,
            "graduation_cap" => IconType::GraduationCap,
            "camera" => IconType::Camera,
            "rocket" => IconType::Rocket,
            "landmark" => IconType::Landmark,
            "book_open" => IconType::BookOpen,
            "store" => IconType::Store,
            "package" => IconType::Package,
            "truck" => IconType::Truck,
            "wrench" => IconType::Wrench,
            "map" => IconType::Map,
            "headset" => IconType::Headset,
            "video" => IconType::Video,
            "gift" => IconType::Gift,
            "palette" => IconType::Palette,
            "car" => IconType::Car,
            "audio_lines" => IconType::AudioLines,
            "printer" => IconType::Printer,
            "plane" => IconType::Plane,
            "code" => IconType::Code,
            "flask_conical" => IconType::FlaskConical,
            "sprout" => IconType::Sprout,
            "utensils" => IconType::Utensils,
            "bug" => IconType::Bug,
            "monitor" => IconType::Monitor,
            "server" => IconType::Server,
            "factory" => IconType::Factory,
            "warehouse" => IconType::Warehouse,
            "coffee" => IconType::Coffee,
            "dumbbell" => IconType::Dumbbell,
            "hammer" => IconType::Hammer,
            "shirt" => IconType::Shirt,
            "clapperboard" => IconType::Clapperboard,
            "gamepad2" => IconType::Gamepad2,
            "music" => IconType::Music,
            "presentation" => IconType::Presentation,
            "armchair" => IconType::Armchair,
            "bike" => IconType::Bike,
            "headphones" => IconType::Headphones,
            "drama" => IconType::Drama,
            "paint_roller" => IconType::PaintRoller,
            _ => IconType::Default,
        }
    }
}

#[derive(PartialEq, Clone)]
pub enum IconFill {
    // Primary,
    // Secondary,
    White,
    // Light,
    Dark,
}
impl IconFill {
    pub fn resolve(self, profile: &ColourProfile) -> String {
        match self {
            // IconFill::Primary => profile.primary.base.as_css_string(),
            // IconFill::Secondary => profile.secondary.base.as_css_string(),
            IconFill::White => profile.white.as_css_string(),
            // IconFill::Light => profile.grey.solid._40.as_css_string(),
            IconFill::Dark => profile.grey.solid._80.as_css_string(),
        }
    }
}

#[derive(PartialEq, Clone, Props)]
pub struct IconProps {
    pub icon: IconType,
    #[props(default = IconFill::Dark)]
    pub fill: IconFill,
    #[props(default = None)]
    pub custom_fill: Option<RGB>,
}

#[component]
pub fn Icon(props: IconProps) -> Element {
    let profile = use_context::<Signal<ColourProfile>>();
    let fill = props.fill.resolve(&profile.read());

    match props.icon {
        IconType::Default => rsx!(
            dioxus_free_icons::Icon { icon: ld_icons::LdCircleSlash, fill }
        ),
        IconType::Inbox => rsx!(
            dioxus_free_icons::Icon { icon: ld_icons::LdInbox, fill }
        ),
        IconType::Project => rsx!(
            dioxus_free_icons::Icon { icon: ld_icons::LdFolder, fill }
        ),
        IconType::Tag => rsx!(
            dioxus_free_icons::Icon {
                icon: ld_icons::LdTag,
                fill,
                style: props
                                .custom_fill
                                .map(|rgb| format!("stroke: {}", rgb.as_css_string())),
            }
        ),
        IconType::ViewAll => rsx!(
            dioxus_free_icons::Icon { icon: ld_icons::LdFolderOpen, fill }
        ),
        IconType::Settings => rsx!(
            dioxus_free_icons::Icon { icon: ld_icons::LdSettings, fill }
        ),
        IconType::Light => rsx!(
            dioxus_free_icons::Icon { icon: ld_icons::LdSun, fill }
        ),
        IconType::Dark => rsx!(
            dioxus_free_icons::Icon { icon: ld_icons::LdMoon, fill }
        ),
        IconType::Add => rsx!(
            dioxus_free_icons::Icon { icon: ld_icons::LdPlus, fill }
        ),
        IconType::StarCheck => rsx!(
            dioxus_free_icons::Icon { icon: ld_icons::LdStar, fill }
        ),
        IconType::StarCross => rsx!(
            dioxus_free_icons::Icon { icon: ld_icons::LdStarOff, fill }
        ),
        IconType::Edit => rsx!(
            dioxus_free_icons::Icon { icon: ld_icons::LdSquarePen, fill }
        ),
        IconType::Delete => rsx!(
            dioxus_free_icons::Icon { icon: ld_icons::LdTrash, fill }
        ),
        IconType::List => rsx!(
            dioxus_free_icons::Icon { icon: ld_icons::LdList, fill }
        ),
        IconType::Menu => rsx!(
            dioxus_free_icons::Icon { icon: ld_icons::LdMenu, fill }
        ),
        IconType::Back => rsx!(
            dioxus_free_icons::Icon { icon: ld_icons::LdChevronLeft, fill }
        ),
        IconType::User => rsx!(
            dioxus_free_icons::Icon { icon: ld_icons::LdUser, fill }
        ),
        IconType::House => rsx!(
            dioxus_free_icons::Icon { icon: ld_icons::LdHome, fill }
        ),
        IconType::MapPin => rsx!(
            dioxus_free_icons::Icon { icon: ld_icons::LdMapPin, fill }
        ),
        IconType::TriangleAlert => rsx!(
            dioxus_free_icons::Icon { icon: ld_icons::LdTriangleAlert, fill }
        ),
        IconType::Users => rsx!(
            dioxus_free_icons::Icon { icon: ld_icons::LdUsers, fill }
        ),
        IconType::Star => rsx!(
            dioxus_free_icons::Icon { icon: ld_icons::LdStar, fill }
        ),
        IconType::Sparkles => rsx!(
            dioxus_free_icons::Icon { icon: ld_icons::LdSparkles, fill }
        ),
        IconType::Calendar => rsx!(
            dioxus_free_icons::Icon { icon: ld_icons::LdCalendar, fill }
        ),
        IconType::Phone => rsx!(
            dioxus_free_icons::Icon { icon: ld_icons::LdPhone, fill }
        ),
        IconType::Heart => rsx!(
            dioxus_free_icons::Icon { icon: ld_icons::LdHeart, fill }
        ),
        IconType::Clock => rsx!(
            dioxus_free_icons::Icon { icon: ld_icons::LdClock, fill }
        ),
        IconType::Globe => rsx!(
            dioxus_free_icons::Icon { icon: ld_icons::LdGlobe, fill }
        ),
        IconType::Send => rsx!(
            dioxus_free_icons::Icon { icon: ld_icons::LdSend, fill }
        ),
        IconType::ShoppingCart => rsx!(
            dioxus_free_icons::Icon { icon: ld_icons::LdShoppingCart, fill }
        ),
        IconType::Bell => rsx!(
            dioxus_free_icons::Icon { icon: ld_icons::LdBell, fill }
        ),
        IconType::Zap => rsx!(
            dioxus_free_icons::Icon { icon: ld_icons::LdZap, fill }
        ),
        IconType::CalendarDays => rsx!(
            dioxus_free_icons::Icon { icon: ld_icons::LdCalendarDays, fill }
        ),
        IconType::Lock => rsx!(
            dioxus_free_icons::Icon { icon: ld_icons::LdLock, fill }
        ),
        IconType::Bot => rsx!(
            dioxus_free_icons::Icon { icon: ld_icons::LdBot, fill }
        ),
        IconType::Bookmark => rsx!(
            dioxus_free_icons::Icon { icon: ld_icons::LdBookmark, fill }
        ),
        IconType::Image => rsx!(
            dioxus_free_icons::Icon { icon: ld_icons::LdImage, fill }
        ),
        IconType::Lightbulb => rsx!(
            dioxus_free_icons::Icon { icon: ld_icons::LdLightbulb, fill }
        ),
        IconType::Brain => rsx!(
            dioxus_free_icons::Icon { icon: ld_icons::LdBrain, fill }
        ),
        IconType::CreditCard => rsx!(
            dioxus_free_icons::Icon { icon: ld_icons::LdCreditCard, fill }
        ),
        IconType::GraduationCap => rsx!(
            dioxus_free_icons::Icon { icon: ld_icons::LdGraduationCap, fill }
        ),
        IconType::Camera => rsx!(
            dioxus_free_icons::Icon { icon: ld_icons::LdCamera, fill }
        ),
        IconType::Rocket => rsx!(
            dioxus_free_icons::Icon { icon: ld_icons::LdRocket, fill }
        ),
        IconType::Landmark => rsx!(
            dioxus_free_icons::Icon { icon: ld_icons::LdLandmark, fill }
        ),
        IconType::BookOpen => rsx!(
            dioxus_free_icons::Icon { icon: ld_icons::LdBookOpen, fill }
        ),
        IconType::Store => rsx!(
            dioxus_free_icons::Icon { icon: ld_icons::LdStore, fill }
        ),
        IconType::Package => rsx!(
            dioxus_free_icons::Icon { icon: ld_icons::LdPackage, fill }
        ),
        IconType::Truck => rsx!(
            dioxus_free_icons::Icon { icon: ld_icons::LdTruck, fill }
        ),
        IconType::Wrench => rsx!(
            dioxus_free_icons::Icon { icon: ld_icons::LdWrench, fill }
        ),
        IconType::Map => rsx!(
            dioxus_free_icons::Icon { icon: ld_icons::LdMap, fill }
        ),
        IconType::Headset => rsx!(
            dioxus_free_icons::Icon { icon: ld_icons::LdHeadset, fill }
        ),
        IconType::Video => rsx!(
            dioxus_free_icons::Icon { icon: ld_icons::LdVideo, fill }
        ),
        IconType::Gift => rsx!(
            dioxus_free_icons::Icon { icon: ld_icons::LdGift, fill }
        ),
        IconType::Palette => rsx!(
            dioxus_free_icons::Icon { icon: ld_icons::LdPalette, fill }
        ),
        IconType::Car => rsx!(
            dioxus_free_icons::Icon { icon: ld_icons::LdCar, fill }
        ),
        IconType::AudioLines => rsx!(
            dioxus_free_icons::Icon { icon: ld_icons::LdAudioLines, fill }
        ),
        IconType::Printer => rsx!(
            dioxus_free_icons::Icon { icon: ld_icons::LdPrinter, fill }
        ),
        IconType::Plane => rsx!(
            dioxus_free_icons::Icon { icon: ld_icons::LdPlane, fill }
        ),
        IconType::Code => rsx!(
            dioxus_free_icons::Icon { icon: ld_icons::LdCode, fill }
        ),
        IconType::FlaskConical => rsx!(
            dioxus_free_icons::Icon { icon: ld_icons::LdFlaskConical, fill }
        ),
        IconType::Sprout => rsx!(
            dioxus_free_icons::Icon { icon: ld_icons::LdSprout, fill }
        ),
        IconType::Utensils => rsx!(
            dioxus_free_icons::Icon { icon: ld_icons::LdUtensils, fill }
        ),
        IconType::Bug => rsx!(
            dioxus_free_icons::Icon { icon: ld_icons::LdBug, fill }
        ),
        IconType::Monitor => rsx!(
            dioxus_free_icons::Icon { icon: ld_icons::LdMonitor, fill }
        ),
        IconType::Server => rsx!(
            dioxus_free_icons::Icon { icon: ld_icons::LdServer, fill }
        ),
        IconType::Factory => rsx!(
            dioxus_free_icons::Icon { icon: ld_icons::LdFactory, fill }
        ),
        IconType::Warehouse => rsx!(
            dioxus_free_icons::Icon { icon: ld_icons::LdWarehouse, fill }
        ),
        IconType::Coffee => rsx!(
            dioxus_free_icons::Icon { icon: ld_icons::LdCoffee, fill }
        ),
        IconType::Dumbbell => rsx!(
            dioxus_free_icons::Icon { icon: ld_icons::LdDumbbell, fill }
        ),
        IconType::Hammer => rsx!(
            dioxus_free_icons::Icon { icon: ld_icons::LdHammer, fill }
        ),
        IconType::Shirt => rsx!(
            dioxus_free_icons::Icon { icon: ld_icons::LdShirt, fill }
        ),
        IconType::Clapperboard => rsx!(
            dioxus_free_icons::Icon { icon: ld_icons::LdClapperboard, fill }
        ),
        IconType::Gamepad2 => rsx!(
            dioxus_free_icons::Icon { icon: ld_icons::LdGamepad2, fill }
        ),
        IconType::Music => rsx!(
            dioxus_free_icons::Icon { icon: ld_icons::LdMusic, fill }
        ),
        IconType::Presentation => rsx!(
            dioxus_free_icons::Icon { icon: ld_icons::LdPresentation, fill }
        ),
        IconType::Armchair => rsx!(
            dioxus_free_icons::Icon { icon: ld_icons::LdArmchair, fill }
        ),
        IconType::Bike => rsx!(
            dioxus_free_icons::Icon { icon: ld_icons::LdBike, fill }
        ),
        IconType::Headphones => rsx!(
            dioxus_free_icons::Icon { icon: ld_icons::LdHeadphones, fill }
        ),
        IconType::Drama => rsx!(
            dioxus_free_icons::Icon { icon: ld_icons::LdDrama, fill }
        ),
        IconType::PaintRoller => rsx!(
            dioxus_free_icons::Icon { icon: ld_icons::LdPaintRoller, fill }
        ),
    }
}
