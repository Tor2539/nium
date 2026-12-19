use nium::{Color, El};
use nium_kit_controls::{
    ButtonVariant, ControlSize, IconButtonVariant, LinkUnderline, LinkVariant, State,
};
use nium_kit_data::DescriptionListLayout;
use nium_kit_feedback::{BadgeVariant, CalloutAppearance, CalloutVariant};

use crate::preview::EventSink;

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum Category {
    Actions,
    Forms,
    DataDisplay,
    Feedback,
    Frames,
    Navigation,
    Layout,
}

impl Category {
    pub const ALL: &'static [Self] = &[
        Self::Actions,
        Self::Forms,
        Self::DataDisplay,
        Self::Feedback,
        Self::Frames,
        Self::Navigation,
        Self::Layout,
    ];

    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Actions => "Actions",
            Self::Forms => "Forms",
            Self::DataDisplay => "Data display",
            Self::Feedback => "Feedback",
            Self::Frames => "Frames",
            Self::Navigation => "Navigation",
            Self::Layout => "Layout",
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum Family {
    Button,
    IconButton,
    Link,
    Slider,
    ListRow,
    Badge,
    Callout,
    DescriptionList,
    Panel,
    MetricCard,
    EmptyState,
    PageHeader,
    FormGrid,
    Toolbar,
    DesktopShell,
}

impl Family {
    pub const ALL: &'static [Self] = &[
        Self::Button,
        Self::IconButton,
        Self::Link,
        Self::Slider,
        Self::ListRow,
        Self::Badge,
        Self::Callout,
        Self::DescriptionList,
        Self::Panel,
        Self::MetricCard,
        Self::EmptyState,
        Self::PageHeader,
        Self::FormGrid,
        Self::Toolbar,
        Self::DesktopShell,
    ];

    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Button => "Button",
            Self::IconButton => "IconButton",
            Self::Link => "Link",
            Self::Slider => "Slider",
            Self::ListRow => "ListRow",
            Self::Badge => "Badge",
            Self::Callout => "Callout",
            Self::DescriptionList => "DescriptionList",
            Self::Panel => "Panel",
            Self::MetricCard => "MetricCard",
            Self::EmptyState => "EmptyState",
            Self::PageHeader => "PageHeader",
            Self::FormGrid => "FormGrid",
            Self::Toolbar => "Toolbar",
            Self::DesktopShell => "DesktopShell",
        }
    }

    pub const fn slug(self) -> &'static str {
        match self {
            Self::Button => "button",
            Self::IconButton => "icon-button",
            Self::Link => "link",
            Self::Slider => "slider",
            Self::ListRow => "list-row",
            Self::Badge => "badge",
            Self::Callout => "callout",
            Self::DescriptionList => "description-list",
            Self::Panel => "panel",
            Self::MetricCard => "metric-card",
            Self::EmptyState => "empty-state",
            Self::PageHeader => "page-header",
            Self::FormGrid => "form-grid",
            Self::Toolbar => "toolbar",
            Self::DesktopShell => "desktop-shell",
        }
    }

    pub const fn category(self) -> Category {
        match self {
            Self::Button | Self::IconButton => Category::Actions,
            Self::Slider | Self::FormGrid => Category::Forms,
            Self::ListRow | Self::DescriptionList | Self::MetricCard => Category::DataDisplay,
            Self::Badge | Self::Callout | Self::EmptyState => Category::Feedback,
            Self::Panel => Category::Frames,
            Self::Link | Self::PageHeader | Self::Toolbar => Category::Navigation,
            Self::DesktopShell => Category::Layout,
        }
    }

    pub const fn tags(self) -> &'static [&'static str] {
        match self {
            Self::Button | Self::IconButton | Self::Link => &["action", "control", "keyboard"],
            Self::Slider | Self::FormGrid => &["form", "input", "control"],
            Self::ListRow | Self::DescriptionList | Self::MetricCard => {
                &["data", "content", "desktop"]
            }
            Self::Badge | Self::Callout | Self::EmptyState => &["status", "feedback", "state"],
            Self::Panel => &["frame", "surface", "container"],
            Self::PageHeader | Self::Toolbar => &["navigation", "actions", "composition"],
            Self::DesktopShell => &["desktop", "layout", "shell", "composition"],
        }
    }
}

macro_rules! labelled_enum {
    ($name:ident { $($variant:ident => $label:literal),+ $(,)? }) => {
        #[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
        pub enum $name { $($variant),+ }
        impl $name {
            pub const ALL: &'static [Self] = &[$(Self::$variant),+];
            pub const fn as_str(self) -> &'static str {
                match self { $(Self::$variant => $label),+ }
            }
        }
    };
}

labelled_enum!(Density {
    Mini => "mini",
    Compact => "compact",
    Regular => "regular",
    Comfortable => "comfortable",
    Spacious => "spacious"
});

impl Density {
    pub(crate) const fn padding(self) -> f32 {
        match self {
            Self::Mini => 6.0,
            Self::Compact => 10.0,
            Self::Regular => 14.0,
            Self::Comfortable => 20.0,
            Self::Spacious => 28.0,
        }
    }

    pub(crate) const fn gap(self) -> f32 {
        match self {
            Self::Mini => 4.0,
            Self::Compact => 6.0,
            Self::Regular => 10.0,
            Self::Comfortable => 14.0,
            Self::Spacious => 20.0,
        }
    }
}

labelled_enum!(Corner { Small => "small", Medium => "medium", Large => "large" });
labelled_enum!(PanelSurface {
    Base => "base",
    Raised => "raised",
    Recessed => "recessed",
    Accent => "accent"
});
labelled_enum!(Tone { Neutral => "neutral", Accent => "accent", Success => "success", Danger => "danger" });
labelled_enum!(Trend { Up => "up", Flat => "flat", Down => "down" });
labelled_enum!(MetricLayout {
    Stacked => "stacked",
    Inline => "inline",
    WithGauge => "with-gauge",
    WithStatus => "with-status"
});
labelled_enum!(EmptyLayout { Centered => "centered", Leading => "leading", Compact => "compact" });
labelled_enum!(HeaderLeading { None => "plain", Icon => "icon", Breadcrumb => "breadcrumb", BackButton => "back-button" });
labelled_enum!(FormColumns { One => "one-column", Two => "two-columns", Three => "three-columns", Four => "four-columns" });

impl FormColumns {
    pub const fn count(self) -> usize {
        match self {
            Self::One => 1,
            Self::Two => 2,
            Self::Three => 3,
            Self::Four => 4,
        }
    }
}

labelled_enum!(ToolbarLayout {
    Leading => "leading",
    Centered => "centered",
    Split => "split",
    End => "end",
    Wrapped => "wrapped"
});
labelled_enum!(ShellNavigation {
    Rail => "rail",
    CompactSidebar => "compact-sidebar",
    WideSidebar => "wide-sidebar",
    TopTabs => "top-tabs",
    None => "no-navigation"
});
labelled_enum!(ShellContent { Single => "single", Split => "split", Cards => "cards" });
labelled_enum!(ShellDensity { Compact => "compact", Comfortable => "comfortable" });
labelled_enum!(SliderMode { Knob => "knob", Knobless => "knobless" });

#[derive(Clone, Debug, PartialEq)]
pub enum RecipeSpec {
    Button {
        variant: ButtonVariant,
        size: ControlSize,
        state: State,
    },
    IconButton {
        variant: IconButtonVariant,
        size: ControlSize,
        state: State,
    },
    Link {
        variant: LinkVariant,
        underline: LinkUnderline,
        size: ControlSize,
        state: State,
    },
    Slider {
        size: ControlSize,
        state: State,
        mode: SliderMode,
    },
    ListRow {
        size: ControlSize,
        state: State,
        selected: bool,
    },
    Badge {
        variant: BadgeVariant,
        standard: bool,
        high_contrast: bool,
        icon: bool,
    },
    Callout {
        variant: CalloutVariant,
        appearance: CalloutAppearance,
        action: bool,
    },
    DescriptionList {
        size: ControlSize,
        layout: DescriptionListLayout,
        dividers: bool,
    },
    Panel {
        surface: PanelSurface,
        density: Density,
        corner: Corner,
    },
    MetricCard {
        tone: Tone,
        trend: Trend,
        layout: MetricLayout,
    },
    EmptyState {
        tone: Tone,
        layout: EmptyLayout,
        action: bool,
    },
    PageHeader {
        density: Density,
        leading: HeaderLeading,
        action: bool,
    },
    FormGrid {
        density: Density,
        columns: FormColumns,
        inline_labels: bool,
    },
    Toolbar {
        density: Density,
        layout: ToolbarLayout,
    },
    DesktopShell {
        navigation: ShellNavigation,
        content: ShellContent,
        density: ShellDensity,
    },
}

impl RecipeSpec {
    pub const fn family(&self) -> Family {
        match self {
            Self::Button { .. } => Family::Button,
            Self::IconButton { .. } => Family::IconButton,
            Self::Link { .. } => Family::Link,
            Self::Slider { .. } => Family::Slider,
            Self::ListRow { .. } => Family::ListRow,
            Self::Badge { .. } => Family::Badge,
            Self::Callout { .. } => Family::Callout,
            Self::DescriptionList { .. } => Family::DescriptionList,
            Self::Panel { .. } => Family::Panel,
            Self::MetricCard { .. } => Family::MetricCard,
            Self::EmptyState { .. } => Family::EmptyState,
            Self::PageHeader { .. } => Family::PageHeader,
            Self::FormGrid { .. } => Family::FormGrid,
            Self::Toolbar { .. } => Family::Toolbar,
            Self::DesktopShell { .. } => Family::DesktopShell,
        }
    }
}

#[derive(Clone, Debug)]
pub struct Recipe {
    pub(crate) number: usize,
    pub(crate) id: String,
    pub(crate) name: String,
    pub(crate) summary: String,
    pub(crate) search_text: String,
    pub(crate) spec: RecipeSpec,
}

impl Recipe {
    pub fn number(&self) -> usize {
        self.number
    }
    pub fn id(&self) -> &str {
        &self.id
    }
    pub fn name(&self) -> &str {
        &self.name
    }
    pub fn summary(&self) -> &str {
        &self.summary
    }
    pub fn family(&self) -> Family {
        self.spec.family()
    }
    pub fn category(&self) -> Category {
        self.family().category()
    }
    pub fn tags(&self) -> &'static [&'static str] {
        self.family().tags()
    }
    pub fn spec(&self) -> &RecipeSpec {
        &self.spec
    }

    pub fn preview<S: 'static>(
        &self,
        kit: &nium_kit_core::NiumKit,
        on_event: impl Fn(&mut S, RecipeEvent) + 'static,
    ) -> El {
        self.preview_with_values(kit, &PreviewValues::default(), on_event)
    }

    /// Build a preview whose primary slider is controlled by caller-owned state.
    pub fn preview_with_value<S: 'static>(
        &self,
        kit: &nium_kit_core::NiumKit,
        value: f32,
        on_event: impl Fn(&mut S, RecipeEvent) + 'static,
    ) -> El {
        let values = PreviewValues {
            primary: value,
            ..PreviewValues::default()
        };
        self.preview_with_values(kit, &values, on_event)
    }

    /// Build all controls from caller-owned values, including independently indexed form fields.
    pub fn preview_with_values<S: 'static>(
        &self,
        kit: &nium_kit_core::NiumKit,
        values: &PreviewValues,
        on_event: impl Fn(&mut S, RecipeEvent) + 'static,
    ) -> El {
        crate::preview::build(self, kit, values, EventSink::new(self.id.clone(), on_event))
    }
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct PreviewValues {
    pub primary: f32,
    pub fields: [f32; 8],
}

impl Default for PreviewValues {
    fn default() -> Self {
        Self {
            primary: 0.64,
            fields: [0.20, 0.28, 0.36, 0.44, 0.52, 0.60, 0.68, 0.76],
        }
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct RecipeEvent {
    pub recipe_id: String,
    pub action: EventAction,
}

#[derive(Clone, Debug, PartialEq)]
pub enum EventAction {
    Press,
    Changed(f32),
    FieldChanged { index: usize, value: f32 },
    Navigate(String),
    Dismiss,
}

pub(crate) const CONTROL_SIZES: &[ControlSize] = &[
    ControlSize::Mini,
    ControlSize::Small,
    ControlSize::Regular,
    ControlSize::Large,
    ControlSize::ExtraLarge,
];
pub(crate) const STATES: &[State] = &[
    State::Rest,
    State::Hover,
    State::Pressed,
    State::Focus,
    State::Disabled,
];
pub(crate) const BUTTON_VARIANTS: &[ButtonVariant] = &[
    ButtonVariant::Neutral,
    ButtonVariant::Danger,
    ButtonVariant::Warning,
    ButtonVariant::Outline,
    ButtonVariant::Contrast,
    ButtonVariant::Submit,
    ButtonVariant::Ghost,
    ButtonVariant::GhostMuted,
    ButtonVariant::GhostFaint,
    ButtonVariant::Loading,
];
pub(crate) const ICON_BUTTON_VARIANTS: &[IconButtonVariant] = &[
    IconButtonVariant::Neutral,
    IconButtonVariant::Danger,
    IconButtonVariant::GhostDanger,
    IconButtonVariant::Outline,
    IconButtonVariant::Contrast,
    IconButtonVariant::Submit,
    IconButtonVariant::Ghost,
];
pub(crate) const LINK_VARIANTS: &[LinkVariant] = &[
    LinkVariant::Accent,
    LinkVariant::Neutral,
    LinkVariant::Muted,
    LinkVariant::Danger,
];
pub(crate) const LINK_UNDERLINES: &[LinkUnderline] = &[
    LinkUnderline::Hover,
    LinkUnderline::Always,
    LinkUnderline::None,
];
pub(crate) const BADGE_VARIANTS: &[BadgeVariant] = &[
    BadgeVariant::Neutral,
    BadgeVariant::Accent,
    BadgeVariant::Subtle,
    BadgeVariant::Warning,
    BadgeVariant::Danger,
    BadgeVariant::Success,
];
pub(crate) const CALLOUT_VARIANTS: &[CalloutVariant] = &[
    CalloutVariant::Info,
    CalloutVariant::Warning,
    CalloutVariant::Danger,
    CalloutVariant::Success,
    CalloutVariant::Neutral,
];
pub(crate) const CALLOUT_APPEARANCES: &[CalloutAppearance] =
    &[CalloutAppearance::Card, CalloutAppearance::Banner];
pub(crate) const DESCRIPTION_LAYOUTS: &[DescriptionListLayout] = &[
    DescriptionListLayout::Horizontal,
    DescriptionListLayout::Stacked,
];

pub(crate) fn tone_color(kit: &nium_kit_core::NiumKit, tone: Tone) -> Color {
    match tone {
        Tone::Neutral => kit.c.text_muted,
        Tone::Accent => kit.c.text_accent,
        Tone::Success => kit.c.success.icon,
        Tone::Danger => kit.c.danger.icon,
    }
}
