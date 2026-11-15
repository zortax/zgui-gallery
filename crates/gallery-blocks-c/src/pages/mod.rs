//! The page registry of this crate.

mod color_lab;
mod mixing_console;
mod photo_developer;
mod pixel_studio;
mod scene_viewport;
mod synthesizer;
mod vector_canvas;
mod video_timeline;

use gallery_kit::nav::{PageEntry, Section};

pub(crate) fn all() -> Vec<PageEntry> {
    vec![
        PageEntry {
            slug: "blocks/photo-developer",
            title: "Photo Developer",
            section: Section::Blocks,
            group: "Creative",
            summary: "A photo editor with a filmstrip, a before/after split, crop, a live histogram, a tone curve and adjustment panels.",
            keywords: &[
                "lightroom",
                "darktable",
                "photo",
                "raw",
                "histogram",
                "tone curve",
                "crop",
                "exif",
            ],
            badge: None,
            render: photo_developer::render,
        },
        PageEntry {
            slug: "blocks/vector-canvas",
            title: "Vector Canvas",
            section: Section::Blocks,
            group: "Creative",
            summary: "A design tool with a pan-and-zoom canvas, rulers, transform handles, smart guides, a layers tree and an inspector.",
            keywords: &[
                "figma", "sketch", "inkscape", "design", "shapes", "vector", "canvas", "layers",
                "snapping", "zoom",
            ],
            badge: None,
            render: vector_canvas::render,
        },
        PageEntry {
            slug: "blocks/pixel-studio",
            title: "Pixel Studio",
            section: Section::Blocks,
            group: "Creative",
            summary: "A pixel art editor with drawing tools, a palette, layers and frames, an onion skin and an animated preview.",
            keywords: &[
                "aseprite",
                "pixelorama",
                "sprite",
                "pixel art",
                "animation",
                "onion skin",
                "palette",
                "timeline",
            ],
            badge: None,
            render: pixel_studio::render,
        },
        PageEntry {
            slug: "blocks/color-lab",
            title: "Color Lab",
            section: Section::Blocks,
            group: "Creative",
            summary: "A colour picker with HSV, RGB and OKLCH channels, a tint and shade scale, a contrast checker and a swatch library.",
            keywords: &[
                "color picker",
                "palette",
                "contrast",
                "oklch",
                "wcag",
                "swatches",
            ],
            badge: None,
            render: color_lab::render,
        },
        PageEntry {
            slug: "blocks/scene-viewport",
            title: "Scene Viewport",
            section: Section::Blocks,
            group: "Creative",
            summary: "A 3D editor with a raymarched WGSL viewport, four shading modes, an outliner, an undo history and a properties panel.",
            keywords: &[
                "3d", "blender", "godot", "unity", "shader", "wgsl", "raymarch", "viewport",
                "outliner", "orbit", "camera",
            ],
            badge: None,
            render: scene_viewport::render,
        },
        PageEntry {
            slug: "blocks/video-timeline",
            title: "Video Timeline",
            section: Section::Blocks,
            group: "Media",
            summary: "A video editor with a media bin, a viewer, an inspector and a four-track timeline with snapping, trimming and a razor.",
            keywords: &[
                "video", "editor", "resolve", "premiere", "kdenlive", "nle", "timeline",
                "timecode", "trim", "surface",
            ],
            badge: None,
            render: video_timeline::render,
        },
        PageEntry {
            slug: "blocks/mixing-console",
            title: "Mixing Console",
            section: Section::Blocks,
            group: "Media",
            summary: "A mixer with channel strips, faders, pan knobs, meters with peak hold, an effects rack and a master bus.",
            keywords: &[
                "audio", "mixer", "daw", "faders", "meters", "vu", "knob", "ableton",
            ],
            badge: None,
            render: mixing_console::render,
        },
        PageEntry {
            slug: "blocks/synthesizer",
            title: "Synthesizer",
            section: Section::Blocks,
            group: "Media",
            summary: "A synthesizer with presets, two oscillators, a filter, envelopes, an LFO, effects, a modulation matrix and a keyboard.",
            keywords: &[
                "synth",
                "synthesizer",
                "serum",
                "vital",
                "adsr",
                "envelope",
                "oscillator",
                "knob",
                "piano",
                "keyboard",
                "modulation",
                "scope",
                "audio",
            ],
            badge: None,
            render: synthesizer::render,
        },
    ]
}
