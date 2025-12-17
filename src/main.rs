use std::num::NonZeroU32;
use std::rc::Rc;
use std::sync::Arc;
use winit::event::WindowEvent;
use winit::event_loop::{ControlFlow, EventLoop};
use winit::window::Window;
mod utils;
use utils::winit_app;
mod renderer;
use renderer::renderer::Renderer;
use rayon::prelude::*;


fn main() {
    let event_loop = EventLoop::new().unwrap();
    let context = softbuffer::Context::new(event_loop.owned_display_handle()).unwrap();

    let mut renderer = Renderer::new();
    let r_prt = core::ptr::NonNull::new(&mut renderer).unwrap();
    renderer.setup_scene();
    let arc_renderer = Arc::new(renderer);

    let mut app = winit_app::WinitAppBuilder::with_init(
        |elwt| {
            let window = elwt.create_window(Window::default_attributes());
            Rc::new(window.unwrap())
        },
        |_elwt, window| softbuffer::Surface::new(&context, window.clone()).unwrap(),
    )
    .with_event_handler(|window, surface, window_id, event, elwt| {
        elwt.set_control_flow(ControlFlow::Wait);

        if window_id != window.id() {
            return;
        }

        match event {
            WindowEvent::RedrawRequested => {
                let Some(surface) = surface else {
                    eprintln!("RedrawRequested fired before Resumed or after Suspended");
                    return;
                };
                let size = window.inner_size();
                surface
                    .resize(
                        NonZeroU32::new(size.width).unwrap(),
                        NonZeroU32::new(size.height).unwrap(),
                    )
                    .unwrap();

                let renderer = unsafe { r_prt.clone().as_mut() };
                renderer.update_scene();

                let mut buffer = surface.buffer_mut().unwrap();
                
                let width = buffer.width().get();
                let height: u32 = buffer.height().get();
                    
                buffer.par_iter_mut().enumerate().for_each(|(index, pixel)| {
                    let y = index as u32 / width;
                    let x = index as u32 % width;
                    
                    let rdr: &Renderer = &arc_renderer.as_ref();
                    let (red, green, blue) = (*rdr).render_pixel(x, y, width, height);
                    *pixel = blue as u32 | ((green as u32) << 8) | ((red as u32) << 16);
                    
                });

                buffer.present().unwrap();
            }
            WindowEvent::CloseRequested => {
                elwt.exit();
            }
            _ => {}
        }
    });

    event_loop.run_app(&mut app).unwrap();
}