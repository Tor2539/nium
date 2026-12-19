use nium::{El, GridTrack, col, row, text};
use nium_kit_core::NiumKit;

use crate::{Density, FormColumns};

struct FormField {
    label: String,
    control: El,
    hint: Option<String>,
}

/// A responsive field matrix. The application retains ownership of every control and its state.
pub struct FormGrid {
    density: Density,
    columns: FormColumns,
    inline_labels: bool,
    fields: Vec<FormField>,
}

impl FormGrid {
    pub fn new() -> Self {
        Self {
            density: Density::Regular,
            columns: FormColumns::One,
            inline_labels: false,
            fields: Vec::new(),
        }
    }

    pub fn density(mut self, density: Density) -> Self {
        self.density = density;
        self
    }

    pub fn columns(mut self, columns: FormColumns) -> Self {
        self.columns = columns;
        self
    }

    pub fn inline_labels(mut self, inline: bool) -> Self {
        self.inline_labels = inline;
        self
    }

    pub fn field(mut self, label: impl Into<String>, control: El) -> Self {
        self.fields.push(FormField {
            label: label.into(),
            control,
            hint: None,
        });
        self
    }

    pub fn field_with_hint(
        mut self,
        label: impl Into<String>,
        control: El,
        hint: impl Into<String>,
    ) -> Self {
        self.fields.push(FormField {
            label: label.into(),
            control,
            hint: Some(hint.into()),
        });
        self
    }

    pub fn build(self, k: &NiumKit) -> El {
        let gap = self.density.gap() + 4.0;
        let fields = self.fields.into_iter().enumerate().map(|(index, field)| {
            let label = text(field.label)
                .key("label")
                .font(k.ty.small_medium)
                .color(k.c.text_muted)
                .wrap();
            let control = col()
                .key("control")
                .grow(1.0)
                .min_w(0.0)
                .child(field.control.max_w_full())
                .children(
                    field
                        .hint
                        .map(|hint| text(hint).font(k.caption()).color(k.c.text_faint).wrap()),
                );
            if self.inline_labels {
                row()
                    .key(format!("field-{index}"))
                    .w_full()
                    .min_w(0.0)
                    .gap(gap)
                    .center_y()
                    .child(col().w(108.0).shrink().min_w(64.0).child(label))
                    .child(control)
            } else {
                col()
                    .key(format!("field-{index}"))
                    .w_full()
                    .min_w(0.0)
                    .gap(5.0)
                    .child(label)
                    .child(control)
            }
        });
        col()
            .role("group")
            .label("Form")
            .w_full()
            .max_w_full()
            .min_w(0.0)
            .gap(gap)
            .grid_columns(&vec![GridTrack::new(0.0, 1.0); self.columns.count()])
            .children(fields)
    }
}

impl Default for FormGrid {
    fn default() -> Self {
        Self::new()
    }
}
