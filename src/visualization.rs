
use plotters::prelude::*;

/// Plots multiple training loss histories to a PNG file.
/// series: Slice of (Name, Data, Color) tuples
/// filename: Output filename
pub fn plot_training_history(
    series_data: &[(&str, &[(f32, f32)], &RGBColor)],
    filename: &str,
) -> Result<(), Box<dyn std::error::Error>> {
    println!("Generating {}...", filename);
    let root = BitMapBackend::new(filename, (800, 600)).into_drawing_area();
    root.fill(&WHITE)?;

    // Find max loss and max epoch across all series
    let max_loss = series_data
        .iter()
        .flat_map(|(_, data, _)| data.iter().map(|(_, l)| *l))
        .fold(0.0, f32::max);
    
    let max_epoch = series_data
        .iter()
        .flat_map(|(_, data, _)| data.iter().map(|(e, _)| *e))
        .fold(100.0, f32::max); // Default to 100 if empty

    let mut chart = ChartBuilder::on(&root)
        .caption("Training Loss Comparison", ("sans-serif", 50).into_font())
        .margin(10)
        .x_label_area_size(30)
        .y_label_area_size(30)
        .build_cartesian_2d(0f32..max_epoch, 0f32..max_loss * 1.1)?;

    chart.configure_mesh().draw()?;

    for (name, data, color) in series_data {
        chart
            .draw_series(LineSeries::new(
                data.iter().copied(),
                *color,
            ))?
            .label(*name)
            .legend(|(x, y)| PathElement::new(vec![(x, y), (x + 20, y)], *color));
    }

    chart
        .configure_series_labels()
        .background_style(&WHITE.mix(0.8))
        .border_style(&BLACK)
        .draw()?;

    println!("Plot saved to {}", filename);
    Ok(())
}
