use crate::ast::PlotType;
use egui::Color32;

pub struct LineData {
    pub x: Vec<f64>,
    pub y: Vec<f64>,
    pub plot_type: PlotType,
    pub color: Color32,
    pub label: String,
}

pub struct PlotData {
    pub title: String,
    pub xlabel: String,
    pub ylabel: String,
    pub show_legend: bool,
    pub lines: Vec<LineData>,
}