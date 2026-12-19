use std::sync::OnceLock;

use nium_kit_controls::State;

use crate::model::{
    BADGE_VARIANTS, BUTTON_VARIANTS, CALLOUT_APPEARANCES, CALLOUT_VARIANTS, CONTROL_SIZES,
    DESCRIPTION_LAYOUTS, ICON_BUTTON_VARIANTS, LINK_UNDERLINES, LINK_VARIANTS, STATES,
};
use crate::model::{
    Corner, Density, EmptyLayout, FormColumns, HeaderLeading, MetricLayout, PanelSurface, Recipe,
    RecipeSpec, ShellContent, ShellDensity, ShellNavigation, SliderMode, Tone, ToolbarLayout,
    Trend,
};

static CATALOG: OnceLock<Vec<Recipe>> = OnceLock::new();

/// Every supported native recipe, generated deterministically from the public component matrix.
pub fn catalog() -> &'static [Recipe] {
    CATALOG.get_or_init(build_catalog).as_slice()
}

/// Find one stable catalog ID without exposing the generated storage.
pub fn find(id: &str) -> Option<&'static Recipe> {
    catalog().iter().find(|recipe| recipe.id == id)
}

/// Case-insensitive search; every whitespace-separated word must match the same recipe.
pub fn search(query: &str) -> Vec<&'static Recipe> {
    let words = query
        .split_whitespace()
        .map(str::to_lowercase)
        .collect::<Vec<_>>();
    if words.is_empty() {
        return catalog().iter().collect();
    }
    catalog()
        .iter()
        .filter(|recipe| words.iter().all(|word| recipe.search_text.contains(word)))
        .collect()
}

fn slug(value: &str) -> String {
    let mut output = String::with_capacity(value.len());
    let mut separator = false;
    for character in value.chars() {
        if character.is_ascii_alphanumeric() {
            output.push(character.to_ascii_lowercase());
            separator = false;
        } else if !output.is_empty() && !separator {
            output.push('-');
            separator = true;
        }
    }
    output.trim_end_matches('-').to_owned()
}

fn details(spec: &RecipeSpec) -> String {
    match spec {
        RecipeSpec::Button {
            variant,
            size,
            state,
        } => format!("{variant:?} · {size:?} · {state:?}"),
        RecipeSpec::IconButton {
            variant,
            size,
            state,
        } => format!("{variant:?} · {size:?} · {state:?}"),
        RecipeSpec::Link {
            variant,
            underline,
            size,
            state,
        } => {
            format!("{variant:?} · {underline:?} underline · {size:?} · {state:?}")
        }
        RecipeSpec::Slider { size, state, mode } => {
            format!("{size:?} · {state:?} · {}", mode.as_str())
        }
        RecipeSpec::ListRow {
            size,
            state,
            selected,
        } => {
            format!(
                "{size:?} · {state:?} · {}",
                if *selected { "selected" } else { "unselected" }
            )
        }
        RecipeSpec::Badge {
            variant,
            standard,
            high_contrast,
            icon,
        } => format!(
            "{variant:?} · {} · {} · {}",
            if *standard { "standard" } else { "compact" },
            if *high_contrast {
                "high contrast"
            } else {
                "normal contrast"
            },
            if *icon { "icon" } else { "plain" },
        ),
        RecipeSpec::Callout {
            variant,
            appearance,
            action,
        } => format!(
            "{variant:?} · {appearance:?} · {}",
            if *action { "with action" } else { "read only" },
        ),
        RecipeSpec::DescriptionList {
            size,
            layout,
            dividers,
        } => format!(
            "{size:?} · {layout:?} · {}",
            if *dividers { "dividers" } else { "plain" },
        ),
        RecipeSpec::Panel {
            surface,
            density,
            corner,
        } => {
            format!(
                "{} · {} · {} corners",
                surface.as_str(),
                density.as_str(),
                corner.as_str()
            )
        }
        RecipeSpec::MetricCard {
            tone,
            trend,
            layout,
        } => {
            format!(
                "{} · trend {} · {}",
                tone.as_str(),
                trend.as_str(),
                layout.as_str()
            )
        }
        RecipeSpec::EmptyState {
            tone,
            layout,
            action,
        } => format!(
            "{} · {} · {}",
            tone.as_str(),
            layout.as_str(),
            if *action { "with action" } else { "read only" },
        ),
        RecipeSpec::PageHeader {
            density,
            leading,
            action,
        } => format!(
            "{} · {} · {}",
            density.as_str(),
            leading.as_str(),
            if *action { "with action" } else { "read only" },
        ),
        RecipeSpec::FormGrid {
            density,
            columns,
            inline_labels,
        } => format!(
            "{} · {} · {} labels",
            density.as_str(),
            columns.as_str(),
            if *inline_labels { "inline" } else { "stacked" },
        ),
        RecipeSpec::Toolbar { density, layout } => {
            format!("{} · {}", density.as_str(), layout.as_str())
        }
        RecipeSpec::DesktopShell {
            navigation,
            content,
            density,
        } => {
            format!(
                "{} · {} · {}",
                navigation.as_str(),
                content.as_str(),
                density.as_str()
            )
        }
    }
}

fn push(recipes: &mut Vec<Recipe>, spec: RecipeSpec) {
    let number = recipes.len() + 1;
    let family = spec.family();
    let details = details(&spec);
    let id = format!("{}-{number:04}-{}", family.slug(), slug(&details));
    let name = format!("{} {number:04} · {details}", family.as_str());
    let summary = format!(
        "Native {} recipe: {details}. Category: {}. Tags: {}.",
        family.as_str(),
        family.category().as_str(),
        family.tags().join(", "),
    );
    let search_text = format!("{id} {name} {summary}").to_lowercase();
    recipes.push(Recipe {
        number,
        id,
        name,
        summary,
        search_text,
        spec,
    });
}

fn build_catalog() -> Vec<Recipe> {
    let mut recipes = Vec::with_capacity(1_000);
    for &variant in BUTTON_VARIANTS {
        for &size in CONTROL_SIZES {
            for &state in STATES {
                push(
                    &mut recipes,
                    RecipeSpec::Button {
                        variant,
                        size,
                        state,
                    },
                );
            }
        }
    }
    for &variant in ICON_BUTTON_VARIANTS {
        for &size in CONTROL_SIZES {
            for &state in STATES {
                push(
                    &mut recipes,
                    RecipeSpec::IconButton {
                        variant,
                        size,
                        state,
                    },
                );
            }
        }
    }
    for &variant in LINK_VARIANTS {
        for &underline in LINK_UNDERLINES {
            for &size in CONTROL_SIZES {
                for state in [State::Rest, State::Disabled] {
                    push(
                        &mut recipes,
                        RecipeSpec::Link {
                            variant,
                            underline,
                            size,
                            state,
                        },
                    );
                }
            }
        }
    }
    for &size in CONTROL_SIZES {
        for &state in STATES {
            for &mode in SliderMode::ALL {
                push(&mut recipes, RecipeSpec::Slider { size, state, mode });
            }
        }
    }
    for &size in CONTROL_SIZES {
        for &state in STATES {
            for selected in [false, true] {
                push(
                    &mut recipes,
                    RecipeSpec::ListRow {
                        size,
                        state,
                        selected,
                    },
                );
            }
        }
    }
    for &variant in BADGE_VARIANTS {
        for standard in [false, true] {
            for high_contrast in [false, true] {
                for icon in [false, true] {
                    push(
                        &mut recipes,
                        RecipeSpec::Badge {
                            variant,
                            standard,
                            high_contrast,
                            icon,
                        },
                    );
                }
            }
        }
    }
    for &variant in CALLOUT_VARIANTS {
        for &appearance in CALLOUT_APPEARANCES {
            for action in [false, true] {
                push(
                    &mut recipes,
                    RecipeSpec::Callout {
                        variant,
                        appearance,
                        action,
                    },
                );
            }
        }
    }
    for &size in CONTROL_SIZES {
        for &layout in DESCRIPTION_LAYOUTS {
            for dividers in [false, true] {
                push(
                    &mut recipes,
                    RecipeSpec::DescriptionList {
                        size,
                        layout,
                        dividers,
                    },
                );
            }
        }
    }
    for &surface in PanelSurface::ALL {
        for &density in Density::ALL {
            for &corner in Corner::ALL {
                push(
                    &mut recipes,
                    RecipeSpec::Panel {
                        surface,
                        density,
                        corner,
                    },
                );
            }
        }
    }
    for &tone in Tone::ALL {
        for &trend in Trend::ALL {
            for &layout in MetricLayout::ALL {
                push(
                    &mut recipes,
                    RecipeSpec::MetricCard {
                        tone,
                        trend,
                        layout,
                    },
                );
            }
        }
    }
    for &tone in Tone::ALL {
        for &layout in EmptyLayout::ALL {
            for action in [false, true] {
                push(
                    &mut recipes,
                    RecipeSpec::EmptyState {
                        tone,
                        layout,
                        action,
                    },
                );
            }
        }
    }
    for &density in Density::ALL {
        for &leading in HeaderLeading::ALL {
            for action in [false, true] {
                push(
                    &mut recipes,
                    RecipeSpec::PageHeader {
                        density,
                        leading,
                        action,
                    },
                );
            }
        }
    }
    for &density in Density::ALL {
        for &columns in FormColumns::ALL {
            for inline_labels in [false, true] {
                push(
                    &mut recipes,
                    RecipeSpec::FormGrid {
                        density,
                        columns,
                        inline_labels,
                    },
                );
            }
        }
    }
    for &density in Density::ALL {
        for &layout in ToolbarLayout::ALL {
            push(&mut recipes, RecipeSpec::Toolbar { density, layout });
        }
    }
    for &navigation in ShellNavigation::ALL {
        for &content in ShellContent::ALL {
            for &density in ShellDensity::ALL {
                push(
                    &mut recipes,
                    RecipeSpec::DesktopShell {
                        navigation,
                        content,
                        density,
                    },
                );
            }
        }
    }
    recipes
}
