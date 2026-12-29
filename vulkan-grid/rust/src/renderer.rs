//! Renderizador Vulkan minimo: un pipeline, una textura (atlas de letras) y un solo draw instanciado.

use std::ffi::c_void;
use std::io::Cursor;
use std::sync::atomic::{AtomicBool, Ordering};
use std::time::Instant;

use ash::vk;

use crate::scene::{Quad, Scene, MAX_QUADS};
use crate::thumbs::{LAYERS, THUMB_BYTES, THUMB_H, THUMB_W};
use crate::log;

const FRAMES: usize = 2;
const VERT: &[u8] = include_bytes!("../shaders/quad.vert.spv");
const FRAG: &[u8] = include_bytes!("../shaders/quad.frag.spv");

pub struct Atlas {
    pub pixels: Vec<u8>,
    pub width: u32,
    pub height: u32,
}

unsafe fn memory_type(
    props: &vk::PhysicalDeviceMemoryProperties,
    bits: u32,
    flags: vk::MemoryPropertyFlags,
) -> Result<u32, vk::Result> {
    (0..props.memory_type_count)
        .find(|&i| bits & (1 << i) != 0 && props.memory_types[i as usize].property_flags.contains(flags))
        .ok_or(vk::Result::ERROR_OUT_OF_DEVICE_MEMORY)
}

unsafe fn buffer(
    device: &ash::Device,
    props: &vk::PhysicalDeviceMemoryProperties,
    size: u64,
    usage: vk::BufferUsageFlags,
) -> Result<(vk::Buffer, vk::DeviceMemory, *mut c_void), vk::Result> {
    let buf = device.create_buffer(&vk::BufferCreateInfo::default().size(size).usage(usage), None)?;
    let req = device.get_buffer_memory_requirements(buf);
    let ty = memory_type(
        props,
        req.memory_type_bits,
        vk::MemoryPropertyFlags::HOST_VISIBLE | vk::MemoryPropertyFlags::HOST_COHERENT,
    )?;
    let mem = device.allocate_memory(
        &vk::MemoryAllocateInfo::default().allocation_size(req.size).memory_type_index(ty),
        None,
    )?;
    device.bind_buffer_memory(buf, mem, 0)?;
    let ptr = device.map_memory(mem, 0, size, vk::MemoryMapFlags::empty())?;
    Ok((buf, mem, ptr))
}

/// Corre hasta que `stop` sea true. Los recursos se liberan al salir.
pub unsafe fn run(window: *mut c_void, atlas: &Atlas, stop: &AtomicBool, translucent: bool) -> Result<(), Box<dyn std::error::Error>> {
    let entry = ash::Entry::load()?;
    let app = vk::ApplicationInfo::default().api_version(vk::API_VERSION_1_1);
    let inst_ext = [ash::khr::surface::NAME.as_ptr(), ash::khr::android_surface::NAME.as_ptr()];
    let instance = entry.create_instance(
        &vk::InstanceCreateInfo::default().application_info(&app).enabled_extension_names(&inst_ext),
        None,
    )?;
    let surface_fn = ash::khr::surface::Instance::new(&entry, &instance);
    let android_fn = ash::khr::android_surface::Instance::new(&entry, &instance);
    let surface = android_fn.create_android_surface(
        &vk::AndroidSurfaceCreateInfoKHR::default().window(window.cast()),
        None,
    )?;

    let pdev = *instance.enumerate_physical_devices()?.first().ok_or("sin GPU")?;
    let family = instance
        .get_physical_device_queue_family_properties(pdev)
        .iter()
        .enumerate()
        .find(|(i, q)| {
            q.queue_flags.contains(vk::QueueFlags::GRAPHICS)
                && surface_fn.get_physical_device_surface_support(pdev, *i as u32, surface).unwrap_or(false)
        })
        .map(|(i, _)| i as u32)
        .ok_or("sin cola grafica")?;
    let prio = [1.0f32];
    let queues = [vk::DeviceQueueCreateInfo::default().queue_family_index(family).queue_priorities(&prio)];
    let dev_ext = [ash::khr::swapchain::NAME.as_ptr()];
    let device = instance.create_device(
        pdev,
        &vk::DeviceCreateInfo::default().queue_create_infos(&queues).enabled_extension_names(&dev_ext),
        None,
    )?;
    let queue = device.get_device_queue(family, 0);
    let mem_props = instance.get_physical_device_memory_properties(pdev);
    let swap_fn = ash::khr::swapchain::Device::new(&instance, &device);

    // swapchain
    let caps = surface_fn.get_physical_device_surface_capabilities(pdev, surface)?;
    let formats = surface_fn.get_physical_device_surface_formats(pdev, surface)?;
    let format = formats
        .iter()
        .find(|f| f.format == vk::Format::R8G8B8A8_UNORM)
        .copied()
        .unwrap_or(formats[0]);
    let extent = caps.current_extent;
    let mut count = caps.min_image_count + 1;
    if caps.max_image_count > 0 {
        count = count.min(caps.max_image_count);
    }
    // encima del video hace falta que la superficie respete la transparencia (colores premultiplicados)
    let alpha = if translucent && caps.supported_composite_alpha.contains(vk::CompositeAlphaFlagsKHR::PRE_MULTIPLIED) {
        vk::CompositeAlphaFlagsKHR::PRE_MULTIPLIED
    } else if !translucent && caps.supported_composite_alpha.contains(vk::CompositeAlphaFlagsKHR::OPAQUE) {
        vk::CompositeAlphaFlagsKHR::OPAQUE
    } else {
        vk::CompositeAlphaFlagsKHR::INHERIT
    };
    let swapchain = swap_fn.create_swapchain(
        &vk::SwapchainCreateInfoKHR::default()
            .surface(surface)
            .min_image_count(count)
            .image_format(format.format)
            .image_color_space(format.color_space)
            .image_extent(extent)
            .image_array_layers(1)
            .image_usage(vk::ImageUsageFlags::COLOR_ATTACHMENT)
            .pre_transform(caps.current_transform)
            .composite_alpha(alpha)
            .present_mode(vk::PresentModeKHR::FIFO)
            .clipped(true),
        None,
    )?;
    log(&format!("swapchain {}x{} {} imagenes", extent.width, extent.height, count));

    let color_range = vk::ImageSubresourceRange::default()
        .aspect_mask(vk::ImageAspectFlags::COLOR)
        .level_count(1)
        .layer_count(1);

    // render pass
    let attachments = [vk::AttachmentDescription::default()
        .format(format.format)
        .samples(vk::SampleCountFlags::TYPE_1)
        .load_op(vk::AttachmentLoadOp::CLEAR)
        .store_op(vk::AttachmentStoreOp::STORE)
        .initial_layout(vk::ImageLayout::UNDEFINED)
        .final_layout(vk::ImageLayout::PRESENT_SRC_KHR)];
    let refs = [vk::AttachmentReference::default().layout(vk::ImageLayout::COLOR_ATTACHMENT_OPTIMAL)];
    let subpasses = [vk::SubpassDescription::default()
        .pipeline_bind_point(vk::PipelineBindPoint::GRAPHICS)
        .color_attachments(&refs)];
    let deps = [vk::SubpassDependency::default()
        .src_subpass(vk::SUBPASS_EXTERNAL)
        .src_stage_mask(vk::PipelineStageFlags::COLOR_ATTACHMENT_OUTPUT)
        .dst_stage_mask(vk::PipelineStageFlags::COLOR_ATTACHMENT_OUTPUT)
        .dst_access_mask(vk::AccessFlags::COLOR_ATTACHMENT_WRITE)];
    let render_pass = device.create_render_pass(
        &vk::RenderPassCreateInfo::default().attachments(&attachments).subpasses(&subpasses).dependencies(&deps),
        None,
    )?;

    let mut views = Vec::new();
    let mut framebuffers = Vec::new();
    for image in swap_fn.get_swapchain_images(swapchain)? {
        let view = device.create_image_view(
            &vk::ImageViewCreateInfo::default()
                .image(image)
                .view_type(vk::ImageViewType::TYPE_2D)
                .format(format.format)
                .subresource_range(color_range),
            None,
        )?;
        let att = [view];
        framebuffers.push(device.create_framebuffer(
            &vk::FramebufferCreateInfo::default()
                .render_pass(render_pass)
                .attachments(&att)
                .width(extent.width)
                .height(extent.height)
                .layers(1),
            None,
        )?);
        views.push(view);
    }

    let pool = device.create_command_pool(
        &vk::CommandPoolCreateInfo::default()
            .queue_family_index(family)
            .flags(vk::CommandPoolCreateFlags::RESET_COMMAND_BUFFER),
        None,
    )?;
    let cmds = device.allocate_command_buffers(
        &vk::CommandBufferAllocateInfo::default().command_pool(pool).command_buffer_count(FRAMES as u32),
    )?;

    // atlas de letras
    let (staging, staging_mem, ptr) =
        buffer(&device, &mem_props, atlas.pixels.len() as u64, vk::BufferUsageFlags::TRANSFER_SRC)?;
    std::ptr::copy_nonoverlapping(atlas.pixels.as_ptr(), ptr.cast(), atlas.pixels.len());
    let tex_extent = vk::Extent3D { width: atlas.width, height: atlas.height, depth: 1 };
    let tex = device.create_image(
        &vk::ImageCreateInfo::default()
            .image_type(vk::ImageType::TYPE_2D)
            .format(vk::Format::R8_UNORM)
            .extent(tex_extent)
            .mip_levels(1)
            .array_layers(1)
            .samples(vk::SampleCountFlags::TYPE_1)
            .usage(vk::ImageUsageFlags::TRANSFER_DST | vk::ImageUsageFlags::SAMPLED),
        None,
    )?;
    let req = device.get_image_memory_requirements(tex);
    let ty = memory_type(&mem_props, req.memory_type_bits, vk::MemoryPropertyFlags::DEVICE_LOCAL)?;
    let tex_mem = device.allocate_memory(
        &vk::MemoryAllocateInfo::default().allocation_size(req.size).memory_type_index(ty),
        None,
    )?;
    device.bind_image_memory(tex, tex_mem, 0)?;

    let thumb_range = color_range.layer_count(LAYERS as u32);
    let thumb_tex = device.create_image(
        &vk::ImageCreateInfo::default()
            .image_type(vk::ImageType::TYPE_2D)
            .format(vk::Format::R8G8B8A8_UNORM)
            .extent(vk::Extent3D { width: THUMB_W, height: THUMB_H, depth: 1 })
            .mip_levels(1)
            .array_layers(LAYERS as u32)
            .samples(vk::SampleCountFlags::TYPE_1)
            .usage(vk::ImageUsageFlags::TRANSFER_DST | vk::ImageUsageFlags::SAMPLED),
        None,
    )?;
    let req = device.get_image_memory_requirements(thumb_tex);
    let ty = memory_type(&mem_props, req.memory_type_bits, vk::MemoryPropertyFlags::DEVICE_LOCAL)?;
    let thumb_mem = device.allocate_memory(
        &vk::MemoryAllocateInfo::default().allocation_size(req.size).memory_type_index(ty),
        None,
    )?;
    device.bind_image_memory(thumb_tex, thumb_mem, 0)?;

    let up = cmds[0];
    device.begin_command_buffer(up, &vk::CommandBufferBeginInfo::default())?;
    let to_dst = vk::ImageMemoryBarrier::default()
        .image(tex)
        .subresource_range(color_range)
        .old_layout(vk::ImageLayout::UNDEFINED)
        .new_layout(vk::ImageLayout::TRANSFER_DST_OPTIMAL)
        .dst_access_mask(vk::AccessFlags::TRANSFER_WRITE);
    device.cmd_pipeline_barrier(
        up,
        vk::PipelineStageFlags::TOP_OF_PIPE,
        vk::PipelineStageFlags::TRANSFER,
        vk::DependencyFlags::empty(),
        &[],
        &[],
        &[to_dst],
    );
    let copy = vk::BufferImageCopy::default()
        .image_subresource(
            vk::ImageSubresourceLayers::default().aspect_mask(vk::ImageAspectFlags::COLOR).layer_count(1),
        )
        .image_extent(tex_extent);
    device.cmd_copy_buffer_to_image(up, staging, tex, vk::ImageLayout::TRANSFER_DST_OPTIMAL, &[copy]);
    let to_read = vk::ImageMemoryBarrier::default()
        .image(tex)
        .subresource_range(color_range)
        .old_layout(vk::ImageLayout::TRANSFER_DST_OPTIMAL)
        .new_layout(vk::ImageLayout::SHADER_READ_ONLY_OPTIMAL)
        .src_access_mask(vk::AccessFlags::TRANSFER_WRITE)
        .dst_access_mask(vk::AccessFlags::SHADER_READ);
    device.cmd_pipeline_barrier(
        up,
        vk::PipelineStageFlags::TRANSFER,
        vk::PipelineStageFlags::FRAGMENT_SHADER,
        vk::DependencyFlags::empty(),
        &[],
        &[],
        &[to_read],
    );
    let thumbs_ready = vk::ImageMemoryBarrier::default()
        .image(thumb_tex)
        .subresource_range(thumb_range)
        .old_layout(vk::ImageLayout::UNDEFINED)
        .new_layout(vk::ImageLayout::SHADER_READ_ONLY_OPTIMAL)
        .dst_access_mask(vk::AccessFlags::SHADER_READ);
    device.cmd_pipeline_barrier(
        up,
        vk::PipelineStageFlags::TOP_OF_PIPE,
        vk::PipelineStageFlags::FRAGMENT_SHADER,
        vk::DependencyFlags::empty(),
        &[],
        &[],
        &[thumbs_ready],
    );
    device.end_command_buffer(up)?;
    let up_list = [up];
    device.queue_submit(queue, &[vk::SubmitInfo::default().command_buffers(&up_list)], vk::Fence::null())?;
    device.queue_wait_idle(queue)?;
    device.destroy_buffer(staging, None);
    device.free_memory(staging_mem, None);

    let tex_view = device.create_image_view(
        &vk::ImageViewCreateInfo::default()
            .image(tex)
            .view_type(vk::ImageViewType::TYPE_2D)
            .format(vk::Format::R8_UNORM)
            .subresource_range(color_range),
        None,
    )?;
    let sampler = device.create_sampler(
        &vk::SamplerCreateInfo::default()
            .mag_filter(vk::Filter::LINEAR)
            .min_filter(vk::Filter::LINEAR)
            .address_mode_u(vk::SamplerAddressMode::CLAMP_TO_EDGE)
            .address_mode_v(vk::SamplerAddressMode::CLAMP_TO_EDGE),
        None,
    )?;
    let thumb_view = device.create_image_view(
        &vk::ImageViewCreateInfo::default()
            .image(thumb_tex)
            .view_type(vk::ImageViewType::TYPE_2D_ARRAY)
            .format(vk::Format::R8G8B8A8_UNORM)
            .subresource_range(thumb_range),
        None,
    )?;
    let bindings = [0, 1].map(|i| {
        vk::DescriptorSetLayoutBinding::default()
            .binding(i)
            .descriptor_type(vk::DescriptorType::COMBINED_IMAGE_SAMPLER)
            .descriptor_count(1)
            .stage_flags(vk::ShaderStageFlags::FRAGMENT)
    });
    let set_layout = device
        .create_descriptor_set_layout(&vk::DescriptorSetLayoutCreateInfo::default().bindings(&bindings), None)?;
    let sizes = [vk::DescriptorPoolSize { ty: vk::DescriptorType::COMBINED_IMAGE_SAMPLER, descriptor_count: 2 }];
    let desc_pool = device.create_descriptor_pool(
        &vk::DescriptorPoolCreateInfo::default().max_sets(1).pool_sizes(&sizes),
        None,
    )?;
    let layouts = [set_layout];
    let desc_set = device.allocate_descriptor_sets(
        &vk::DescriptorSetAllocateInfo::default().descriptor_pool(desc_pool).set_layouts(&layouts),
    )?[0];
    let image_info = [vk::DescriptorImageInfo {
        sampler,
        image_view: tex_view,
        image_layout: vk::ImageLayout::SHADER_READ_ONLY_OPTIMAL,
    }];
    let thumb_info = [vk::DescriptorImageInfo {
        sampler,
        image_view: thumb_view,
        image_layout: vk::ImageLayout::SHADER_READ_ONLY_OPTIMAL,
    }];
    device.update_descriptor_sets(
        &[vk::WriteDescriptorSet::default()
            .dst_set(desc_set)
            .descriptor_type(vk::DescriptorType::COMBINED_IMAGE_SAMPLER)
            .image_info(&image_info),
        vk::WriteDescriptorSet::default()
            .dst_set(desc_set)
            .dst_binding(1)
            .descriptor_type(vk::DescriptorType::COMBINED_IMAGE_SAMPLER)
            .image_info(&thumb_info)],
        &[],
    );

    // pipeline
    let vert = device.create_shader_module(
        &vk::ShaderModuleCreateInfo::default().code(&ash::util::read_spv(&mut Cursor::new(VERT))?),
        None,
    )?;
    let frag = device.create_shader_module(
        &vk::ShaderModuleCreateInfo::default().code(&ash::util::read_spv(&mut Cursor::new(FRAG))?),
        None,
    )?;
    let stages = [
        vk::PipelineShaderStageCreateInfo::default().stage(vk::ShaderStageFlags::VERTEX).module(vert).name(c"main"),
        vk::PipelineShaderStageCreateInfo::default().stage(vk::ShaderStageFlags::FRAGMENT).module(frag).name(c"main"),
    ];
    let binding = [vk::VertexInputBindingDescription {
        binding: 0,
        stride: std::mem::size_of::<Quad>() as u32,
        input_rate: vk::VertexInputRate::INSTANCE,
    }];
    let attrs: Vec<_> = (0..5)
        .map(|i| vk::VertexInputAttributeDescription {
            location: i,
            binding: 0,
            format: vk::Format::R32G32B32A32_SFLOAT,
            offset: i * 16,
        })
        .collect();
    let vertex_input = vk::PipelineVertexInputStateCreateInfo::default()
        .vertex_binding_descriptions(&binding)
        .vertex_attribute_descriptions(&attrs);
    let assembly = vk::PipelineInputAssemblyStateCreateInfo::default().topology(vk::PrimitiveTopology::TRIANGLE_LIST);
    let viewports = [vk::Viewport {
        x: 0.0,
        y: 0.0,
        width: extent.width as f32,
        height: extent.height as f32,
        min_depth: 0.0,
        max_depth: 1.0,
    }];
    let scissors = [vk::Rect2D { offset: vk::Offset2D::default(), extent }];
    let viewport = vk::PipelineViewportStateCreateInfo::default().viewports(&viewports).scissors(&scissors);
    let raster = vk::PipelineRasterizationStateCreateInfo::default()
        .polygon_mode(vk::PolygonMode::FILL)
        .cull_mode(vk::CullModeFlags::NONE)
        .line_width(1.0);
    let msaa = vk::PipelineMultisampleStateCreateInfo::default().rasterization_samples(vk::SampleCountFlags::TYPE_1);
    let blend_att = [vk::PipelineColorBlendAttachmentState::default()
        .blend_enable(true)
        .src_color_blend_factor(vk::BlendFactor::SRC_ALPHA)
        .dst_color_blend_factor(vk::BlendFactor::ONE_MINUS_SRC_ALPHA)
        .color_blend_op(vk::BlendOp::ADD)
        .src_alpha_blend_factor(vk::BlendFactor::ONE)
        .dst_alpha_blend_factor(vk::BlendFactor::ONE_MINUS_SRC_ALPHA)
        .alpha_blend_op(vk::BlendOp::ADD)
        .color_write_mask(vk::ColorComponentFlags::RGBA)];
    let blend = vk::PipelineColorBlendStateCreateInfo::default().attachments(&blend_att);
    let pipe_layout =
        device.create_pipeline_layout(&vk::PipelineLayoutCreateInfo::default().set_layouts(&layouts), None)?;
    let pipeline = device
        .create_graphics_pipelines(
            vk::PipelineCache::null(),
            &[vk::GraphicsPipelineCreateInfo::default()
                .stages(&stages)
                .vertex_input_state(&vertex_input)
                .input_assembly_state(&assembly)
                .viewport_state(&viewport)
                .rasterization_state(&raster)
                .multisample_state(&msaa)
                .color_blend_state(&blend)
                .layout(pipe_layout)
                .render_pass(render_pass)],
            None,
        )
        .map_err(|(_, e)| e)?[0];
    device.destroy_shader_module(vert, None);
    device.destroy_shader_module(frag, None);

    // por frame: buffer de instancias y sincronizacion
    let mut instances = Vec::new();
    let mut fences = Vec::new();
    let mut uploads = Vec::new();
    let mut acquired = Vec::new();
    for _ in 0..FRAMES {
        instances.push(buffer(
            &device,
            &mem_props,
            (MAX_QUADS * std::mem::size_of::<Quad>()) as u64,
            vk::BufferUsageFlags::VERTEX_BUFFER,
        )?);
        uploads.push(buffer(&device, &mem_props, THUMB_BYTES as u64, vk::BufferUsageFlags::TRANSFER_SRC)?);
        fences.push(device.create_fence(&vk::FenceCreateInfo::default().flags(vk::FenceCreateFlags::SIGNALED), None)?);
        acquired.push(device.create_semaphore(&vk::SemaphoreCreateInfo::default(), None)?);
    }
    let mut rendered = Vec::new();
    for _ in 0..framebuffers.len() {
        rendered.push(device.create_semaphore(&vk::SemaphoreCreateInfo::default(), None)?);
    }

    let mut scene = Scene::new();
    let mut uploaded = 0u32;
    let mut frame = 0usize;
    let mut last = Instant::now();
    let (mut n, mut sum, mut max, mut slow, mut cpu) = (0u32, 0.0f32, 0.0f32, 0u32, 0.0f32);

    let mut shown: Vec<Quad> = Vec::new(); // lo que esta en pantalla
    let mut skipped = 0u32;

    while !stop.load(Ordering::Relaxed) {
        let f = frame % FRAMES;
        device.wait_for_fences(&[fences[f]], true, u64::MAX)?;

        let now = Instant::now();
        let dt = (now - last).as_secs_f32();
        last = now;

        scene.build(dt.min(0.05));
        let built_ms = now.elapsed().as_secs_f32() * 1000.0;
        // si no hay miniatura nueva y la escena es la misma, lo que se ve ya es correcto: no se dibuja
        let upload = scene.thumbs.next_upload();
        if upload.is_none() && scene.quads == shown {
            skipped += 1;
            std::thread::sleep(std::time::Duration::from_millis(16));
            continue;
        }
        shown.clear();
        shown.extend_from_slice(&scene.quads);

        let index = match swap_fn.acquire_next_image(swapchain, u64::MAX, acquired[f], vk::Fence::null()) {
            Ok((i, _)) => i as usize,
            Err(e) => {
                log(&format!("acquire: {e}"));
                break;
            }
        };
        device.reset_fences(&[fences[f]])?;

        std::ptr::copy_nonoverlapping(scene.quads.as_ptr(), instances[f].2.cast::<Quad>(), scene.quads.len());

        let cmd = cmds[f];
        device.begin_command_buffer(cmd, &vk::CommandBufferBeginInfo::default())?;
        // #0B1220: limpiar es casi gratis en una GPU por tiles, pintar un fondo entero no
        let clear = [vk::ClearValue { color: vk::ClearColorValue { float32: if translucent { [0.0; 4] } else { [0.043, 0.071, 0.125, 1.0] } } }];
        if let Some((layer, pixels)) = upload {
            std::ptr::copy_nonoverlapping(pixels.as_ptr(), uploads[f].2.cast::<u8>(), THUMB_BYTES);
            let range = color_range.base_array_layer(layer as u32);
            let to_dst = vk::ImageMemoryBarrier::default()
                .image(thumb_tex)
                .subresource_range(range)
                .old_layout(vk::ImageLayout::SHADER_READ_ONLY_OPTIMAL)
                .new_layout(vk::ImageLayout::TRANSFER_DST_OPTIMAL)
                .src_access_mask(vk::AccessFlags::SHADER_READ)
                .dst_access_mask(vk::AccessFlags::TRANSFER_WRITE);
            device.cmd_pipeline_barrier(
                cmd,
                vk::PipelineStageFlags::FRAGMENT_SHADER,
                vk::PipelineStageFlags::TRANSFER,
                vk::DependencyFlags::empty(),
                &[],
                &[],
                &[to_dst],
            );
            let copy = vk::BufferImageCopy::default()
                .image_subresource(
                    vk::ImageSubresourceLayers::default()
                        .aspect_mask(vk::ImageAspectFlags::COLOR)
                        .base_array_layer(layer as u32)
                        .layer_count(1),
                )
                .image_extent(vk::Extent3D { width: THUMB_W, height: THUMB_H, depth: 1 });
            device.cmd_copy_buffer_to_image(cmd, uploads[f].0, thumb_tex, vk::ImageLayout::TRANSFER_DST_OPTIMAL, &[copy]);
            let to_read = to_dst
                .old_layout(vk::ImageLayout::TRANSFER_DST_OPTIMAL)
                .new_layout(vk::ImageLayout::SHADER_READ_ONLY_OPTIMAL)
                .src_access_mask(vk::AccessFlags::TRANSFER_WRITE)
                .dst_access_mask(vk::AccessFlags::SHADER_READ);
            device.cmd_pipeline_barrier(
                cmd,
                vk::PipelineStageFlags::TRANSFER,
                vk::PipelineStageFlags::FRAGMENT_SHADER,
                vk::DependencyFlags::empty(),
                &[],
                &[],
                &[to_read],
            );
            uploaded += 1;
        }
        device.cmd_begin_render_pass(
            cmd,
            &vk::RenderPassBeginInfo::default()
                .render_pass(render_pass)
                .framebuffer(framebuffers[index])
                .render_area(scissors[0])
                .clear_values(&clear),
            vk::SubpassContents::INLINE,
        );
        device.cmd_bind_pipeline(cmd, vk::PipelineBindPoint::GRAPHICS, pipeline);
        device.cmd_bind_descriptor_sets(cmd, vk::PipelineBindPoint::GRAPHICS, pipe_layout, 0, &[desc_set], &[]);
        device.cmd_bind_vertex_buffers(cmd, 0, &[instances[f].0], &[0]);
        device.cmd_draw(cmd, 6, scene.quads.len() as u32, 0, 0);
        device.cmd_end_render_pass(cmd);
        device.end_command_buffer(cmd)?;
        let build_ms = built_ms;

        let wait = [acquired[f]];
        let stage = [vk::PipelineStageFlags::COLOR_ATTACHMENT_OUTPUT];
        let list = [cmd];
        let signal = [rendered[index]];
        device.queue_submit(
            queue,
            &[vk::SubmitInfo::default()
                .wait_semaphores(&wait)
                .wait_dst_stage_mask(&stage)
                .command_buffers(&list)
                .signal_semaphores(&signal)],
            fences[f],
        )?;
        let chains = [swapchain];
        let indices = [index as u32];
        if let Err(e) = swap_fn.queue_present(
            queue,
            &vk::PresentInfoKHR::default().wait_semaphores(&signal).swapchains(&chains).image_indices(&indices),
        ) {
            log(&format!("present: {e}"));
            break;
        }

        // estadisticas propias: gfxinfo no ve las superficies Vulkan
        if frame > 10 {
            let ms = dt * 1000.0;
            n += 1;
            sum += ms;
            cpu += build_ms;
            max = max.max(ms);
            if ms > 20.0 {
                slow += 1;
            }
            if n == 120 {
                log(&format!(
                    "frames=120 intervalo_prom={:.1}ms max={:.1}ms lentos(>20ms)={} cpu_prom={:.2}ms quads={} miniaturas_subidas={} sin_cambios={}",
                    sum / 120.0,
                    max,
                    slow,
                    cpu / 120.0,
                    scene.quads.len(),
                    uploaded,
                    skipped
                ));
                (n, sum, max, slow, cpu) = (0, 0.0, 0.0, 0, 0.0);
                uploaded = 0;
                skipped = 0;
            }
        }
        frame += 1;
    }

    device.device_wait_idle()?;
    for (b, m, _) in instances.into_iter().chain(uploads) {
        device.destroy_buffer(b, None);
        device.free_memory(m, None);
    }
    for s in acquired.into_iter().chain(rendered) {
        device.destroy_semaphore(s, None);
    }
    for f in fences {
        device.destroy_fence(f, None);
    }
    device.destroy_pipeline(pipeline, None);
    device.destroy_pipeline_layout(pipe_layout, None);
    device.destroy_descriptor_pool(desc_pool, None);
    device.destroy_descriptor_set_layout(set_layout, None);
    device.destroy_sampler(sampler, None);
    device.destroy_image_view(tex_view, None);
    device.destroy_image(tex, None);
    device.free_memory(tex_mem, None);
    device.destroy_image_view(thumb_view, None);
    device.destroy_image(thumb_tex, None);
    device.free_memory(thumb_mem, None);
    device.destroy_command_pool(pool, None);
    for fb in framebuffers {
        device.destroy_framebuffer(fb, None);
    }
    for v in views {
        device.destroy_image_view(v, None);
    }
    device.destroy_render_pass(render_pass, None);
    swap_fn.destroy_swapchain(swapchain, None);
    device.destroy_device(None);
    surface_fn.destroy_surface(surface, None);
    instance.destroy_instance(None);
    Ok(())
}
