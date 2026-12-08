use dioxus::prelude::*;

#[component]
pub fn Fonts() -> Element {
    let FONT_REGULAR = asset!("/assets/fonts/Roboto-Regular.ttf");
    let FONT_ITALIC = asset!("/assets/fonts/Roboto-Italic.ttf");
    let FONT_LIGHT = asset!("/assets/fonts/Roboto-Light.ttf");
    let FONT_LIGHT_ITALIC = asset!("/assets/fonts/Roboto-LightItalic.ttf");
    let FONT_MEDIUM = asset!("/assets/fonts/Roboto-Medium.ttf");
    let FONT_MEDIUM_ITALIC = asset!("/assets/fonts/Roboto-MediumItalic.ttf");
    let FONT_SEMI_BOLD = asset!("/assets/fonts/Roboto-SemiBold.ttf");
    let FONT_SEMI_BOLD_ITALIC = asset!("/assets/fonts/Roboto-SemiBoldItalic.ttf");
    let FONT_BOLD = asset!("/assets/fonts/Roboto-Bold.ttf");
    let FONT_BOLD_ITALIC = asset!("/assets/fonts/Roboto-BoldItalic.ttf");

    let fonts = format!(
        r#"
    @font-face {{
        font-family: "Roboto";
        src: url("{}") format("truetype");
        font-weight: 400;
        font-style: normal;
        font-display: swap;
    }}
    @font-face {{
        font-family: "Roboto";
        src: url("{}") format("truetype");
        font-weight: 400;
        font-style: italic;
        font-display: swap;
    }}
    @font-face {{
        font-family: "Roboto";
        src: url("{}") format("truetype");
        font-weight: 300;
        font-style: normal;
        font-display: swap;
    }}
    @font-face {{
        font-family: "Roboto";
        src: url("{}") format("truetype");
        font-weight: 300;
        font-style: italic;
        font-display: swap;
    }}
    @font-face {{
        font-family: "Roboto";
        src: url("{}") format("truetype");
        font-weight: 500;
        font-style: normal;
        font-display: swap;
    }}
    @font-face {{
        font-family: "Roboto";
        src: url("{}") format("truetype");
        font-weight: 500;
        font-style: italic;
        font-display: swap;
    }}
    @font-face {{
        font-family: "Roboto";
        src: url("{}") format("truetype");
        font-weight: 600;
        font-style: normal;
        font-display: swap;
    }}
    @font-face {{
        font-family: "Roboto";
        src: url("{}") format("truetype");
        font-weight: 600;
        font-style: italic;
        font-display: swap;
    }}
    @font-face {{
        font-family: "Roboto";
        src: url("{}") format("truetype");
        font-weight: 700;
        font-style: normal;
        font-display: swap;
    }}
    @font-face {{
        font-family: "Roboto";
        src: url("{}") format("truetype");
        font-weight: 700;
        font-style: italic;
        font-display: swap;
    }}
    "#,
        FONT_REGULAR,
        FONT_ITALIC,
        FONT_LIGHT,
        FONT_LIGHT_ITALIC,
        FONT_MEDIUM,
        FONT_MEDIUM_ITALIC,
        FONT_SEMI_BOLD,
        FONT_SEMI_BOLD_ITALIC,
        FONT_BOLD,
        FONT_BOLD_ITALIC
    );
    rsx!(
        document::Style { {fonts} }
    )
}
