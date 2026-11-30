slint::include_modules!();
use std::time::{Instant, Duration};

fn main() -> Result<(), slint::PlatformError> {
    let ui = AppWindow::new()?;
    let start_time = Instant::now();
    
    // Initial State
    ui.set_brewed_cups(124);
    
    // Update Operation Time every second
    let ui_handle = ui.as_weak();
    let timer = slint::Timer::default();
    timer.start(slint::TimerMode::Repeated, Duration::from_secs(1), move || {
        if let Some(ui) = ui_handle.upgrade() {
            let elapsed = start_time.elapsed().as_secs();
            let time_str = format!("{:02}:{:02}:{:02}", elapsed / 3600, (elapsed % 3600) / 60, elapsed % 60);
            ui.set_op_time(time_str.into());
        }
    });

    // Handle Brew Request
    let ui_handle = ui.as_weak();
    ui.on_brew_requested(move |style, strength, volume, milk, sugar| {
        println!("Brewing {}ml of {} (Strength: {}%)", volume, style, strength);
        if milk { println!("Adding milk..."); }
        if sugar { println!("Adding sugar..."); }

        let ui_handle = ui_handle.clone();
        slint::Timer::single_shot(brew_duration(volume), move || {
            if let Some(ui) = ui_handle.upgrade() {
                ui.set_brewed_cups(ui.get_brewed_cups() + 1);
                ui.set_screen(Screen::Ready);
            }
        });
    });

    ui.run()
}

/// Simulated brew time: 3 s plus 10 ms per millilitre.
fn brew_duration(volume_ml: f32) -> Duration {
    Duration::from_millis(3000 + (volume_ml.max(0.0) * 10.0) as u64)
}

#[cfg(test)]
mod tests {
    use super::*;
    use slint::platform::software_renderer::{MinimalSoftwareWindow, RepaintBufferType};
    use slint::platform::{
        Platform, PlatformError, PointerEventButton, WindowAdapter, WindowEvent,
    };
    use slint::ComponentHandle;
    use std::cell::RefCell;
    use std::rc::Rc;

    struct TestPlatform(Rc<MinimalSoftwareWindow>);

    impl Platform for TestPlatform {
        fn create_window_adapter(&self) -> Result<Rc<dyn WindowAdapter>, PlatformError> {
            Ok(self.0.clone())
        }
    }

    #[test]
    fn brewer_controls_keep_their_values_and_callback() {
        let window = MinimalSoftwareWindow::new(RepaintBufferType::ReusedBuffer);
        slint::platform::set_platform(Box::new(TestPlatform(window.clone()))).unwrap();
        let ui = AppWindow::new().unwrap();
        window.set_size(slint::PhysicalSize::new(800, 480));
        ui.show().unwrap();

        let click = |x, y| {
            let position = slint::LogicalPosition::new(x, y);
            ui.window().dispatch_event(WindowEvent::PointerMoved { position });
            ui.window().dispatch_event(WindowEvent::PointerPressed {
                position,
                button: PointerEventButton::Left,
            });
            ui.window().dispatch_event(WindowEvent::PointerReleased {
                position,
                button: PointerEventButton::Left,
            });
        };
        let brewed = Rc::new(RefCell::new(None));
        let result = brewed.clone();
        ui.on_brew_requested(move |coffee, strength, volume, milk, sugar| {
            *result.borrow_mut() = Some((coffee.to_string(), strength, volume, milk, sugar));
        });

        assert_eq!(ui.get_screen(), Screen::Intro);
        click(100., 338.);
        assert_eq!(ui.get_selected_coffee(), "Espresso");
        click(400., 378.);
        assert_eq!(ui.get_screen(), Screen::Brewer);

        click(100., 338.);
        assert_eq!(ui.get_selected_coffee(), "Latte");
        click(250., 181.);
        assert_eq!(ui.get_strength(), 0.);
        click(770., 255.);
        assert_eq!(ui.get_volume(), 500.);
        click(350., 300.);
        click(650., 300.);
        click(500., 430.);
        assert_eq!(*brewed.borrow(), Some(("Latte".into(), 0., 500., true, true)));
        assert_eq!(ui.get_screen(), Screen::Brewing);
        *brewed.borrow_mut() = None;
        click(500., 430.);
        assert_eq!(*brewed.borrow(), None);
        ui.set_screen(Screen::Ready);
        click(568., 400.);
        assert_eq!(ui.get_screen(), Screen::Brewer);

        click(350., 300.);
        click(250., 255.);
        click(500., 430.);
        assert_eq!(*brewed.borrow(), Some(("Latte".into(), 0., 50., false, true)));
        ui.set_screen(Screen::Brewer);

        let start = slint::LogicalPosition::new(250., 181.);
        let end = slint::LogicalPosition::new(770., 181.);
        ui.window().dispatch_event(WindowEvent::PointerMoved { position: start });
        ui.window().dispatch_event(WindowEvent::PointerPressed {
            position: start,
            button: PointerEventButton::Left,
        });
        ui.window().dispatch_event(WindowEvent::PointerMoved { position: end });
        ui.window().dispatch_event(WindowEvent::PointerReleased {
            position: end,
            button: PointerEventButton::Left,
        });
        assert_eq!(ui.get_strength(), 100.);
        ui.window().dispatch_event(WindowEvent::KeyPressed {
            text: slint::platform::Key::LeftArrow.into(),
        });
        assert_eq!(ui.get_strength(), 99.);

        click(350., 300.);
        ui.window().dispatch_event(WindowEvent::KeyPressed { text: " ".into() });
        click(500., 430.);
        assert_eq!(*brewed.borrow(), Some(("Latte".into(), 99., 50., false, true)));
    }
}
