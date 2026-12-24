//! Let OpenXR choose the physical GPU and add its required extensions, then
//! hand ownership of the Vulkan instance and device to wgpu.
use super::*;
use ash::vk::{self, Handle};
use std::time::{Duration, Instant};
use wgpu::hal::{self, vulkan as vkhal};

#[derive(Default)]
pub struct Detection {
    pub available: bool,
    worker: Option<std::thread::JoinHandle<bool>>,
    checked: Option<Instant>,
}
impl Detection {
    // Driver discovery can block. Only poll from the desktop launcher, and
    // finish destroying the probe instance before opening a real session.
    pub fn poll(&mut self, now: Instant) -> bool {
        if let Some(worker) = &self.worker {
            if worker.is_finished() {
                let available = self.worker.take().unwrap().join().unwrap_or(false);
                self.checked = Some(now);
                return std::mem::replace(&mut self.available, available) != available;
            }
        } else if self
            .checked
            .is_none_or(|last| now.duration_since(last) >= Duration::from_secs(15))
        {
            self.checked = Some(now);
            self.worker = std::thread::Builder::new()
                .name("OpenXR detection".into())
                .spawn(|| runtime().is_ok())
                .ok();
        }
        false
    }

    pub fn ready(&self) -> bool {
        self.worker.is_none()
    }
}

struct Runtime {
    instance: xr::Instance,
    system: xr::SystemId,
    api: u32,
    loader: ash::Entry,
    views: Vec<xr::ViewConfigurationView>,
}

fn runtime() -> Result<Runtime, Box<dyn std::error::Error>> {
    // SAFETY: use the system OpenXR and Vulkan loaders.
    unsafe {
        let entry = xr::Entry::load(&())?;
        let mut xr_ext = xr::ExtensionSet::default();
        xr_ext.khr_vulkan_enable2 = true;
        let instance = entry.create_instance(
            &xr::ApplicationInfo {
                application_name: "Tiny Arcade",
                api_version: xr::Version::new(1, 0, 0),
                ..Default::default()
            },
            &xr_ext,
            &[],
            &(),
        )?;
        let system = instance.system(xr::FormFactor::HEAD_MOUNTED_DISPLAY)?;
        let req = instance.graphics_requirements::<xr::Vulkan>(system)?;
        let version = xr::Version::new(1, 1, 0).max(req.min_api_version_supported);
        if version > req.max_api_version_supported {
            return Err("Runtime needs incompatible Vulkan version".into());
        }
        let api = vk::make_api_version(0, version.major() as _, version.minor() as _, 0);
        let loader = ash::Entry::load()?;
        let views = instance.enumerate_view_configuration_views(system, STEREO)?;
        if views.len() != 2 {
            return Err("Expected stereo views".into());
        }
        Ok(Runtime {
            instance,
            system,
            api,
            loader,
            views,
        })
    }
}

pub fn start(
    window: std::sync::Arc<winit::window::Window>,
) -> Result<(Gpu, wgpu::Surface<'static>, Vr), Box<dyn std::error::Error>> {
    // SAFETY: use the system loaders and pass live create-info chains for the
    // duration of each call. All handles below belong to the same instance.
    unsafe {
        let Runtime {
            instance,
            system,
            api,
            loader,
            views,
        } = runtime()?;
        let proc = std::mem::transmute::<
            vk::PFN_vkGetInstanceProcAddr,
            xr::sys::platform::VkGetInstanceProcAddr,
        >(loader.static_fn().get_instance_proc_addr);
        let flags = wgpu::InstanceFlags::empty();
        let extensions = vkhal::Instance::desired_extensions(&loader, api, flags)?;
        let names: Vec<_> = extensions.iter().map(|e| e.as_ptr()).collect();
        let app = vk::ApplicationInfo::default()
            .api_version(api)
            .application_name(c"Tiny Arcade");
        let info = vk::InstanceCreateInfo::default()
            .application_info(&app)
            .enabled_extension_names(&names);
        let raw = instance
            .create_vulkan_instance(system, proc, std::ptr::from_ref(&info).cast())?
            .map_err(vk::Result::from_raw)?;
        let vk_instance = ash::Instance::load(loader.static_fn(), vk::Instance::from_raw(raw as _));
        let hal = vkhal::Instance::from_raw(
            loader,
            vk_instance,
            api,
            0,
            None,
            extensions,
            flags,
            false,
            None,
        )?;
        let physical = instance.vulkan_graphics_device(system, raw)?;
        let pd = vk::PhysicalDevice::from_raw(physical as _);
        let vk_instance = hal.shared_instance().raw_instance();
        let family = vk_instance
            .get_physical_device_queue_family_properties(pd)
            .iter()
            .position(|p| p.queue_flags.contains(vk::QueueFlags::GRAPHICS))
            .ok_or("No graphics queue")? as u32;
        let exposed = hal.expose_adapter(pd).ok_or("Unsupported headset GPU")?;
        let adapter = &exposed.adapter;
        let features = wgpu::Features::empty();
        let extensions = adapter.required_device_extensions(features);
        let names: Vec<_> = extensions.iter().map(|e| e.as_ptr()).collect();
        let mut enabled = adapter.physical_device_features(&extensions, features);
        let queues = [vk::DeviceQueueCreateInfo::default()
            .queue_family_index(family)
            .queue_priorities(&[1.])];
        let info = enabled.add_to_device_create(
            vk::DeviceCreateInfo::default()
                .queue_create_infos(&queues)
                .enabled_extension_names(&names),
        );
        let device = instance
            .create_vulkan_device(system, proc, physical, std::ptr::from_ref(&info).cast())?
            .map_err(vk::Result::from_raw)?;
        let vk_device = ash::Device::load(vk_instance.fp_v1_0(), vk::Device::from_raw(device as _));
        let open = adapter.device_from_raw(
            vk_device,
            None,
            &extensions,
            features,
            &Default::default(),
            family,
            0,
        )?;
        let graphics = wgpu::Instance::from_hal::<vkhal::Api>(hal);
        let adapter = graphics.create_adapter_from_hal::<vkhal::Api>(exposed);
        let surface = graphics.create_surface(window.clone())?;
        if !adapter.is_surface_supported(&surface) {
            return Err("Headset GPU cannot present to desktop".into());
        }
        let (dev, queue) =
            adapter.create_device_from_hal::<vkhal::Api>(open, &Default::default(), None)?;
        let gpu = Gpu::from_device(adapter, dev, queue, Some(&surface), BOARD[0], BOARD[1]);
        let (session, wait, stream) = instance.create_session::<xr::Vulkan>(
            system,
            &xr::vulkan::SessionCreateInfo {
                instance: raw,
                physical_device: physical,
                device,
                queue_family_index: family,
                queue_index: 0,
            },
        )?;
        let space =
            session.create_reference_space(xr::ReferenceSpaceType::LOCAL, xr::Posef::IDENTITY)?;
        let formats = session.enumerate_swapchain_formats()?;
        let (color, format) = [
            (
                vk::Format::R8G8B8A8_SRGB,
                wgpu::TextureFormat::Rgba8UnormSrgb,
            ),
            (
                vk::Format::B8G8R8A8_SRGB,
                wgpu::TextureFormat::Bgra8UnormSrgb,
            ),
        ]
        .into_iter()
        .find(|(v, _)| formats.contains(&(v.as_raw() as _)))
        .ok_or("No sRGB headset format")?;
        let width = views[0].recommended_image_rect_width;
        let height = views[0].recommended_image_rect_height;
        let chain = session.create_swapchain(&xr::SwapchainCreateInfo {
            create_flags: xr::SwapchainCreateFlags::EMPTY,
            usage_flags: xr::SwapchainUsageFlags::COLOR_ATTACHMENT,
            format: color.as_raw() as _,
            sample_count: 1,
            width,
            height,
            face_count: 1,
            array_size: 2,
            mip_count: 1,
        })?;
        let size = wgpu::Extent3d {
            width,
            height,
            depth_or_array_layers: 2,
        };
        // The runtime owns the images. A no-op drop callback keeps HAL from
        // freeing them. Drop the views before destroying the swapchain.
        let mut images = Vec::new();
        for image in chain.enumerate_images()? {
            let texture = vkhal::Device::texture_from_raw(
                vk::Image::from_raw(image),
                &hal::TextureDescriptor {
                    label: None,
                    size,
                    mip_level_count: 1,
                    sample_count: 1,
                    dimension: wgpu::TextureDimension::D2,
                    format,
                    usage: hal::TextureUses::COLOR_TARGET,
                    memory_flags: hal::MemoryFlags::empty(),
                    view_formats: vec![],
                },
                Some(Box::new(|| {})),
            );
            let texture = gpu.device.create_texture_from_hal::<vkhal::Api>(
                texture,
                &wgpu::TextureDescriptor {
                    label: None,
                    size,
                    mip_level_count: 1,
                    sample_count: 1,
                    dimension: wgpu::TextureDimension::D2,
                    format,
                    usage: wgpu::TextureUsages::RENDER_ATTACHMENT,
                    view_formats: &[],
                },
            );
            images.push([0, 1].map(|i| {
                texture.create_view(&wgpu::TextureViewDescriptor {
                    dimension: Some(wgpu::TextureViewDimension::D2),
                    base_array_layer: i,
                    array_layer_count: Some(1),
                    ..Default::default()
                })
            }));
        }
        let renderer = Renderer::new(&gpu, format);
        let actions = input::Actions::new(&instance, &session)
            .inspect_err(|e| eprintln!("OpenXR controllers unavailable: {e}"))
            .ok();
        let vr = Vr {
            actions,
            hands: Default::default(),
            wall: Default::default(),
            focused: false,
            seat: None,
            device: gpu.device.clone(),
            images,
            chain,
            session,
            wait,
            stream,
            space,
            instance,
            renderer,
            running: false,
            start: std::time::Instant::now(),
            rect: xr::Rect2Di {
                offset: Default::default(),
                extent: xr::Extent2Di {
                    width: width as _,
                    height: height as _,
                },
            },
        };
        Ok((gpu, surface, vr))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn detection_only_invalidates_on_availability_changes() {
        let mut detection = Detection::default();
        let now = Instant::now();
        for (available, changed) in [(true, true), (true, false), (false, true)] {
            let worker = std::thread::spawn(move || available);
            while !worker.is_finished() {
                std::thread::yield_now();
            }
            detection.worker = Some(worker);
            assert_eq!(detection.poll(now), changed);
            assert_eq!(detection.available, available);
            assert!(!detection.poll(now + Duration::from_secs(1)));
            assert!(detection.ready());
        }
    }
}
