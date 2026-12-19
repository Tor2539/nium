mod composed;
mod native;

use std::rc::Rc;

use nium::El;
use nium_kit_core::NiumKit;

use crate::{EventAction, PreviewValues, Recipe, RecipeEvent};

pub(crate) struct EventSink<S> {
    recipe_id: Rc<str>,
    handler: Rc<dyn Fn(&mut S, RecipeEvent)>,
}

impl<S: 'static> EventSink<S> {
    pub(crate) fn new(recipe_id: String, handler: impl Fn(&mut S, RecipeEvent) + 'static) -> Self {
        Self {
            recipe_id: Rc::from(recipe_id),
            handler: Rc::new(handler),
        }
    }

    pub(crate) fn emit(&self, state: &mut S, action: EventAction) {
        (self.handler)(
            state,
            RecipeEvent {
                recipe_id: self.recipe_id.to_string(),
                action,
            },
        );
    }

    pub(crate) fn press(&self) -> impl Fn(&mut S) + 'static {
        let events = self.clone();
        move |state: &mut S| events.emit(state, EventAction::Press)
    }

    pub(crate) fn navigate(&self, destination: &'static str) -> impl Fn(&mut S) + 'static {
        let events = self.clone();
        move |state: &mut S| events.emit(state, EventAction::Navigate(destination.to_owned()))
    }

    pub(crate) fn changed(&self) -> impl Fn(&mut S, f32, bool) + 'static {
        let events = self.clone();
        move |state: &mut S, value, _done| events.emit(state, EventAction::Changed(value))
    }

    pub(crate) fn field_changed(&self, index: usize) -> impl Fn(&mut S, f32, bool) + 'static {
        let events = self.clone();
        move |state: &mut S, value, _done| {
            events.emit(state, EventAction::FieldChanged { index, value });
        }
    }
}

impl<S> Clone for EventSink<S> {
    fn clone(&self) -> Self {
        Self {
            recipe_id: Rc::clone(&self.recipe_id),
            handler: Rc::clone(&self.handler),
        }
    }
}

pub(crate) fn build<S: 'static>(
    recipe: &Recipe,
    kit: &NiumKit,
    values: &PreviewValues,
    events: EventSink<S>,
) -> El {
    native::build(recipe.spec(), kit, values.primary, events.clone())
        .unwrap_or_else(|| composed::build(recipe.spec(), kit, values, events))
}
