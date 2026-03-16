use egui::{Color32, text::*};

use crate::elemental::{Element, Elemental};

pub trait LayoutJobExtension {
    fn add(&mut self, text: &str, color: Option<Color32>);
    fn add_element(&mut self, text: &str, element: Element);
    fn add_elemental(&mut self, texts: Elemental<impl ToString>, sep: &str);
    fn prepend(&mut self, text: &str, color: Option<Color32>);
    fn prepend_format(&mut self, text: &str, format: TextFormat);
    // TODO shouldn't I instead do that on the ui?
    // like ui.visuals_mut().override_text_color -> try, and remove this
    fn replace_placeholder_color(&mut self, color: Color32);
}

impl LayoutJobExtension for LayoutJob {
    fn add(&mut self, text: &str, color: Option<Color32>) {
        self.append(text, 0., TextFormat { color: color.unwrap_or(Color32::PLACEHOLDER), ..Default::default() });
    }

    fn add_element(&mut self, text: &str, element: Element) {
        self.add(text, Some(element.color()));
    }

    fn add_elemental(&mut self, texts: Elemental<impl ToString>, sep: &str) {
        let range_start = self.text.len();
        self.text += sep;
        let range = range_start..self.text.len();
        let format = TextFormat { color: Color32::PLACEHOLDER, ..Default::default() };

        self.add_element(&texts.bleed.to_string(), Element::Bleed);
        self.sections.push(LayoutSection { leading_space:0., byte_range: range.clone(), format: format.clone() });
        self.add_element(&texts.fracture.to_string(), Element::Fracture);
        self.sections.push(LayoutSection { leading_space:0., byte_range: range.clone(), format: format.clone() });
        self.add_element(&texts.madness.to_string(), Element::Madness);
        self.sections.push(LayoutSection { leading_space:0., byte_range: range, format });
        self.add_element(&texts.void.to_string(), Element::Void);
    }

    fn prepend(&mut self, text: &str, color: Option<Color32>) {
        self.prepend_format(text, TextFormat { color: color.unwrap_or(Color32::PLACEHOLDER), ..Default::default() });
    }

    fn prepend_format(&mut self, text: &str, format: TextFormat) {
        let range_start = self.text.len();
        self.text += text;

        self.sections.insert(0, LayoutSection {
            leading_space: 0.,
            byte_range: range_start..self.text.len(),
            format
        });
    }
    
    fn replace_placeholder_color(&mut self, color: Color32) {
        for section in self.sections.iter_mut() {
            section.format.color = color;
        }
    }
}
