use crate::prelude::*;

// Go through the places that use LayoutJobExtension, and create a !tooltip version
// make that version work
// I know I want the !tooltip that returns ffrom mod to add the roll placeholder, and then caller can decide if they set the roll, if not it gets skipped
// otherwise its mostly the add element and add elemental
// prolly also want to start to color things like shield, wounds, armor

// TODO have the macro collapse constant strings without color
// idea, I parse the whole string, replace %
// push that through !format
// remember which section are colored and use that to break it into sections

pub struct Tooltip {
    sections: Vec<Section>,
    roll_idx: Option<usize>,
}
struct Section {
    color: Color32,
    text: String,
}

// Build the tooltip, called by the !tooltip macro
impl Tooltip {
    pub fn add_text(&mut self, text: String) {
        self.sections.push(Section { color: Color32::PLACEHOLDER, text });
    }
    pub fn add_roll_placeholder(&mut self) {
        if self.roll_idx.is_some() {
            panic!("%roll used twice in Tooltip");
        }
        self.roll_idx = Some(self.sections.len());
        self.sections.push(Section { color: Color32::PLACEHOLDER, text: String::new() });
    }
    pub fn add_roll_range(&mut self, range: RangeInclusive<u16>) {
        self.sections.push(Section { color: Color32::GRAY, text: format!("({}-{})", range.start(), range.end()) });
    }
}

// manip the tooltip
impl Tooltip {
    pub fn set_roll(&mut self, roll: u16) {
        if let Some(roll_idx) = self.roll_idx {
            self.sections[roll_idx].text = roll.to_string();
        }
    }
    pub fn overwrite_colors(&mut self, color: Color32) {
        for section in self.sections.iter_mut() {
            section.color = color;
        }
    }
}

impl Into<LayoutJob> for Tooltip {
    fn into(self) -> LayoutJob {
        let mut job = LayoutJob {
            wrap: TextWrapping { max_rows: 1, ..Default::default() },
            break_on_newline: false,
            ..Default::default()
        };
        for section in self.sections {
            job.append(&section.text, 0., TextFormat { color: section.color, ..Default::default() });
        }
        job
    }
}

impl Into<WidgetText> for Tooltip {
    fn into(self) -> WidgetText {
        WidgetText::LayoutJob(self.into())
    }
}